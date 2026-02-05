//! REST API server
//!
//! Optional HTTP server for runtime control of the ambilight system.
//! Serves the embedded web frontend.

mod embedded;
mod handlers;
mod models;

use crate::state::SharedState;
use axum::{
    http::{HeaderValue, Method},
    routing::{get, post},
    Router,
};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

/// Start the REST API server
///
/// Binds to the specified host:port and serves the API endpoints.
/// Also serves the embedded web frontend.
/// This function runs until the server is shut down.
pub async fn start_server(host: &str, port: u16, state: SharedState) -> anyhow::Result<()> {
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

    // API routes with embedded frontend fallback
    let app = Router::new()
        // Runtime control
        .route("/api/status", get(handlers::get_status))
        .route("/api/power", post(handlers::set_power))
        .route("/api/brightness", post(handlers::set_brightness))
        .route("/api/solid-color", post(handlers::set_solid_color))
        .route("/api/mode", post(handlers::set_mode))
        .route("/api/standing-desk", post(handlers::set_standing_desk))
        // Configuration
        .route("/api/config/leds", get(handlers::get_leds_config))
        .route("/api/config/leds", post(handlers::set_leds_config))
        .route("/api/config/display", get(handlers::get_display_config))
        .route("/api/config/display", post(handlers::set_display_config))
        .route("/api/config/serial", get(handlers::get_serial_config))
        .route("/api/config/serial", post(handlers::set_serial_config))
        .route("/api/displays", get(handlers::get_displays))
        .route("/api/serial/ports", get(handlers::get_serial_ports))
        .route("/api/serial/release", post(handlers::release_serial))
        .route("/api/serial/acquire", post(handlers::acquire_serial))
        .route("/api/restart", post(handlers::restart))
        .fallback(embedded::serve_embedded)
        .layer(cors)
        .with_state(state);

    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("API server listening on http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}
