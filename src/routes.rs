use axum::{
    routing::{get, post},
    Router,
};
use proa::axum::{
    router_from_spec, FrameOptions, FrameworkBuildError, FrameworkBuilder, Route,
    SecurityHeadersConfig,
};
use tower_http::trace::TraceLayer;

use crate::{app::AppState, endpoints, pages, static_assets};

pub fn router(state: AppState, base_path: proa::BasePath) -> Result<Router, FrameworkBuildError> {
    let (router, metadata) = router_from_spec(vec![
        // proa:route-specs:start
        Route::endpoint("/", get(pages::home::handler)),
        // proa:route-specs:end
    ]);

    let router = router
        .route("/healthz", get(endpoints::health::live))
        .route("/readyz", get(endpoints::health::ready))
        .route("/api/presets", get(endpoints::playground::presets))
        .route("/api/render", post(endpoints::playground::render))
        .route(
            "/api/template-download",
            post(endpoints::playground::download_template),
        )
        .route(
            "/api/preview-template",
            post(endpoints::playground::preview_template),
        )
        .route(
            "/api/extract-xml",
            post(endpoints::playground::extract_xml),
        )
        .route(
            "/api/templates/{file}",
            get(endpoints::playground::get_template_file),
        )
        .route(
            "/api/render-upload",
            post(endpoints::playground::render_upload),
        )
        .route(
            "/api/generate",
            post(endpoints::playground::generate_multipart),
        )
        .with_state(state);

    let router = if !proa::axum::PublicAssets::configured() {
        router.nest_service("/static", static_assets::service(base_path.clone()))
    } else {
        router
    };

    let app = FrameworkBuilder::new()
        .with_base_path(base_path)
        .with_body_limit(24 * 1024 * 1024)
        .with_security_headers(
            SecurityHeadersConfig::new().with_frame_options(FrameOptions::SameOrigin),
        )
        .with_dynamic_routes_and_metadata(router, metadata)
        .try_build()?;

    Ok(app.layer(TraceLayer::new_for_http()))
}
