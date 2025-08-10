mod api;
mod config;
mod error;
mod models;
mod repo;
mod service;

use api::{routes, AppState};
use axum::Router;
use clap::Parser;
use config::{Cli, FileConfig, Settings};
use service::ProductService;
use std::{net::SocketAddr, sync::Arc};
use tokio::signal;
use tracing_subscriber::{fmt, EnvFilter};
use tower_http::trace::TraceLayer;
use repo::Repository;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let cli = Cli::parse();
    let file_cfg = FileConfig::load(cli.config.as_deref())?;
    let settings = Settings::merge(&cli, file_cfg)?;

    let repo = Repository::load_from_file(&settings.file).await?;
    let svc = Arc::new(ProductService::new(repo));
    let state = AppState { svc };

    let app = Router::new()
        .merge(routes(state))
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = ([0, 0, 0, 0], settings.port).into();
    tracing::info!("Starting server on http://{addr} using file {}", settings.file);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    //axum::Server::bind(&addr).serve(app.into_make_service());
    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await.unwrap();

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
