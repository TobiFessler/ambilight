//! API endpoint handlers
//!
//! Handler functions for each REST API endpoint.

use std::time::Duration;

use super::models::{
    BrightnessRequest, ColorResponse, DisplayConfigRequest, DisplayConfigResponse, ErrorResponse,
    LedsConfigRequest, LedsConfigResponse, ModeRequest, PowerRequest, SolidColorRequest,
    StandingDeskRequest, StatusResponse, SuccessResponse,
};
use crate::config::{Direction, LedsConfig, StartCorner};
use crate::display_monitor::{list_active_displays, DisplayInfo, DisplayMonitorConfig};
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
        standing_desk_mode: control.standing_desk_mode,
        serial_connected: control.serial_connected,
        serial_release_requested: control.serial_release_requested,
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

/// POST /api/standing-desk - Enable/disable standing desk mode
pub async fn set_standing_desk(
    State(state): State<SharedState>,
    Json(request): Json<StandingDeskRequest>,
) -> Json<SuccessResponse> {
    let mut control = state.write().await;
    control.standing_desk_mode = request.enabled;
    tracing::info!(
        enabled = request.enabled,
        "Standing desk mode changed via API"
    );
    Json(SuccessResponse::ok())
}

// ============================================================
// Config API Handlers
// ============================================================

/// GET /api/config/leds - Get LED configuration
pub async fn get_leds_config(State(state): State<SharedState>) -> Json<LedsConfigResponse> {
    let control = state.read().await;
    let leds = &control.config.leds;

    Json(LedsConfigResponse {
        top: leds.top,
        right: leds.right,
        bottom: leds.bottom,
        left: leds.left,
        start_corner: leds.start_corner.as_str().to_string(),
        direction: leds.direction.as_str().to_string(),
    })
}

/// POST /api/config/leds - Set LED configuration
pub async fn set_leds_config(
    State(state): State<SharedState>,
    Json(request): Json<LedsConfigRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate LED counts
    if request.top == 0 || request.right == 0 || request.bottom == 0 || request.left == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new("LED counts must be greater than 0")),
        ));
    }

    // Parse start corner (snake_case only)
    let start_corner = match request.start_corner.as_str() {
        "top_left" => StartCorner::TopLeft,
        "top_right" => StartCorner::TopRight,
        "bottom_left" => StartCorner::BottomLeft,
        "bottom_right" => StartCorner::BottomRight,
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse::new(
                    "Invalid start_corner. Use: top_left, top_right, bottom_left, bottom_right",
                )),
            ));
        }
    };

    // Parse direction (snake_case only)
    let direction = match request.direction.as_str() {
        "clockwise" => Direction::Clockwise,
        "counter_clockwise" => Direction::CounterClockwise,
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse::new(
                    "Invalid direction. Use: clockwise, counter_clockwise",
                )),
            ));
        }
    };

    let mut control = state.write().await;
    control.config.leds = LedsConfig {
        top: request.top,
        right: request.right,
        bottom: request.bottom,
        left: request.left,
        start_corner,
        direction,
    };

    // Save to file
    if let Err(e) = control.config.save(&control.config_path) {
        tracing::error!("Failed to save config: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse::new(format!("Failed to save config: {}", e))),
        ));
    }

    tracing::info!(
        top = request.top,
        right = request.right,
        bottom = request.bottom,
        left = request.left,
        "LED config updated via API"
    );

    Ok(Json(SuccessResponse::with_message(
        "Config saved. Restart required for changes to take effect.",
    )))
}

/// GET /api/config/display - Get display configuration
pub async fn get_display_config(State(state): State<SharedState>) -> Json<DisplayConfigResponse> {
    let control = state.read().await;
    let display = &control.config.display;

    Json(DisplayConfigResponse {
        enabled: display.enabled,
        vendor_number: display.vendor_number,
        model_number: display.model_number,
        serial_number: display.serial_number,
    })
}

/// POST /api/config/display - Set display configuration
pub async fn set_display_config(
    State(state): State<SharedState>,
    Json(request): Json<DisplayConfigRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut control = state.write().await;

    control.config.display = DisplayMonitorConfig {
        enabled: request.enabled,
        vendor_number: request.vendor_number,
        model_number: request.model_number,
        serial_number: request.serial_number,
        ..control.config.display.clone()
    };

    // Save to file
    if let Err(e) = control.config.save(&control.config_path) {
        tracing::error!("Failed to save config: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse::new(format!("Failed to save config: {}", e))),
        ));
    }

    tracing::info!(
        enabled = request.enabled,
        vendor = ?request.vendor_number,
        model = ?request.model_number,
        serial = ?request.serial_number,
        "Display config updated via API"
    );

    Ok(Json(SuccessResponse::with_message(
        "Config saved. Restart required for changes to take effect.",
    )))
}

/// GET /api/displays - List available displays
pub async fn get_displays() -> Json<Vec<DisplayInfo>> {
    Json(list_active_displays())
}

/// POST /api/restart - Restart application
pub async fn restart() -> Json<SuccessResponse> {
    tracing::info!("Restart requested via API");

    // Spawn a task to exit after a short delay (allows response to be sent)
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        tracing::info!("Exiting for restart...");
        std::process::exit(0); // LaunchAgent will restart us (KeepAlive)
    });

    Json(SuccessResponse::with_message("Restarting..."))
}

// ============================================================
// Serial Config API Handlers
// ============================================================

/// GET /api/serial/ports - List available serial ports
pub async fn get_serial_ports() -> Json<Vec<super::models::SerialPortInfo>> {
    let ports = crate::serial::list_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|path| super::models::SerialPortInfo { path })
        .collect();
    Json(ports)
}

/// GET /api/config/serial - Get serial configuration
pub async fn get_serial_config(
    State(state): State<SharedState>,
) -> Json<super::models::SerialConfigResponse> {
    let control = state.read().await;
    let serial = &control.config.serial;

    Json(super::models::SerialConfigResponse {
        explicit_port: serial.explicit_port.clone(),
        port_patterns: serial.port_patterns.clone(),
        baud_rate: serial.baud_rate,
    })
}

/// POST /api/config/serial - Set serial port
pub async fn set_serial_config(
    State(state): State<SharedState>,
    Json(request): Json<super::models::SerialConfigRequest>,
) -> Result<Json<SuccessResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut control = state.write().await;

    // Update explicit_port (empty string becomes None for auto-discovery)
    control.config.serial.explicit_port = request.explicit_port.filter(|s| !s.is_empty());

    // Save to file
    if let Err(e) = control.config.save(&control.config_path) {
        tracing::error!("Failed to save config: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse::new(format!("Failed to save config: {}", e))),
        ));
    }

    tracing::info!(
        explicit_port = ?control.config.serial.explicit_port,
        "Serial config updated via API"
    );

    Ok(Json(SuccessResponse::with_message(
        "Config saved. Restart required for changes to take effect.",
    )))
}

/// POST /api/serial/release - Release serial port for firmware updates
/// Also disables power to ensure clean disconnect
pub async fn release_serial(State(state): State<SharedState>) -> Json<SuccessResponse> {
    let mut control = state.write().await;
    control.enabled = false;
    control.serial_release_requested = true;
    tracing::info!("Serial port release requested via API (power disabled)");
    Json(SuccessResponse::ok())
}

/// POST /api/serial/acquire - Re-acquire serial port after firmware update
pub async fn acquire_serial(State(state): State<SharedState>) -> Json<SuccessResponse> {
    let mut control = state.write().await;
    control.serial_release_requested = false;
    tracing::info!("Serial port acquire requested via API");
    Json(SuccessResponse::ok())
}
