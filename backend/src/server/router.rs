use axum::{Router, routing::get};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use super::handlers;
use super::spa;
use super::state::AppState;
use super::ws;

pub fn create_router(state: AppState) -> Router {
    let api_routes = Router::new()
        // System
        .route("/system/info", get(handlers::system::info))
        .route("/system/auth", axum::routing::post(handlers::system::set_auth))
        .route("/system/auth/status", get(handlers::system::auth_status))
        .route("/system/settings", get(handlers::system::get_settings).put(handlers::system::update_settings))
        // Files
        .route("/files/list", get(handlers::files::list))
        .route("/files/search", get(handlers::files::search))
        .route("/files/info", get(handlers::files::info))
        .route("/files/breadcrumb", get(handlers::files::breadcrumb))
        .route("/files/mkdir", axum::routing::post(handlers::files::mkdir))
        .route("/files/rename", axum::routing::post(handlers::files::rename))
        .route("/files/delete", axum::routing::post(handlers::files::delete))
        .route("/files/move", axum::routing::post(handlers::files::move_items))
        // Download
        .route("/download/start", axum::routing::post(handlers::download::start))
        .route("/download/start-batch", axum::routing::post(handlers::download::start_batch))
        .route("/download/pause", axum::routing::post(handlers::download::pause))
        .route("/download/resume", axum::routing::post(handlers::download::resume))
        .route("/download/cancel", axum::routing::post(handlers::download::cancel))
        .route("/download/tasks", get(handlers::download::tasks))
        .route("/download/progress", get(handlers::download::progress))
        // Upload
        .route("/upload/start", axum::routing::post(handlers::upload::start))
        .route("/upload/pause", axum::routing::post(handlers::upload::pause))
        .route("/upload/resume", axum::routing::post(handlers::upload::resume))
        .route("/upload/cancel", axum::routing::post(handlers::upload::cancel))
        .route("/upload/tasks", get(handlers::upload::tasks))
        .route("/upload/progress", get(handlers::upload::progress))
        // Backup
        .route("/backup/configs", get(handlers::backup::list_configs).post(handlers::backup::create_config))
        .route("/backup/configs/:id", axum::routing::put(handlers::backup::update_config).delete(handlers::backup::delete_config))
        .route("/backup/configs/:id/trigger", axum::routing::post(handlers::backup::trigger))
        .route("/backup/configs/:id/enable", axum::routing::post(handlers::backup::enable))
        .route("/backup/configs/:id/disable", axum::routing::post(handlers::backup::disable))
        .route("/backup/history", get(handlers::backup::history))
        .route("/backup/history/:id/files", get(handlers::backup::history_files))
        .route("/backup/status", get(handlers::backup::status))
        // Local FS
        .route("/local/list", get(handlers::local::list))
        .route("/local/drives", get(handlers::local::drives));

    let app = Router::new()
        .nest("/api/v1", api_routes)
        .route("/api/v1/ws", get(ws::ws_handler))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // SPA fallback: serve frontend (embedded or dev path) or API-only page
    let app = app.fallback(spa::serve);

    app
}
