use std::time::Duration;

use doc_template_engine::PdfConverter;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

mod app;
mod config;
mod endpoints;
mod error;
mod layouts;
mod pages;
mod routes;
mod static_assets;
mod templates;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = config::Config::from_env()?;

    tokio::task::spawn_blocking(|| {
        let _ = PdfConverter::warm_office();
    });

    let state = app::AppState;
    let app = routes::router(state, config.base_path)?;
    let listener = TcpListener::bind(config.address).await?;
    tracing::info!(address = %listener.local_addr()?, "Doc Template Engine Proa Playground listening");

    let _ = proa::axum::serve(listener, app, Duration::from_secs(30)).await?;
    Ok(())
}
