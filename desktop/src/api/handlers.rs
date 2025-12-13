//! API endpoint handlers
//!
//! Handler functions for each REST API endpoint.

use super::models::{
    BrightnessRequest, ColorResponse, ErrorResponse, ModeRequest, PowerRequest, SolidColorRequest,
    StatusResponse, SuccessResponse,
};
use crate::led::RGB;
use crate::state::{Mode, SharedState};
use axum::{extract::State, http::StatusCode, Json};

/// GET /api/status - Get current status
pub async fn get_status(State(state): State<SharedState>) -> Json<StatusResponse> {
    let control = state.read().await;
    Json(StatusResponse {
        enabled: control.enabled,
        mode: control.mode,
        brightness: control.brightness,
        solid_color: ColorResponse {
            r: control.solid_color.r,
            g: control.solid_color.g,
            b: control.solid_color.b,
        },
        serial_connected: control.serial_connected,
        display_connected: control.display_connected,
    })
}

/// POST /api/power - Enable/disable ambilight
pub async fn set_power(
    State(state): State<SharedState>,
    Json(request): Json<PowerRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut control = state.write().await;
    control.enabled = request.enabled;
    tracing::info!(enabled = request.enabled, "Power state changed via API");
    Ok(Json(SuccessResponse::ok()))
}

/// POST /api/brightness - Set brightness (0.0 - 2.0)
pub async fn set_brightness(
    State(state): State<SharedState>,
    Json(request): Json<BrightnessRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    if request.value < 0.0 || request.value > 2.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new("Brightness must be between 0.0 and 2.0")),
        ));
    }

    let mut control = state.write().await;
    control.brightness = request.value;
    tracing::info!(brightness = request.value, "Brightness changed via API");
    Ok(Json(SuccessResponse::ok()))
}

/// POST /api/solid-color - Set solid color (automatically sets mode to Solid)
pub async fn set_solid_color(
    State(state): State<SharedState>,
    Json(request): Json<SolidColorRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut control = state.write().await;
    control.solid_color = RGB::new(request.r, request.g, request.b);
    control.mode = Mode::Solid;
    tracing::info!(
        r = request.r,
        g = request.g,
        b = request.b,
        "Solid color set via API (mode switched to solid)"
    );
    Ok(Json(SuccessResponse::ok()))
}

/// POST /api/mode - Set operating mode
pub async fn set_mode(
    State(state): State<SharedState>,
    Json(request): Json<ModeRequest>,
) -> Json<SuccessResponse> {
    let mut control = state.write().await;
    control.mode = request.mode;
    tracing::info!(mode = %request.mode, "Mode changed via API");
    Json(SuccessResponse::ok())
}
