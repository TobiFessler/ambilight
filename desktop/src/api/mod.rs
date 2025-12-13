//! REST API server
//!
//! Optional HTTP server for runtime control of the ambilight system.
//! Can also serve the web frontend if configured.

mod handlers;
mod models;

use crate::state::SharedState;
use axum::{
    http::{HeaderValue, Method},
    routing::{get, post},
    Router,
};
use std::path::Path;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

/// Start the REST API server
///
/// Binds to the specified host:port and serves the API endpoints.
/// If web_dir is provided, also serves static files for the web frontend.
/// This function runs until the server is shut down.
pub async fn start_server(
    host: &str,
    port: u16,
    state: SharedState,
    web_dir: Option<&str>,
) -> anyhow::Result<()> {
    // CORS restricted to localhost origins (local-only service)
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173".parse::<HeaderValue>().unwrap(), // Vite dev server
            "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
            "http://localhost:7865".parse::<HeaderValue>().unwrap(), // Self-hosted frontend
            "http://127.0.0.1:7865".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(tower_http::cors::Any);

    // API routes
    let api_routes = Router::new()
        .route("/api/status", get(handlers::get_status))
        .route("/api/power", post(handlers::set_power))
        .route("/api/brightness", post(handlers::set_brightness))
        .route("/api/solid-color", post(handlers::set_solid_color))
        .route("/api/mode", post(handlers::set_mode))
        .layer(cors)
        .with_state(state);

    // Combine with static file serving if web_dir is configured
    let app = if let Some(dir) = web_dir {
        let web_path = Path::new(dir);
        if web_path.exists() {
            let index_path = web_path.join("index.html");
            let serve_dir = ServeDir::new(dir).not_found_service(ServeFile::new(&index_path));

            tracing::info!("Serving web frontend from: {}", dir);

            api_routes.fallback_service(serve_dir)
        } else {
            tracing::warn!("Web directory not found: {} - frontend disabled", dir);
            api_routes
        }
    } else {
        api_routes
    };

    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("API server listening on http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}
