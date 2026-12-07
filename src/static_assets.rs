use tower_http::services::ServeDir;

pub fn service(base_path: proa::BasePath) -> axum::Router {
    proa::axum::base_path_assets(
        axum::Router::new().fallback_service(
            // proa-perf-ok: fallback for direct `cargo run` when Proa build catalog is not published
            ServeDir::new("public").append_index_html_on_directories(false),
        ),
        base_path,
    )
}
