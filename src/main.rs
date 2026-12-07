use std::fs;
use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use doc_template_engine::PdfConverter;
use tokio::net::TcpListener;
use tower::util::ServiceExt;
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
    let mut args = std::env::args().skip(1);
    if let Some(flag) = args.next() {
        if flag == "--export-pages" {
            let out_dir = args.next().unwrap_or_else(|| "dist".to_string());
            export_pages_site(&out_dir).await?;
            return Ok(());
        }
    }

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

async fn export_pages_site(out_dir: &str) -> anyhow::Result<()> {
    let out_path = Path::new(out_dir);
    let static_out = out_path.join("static");
    fs::create_dir_all(&static_out)?;

    let router = routes::router(app::AppState, proa::BasePath::new("")?)?;
    let req = Request::builder().uri("/").body(Body::empty())?;
    let resp = router
        .oneshot(req)
        .await
        .map_err(|e| anyhow::anyhow!("Gagal merender halaman statis: {:?}", e))?;
    if !resp.status().is_success() {
        anyhow::bail!("Render halaman gagal dengan status {}", resp.status());
    }
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await?;
    let raw_html = String::from_utf8(body_bytes.to_vec())?;

    let patched_html = raw_html
        .replace("\"/static/", "\"./static/")
        .replace(
            "<script defer src=\"./static/playground.js\"></script>",
            "<script defer src=\"./static/wasm_adapter.js\"></script><script defer src=\"./static/playground.js\"></script>",
        );

    if !patched_html.contains("./static/wasm_adapter.js") {
        anyhow::bail!("Tag script wasm_adapter.js gagal disisipkan ke index.html");
    }

    fs::write(out_path.join("index.html"), patched_html)?;
    fs::write(out_path.join(".nojekyll"), "")?;

    for entry in fs::read_dir("public")? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name() {
                fs::copy(&path, static_out.join(name))?;
            }
        }
    }

    println!("Exported GitHub Pages site to {}", out_path.display());
    Ok(())
}
