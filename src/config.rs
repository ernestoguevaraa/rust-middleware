use clap::Parser;
use serde::Deserialize;

#[derive(Parser, Debug)]
#[command(name="rust-middleware", version, about="Rust middleware for e-commerce")]
pub struct Cli {
    /// Path to products JSON file
    #[arg(short, long)]
    pub file: Option<String>,

    /// Port for HTTP server
    #[arg(short, long)]
    pub port: Option<u16>,

    /// Optional path to config.toml (overridden by CLI args)
    #[arg(long)]
    pub config: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FileConfig {
    pub file: Option<String>,
    pub port: Option<u16>,
}

impl FileConfig {
    pub fn load(path: Option<&str>) -> anyhow::Result<Self> {
        let mut builder = config::Config::builder();
        if let Some(p) = path {
            builder = builder.add_source(config::File::with_name(p));
        } else if std::path::Path::new("config.toml").exists() {
            builder = builder.add_source(config::File::with_name("config.toml"));
        }
        let cfg = builder
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()
            .unwrap_or_default();

        Ok(cfg.try_deserialize::<FileConfig>().unwrap_or(FileConfig { file: None, port: None }))
    }
}

#[derive(Debug)]
pub struct Settings {
    pub file: String,
    pub port: u16,
}

impl Settings {
    pub fn merge(cli: &Cli, fc: FileConfig) -> anyhow::Result<Self> {
        let file = cli.file.clone()
            .or(fc.file)
            .unwrap_or_else(|| "products.json".to_string());
        let port = cli.port.or(fc.port).unwrap_or(8080);
        Ok(Self { file, port })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::{env, fs};
    use tempfile::NamedTempFile;

    #[test]
    fn merge_defaults_when_nothing_given() {
        let cli = Cli::parse_from(["prog"]);
        let fc = FileConfig { file: None, port: None };
        let s = Settings::merge(&cli, fc).unwrap();
        assert_eq!(s.file, "products.json");
        assert_eq!(s.port, 8080);
    }

    #[test]
    fn merge_cli_overrides_file() {
        let cli = Cli::parse_from(["prog", "--file", "A.json", "--port", "9999"]);
        let fc = FileConfig { file: Some("B.json".into()), port: Some(1234) };
        let s = Settings::merge(&cli, fc).unwrap();
        assert_eq!(s.file, "A.json");
        assert_eq!(s.port, 9999);
    }

    // Use serial to avoid env var races with other tests
    #[test]
    #[serial]
    fn env_vars_are_loaded() {
        env::set_var("APP__FILE", "env.json");
        env::set_var("APP__PORT", "7777");
        let fc = FileConfig::load(None).unwrap();
        env::remove_var("APP__FILE");
        env::remove_var("APP__PORT");
        assert_eq!(fc.file.as_deref(), Some("env.json"));
        assert_eq!(fc.port, Some(7777));
    }
}
