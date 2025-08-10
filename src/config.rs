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
