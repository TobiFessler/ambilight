//! API request and response models
//!
//! JSON serialization types for REST API endpoints.

use crate::state::Mode;
use serde::{Deserialize, Serialize};

/// Response for GET /api/status
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub enabled: bool,
    pub mode: Mode,
    pub brightness: f32,
    pub solid_color: ColorResponse,
    pub standing_desk_mode: bool,
    pub serial_connected: bool,
    pub serial_release_requested: bool,
    pub display_connected: bool,
}

/// RGB color in response
#[derive(Debug, Serialize)]
pub struct ColorResponse {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Request for POST /api/power
#[derive(Debug, Deserialize)]
pub struct PowerRequest {
    pub enabled: bool,
}

/// Request for POST /api/brightness
#[derive(Debug, Deserialize)]
pub struct BrightnessRequest {
    pub value: f32,
}

/// Request for POST /api/solid-color
#[derive(Debug, Deserialize)]
pub struct SolidColorRequest {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Request for POST /api/mode
#[derive(Debug, Deserialize)]
pub struct ModeRequest {
    pub mode: Mode,
}

/// Request for POST /api/standing-desk
#[derive(Debug, Deserialize)]
pub struct StandingDeskRequest {
    pub enabled: bool,
}

/// Generic success response
#[derive(Debug, Serialize)]
pub struct SuccessResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl SuccessResponse {
    pub fn ok() -> Self {
        Self {
            success: true,
            message: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_message(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: Some(message.into()),
        }
    }
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

impl ErrorResponse {
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            error: error.into(),
        }
    }
}

// ============================================================
// Config API Models
// ============================================================

/// Response for GET /api/config/leds
#[derive(Debug, Serialize)]
pub struct LedsConfigResponse {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
    pub start_corner: String,
    pub direction: String,
}

/// Request for POST /api/config/leds
#[derive(Debug, Deserialize)]
pub struct LedsConfigRequest {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
    pub start_corner: String,
    pub direction: String,
}

/// Response for GET /api/config/display
#[derive(Debug, Serialize)]
pub struct DisplayConfigResponse {
    pub enabled: bool,
    pub vendor_number: Option<u32>,
    pub model_number: Option<u32>,
    pub serial_number: Option<u32>,
}

/// Request for POST /api/config/display
#[derive(Debug, Deserialize)]
pub struct DisplayConfigRequest {
    pub enabled: bool,
    pub vendor_number: Option<u32>,
    pub model_number: Option<u32>,
    pub serial_number: Option<u32>,
}

/// Display info for GET /api/displays
#[derive(Debug, Serialize)]
pub struct DisplayInfo {
    pub id: u32,
    pub name: String,
    pub vendor_number: u32,
    pub model_number: u32,
    pub serial_number: u32,
    pub width: u32,
    pub height: u32,
    pub is_main: bool,
}

// ============================================================
// Serial Config API Models
// ============================================================

/// Serial port info for GET /api/serial/ports
#[derive(Debug, Serialize)]
pub struct SerialPortInfo {
    pub path: String,
}

/// Response for GET /api/config/serial
#[derive(Debug, Serialize)]
pub struct SerialConfigResponse {
    pub explicit_port: Option<String>,
    pub port_patterns: Vec<String>,
    pub baud_rate: u32,
}

/// Request for POST /api/config/serial
#[derive(Debug, Deserialize)]
pub struct SerialConfigRequest {
    /// Set to null/empty to use auto-discovery, or a specific port path
    pub explicit_port: Option<String>,
}
