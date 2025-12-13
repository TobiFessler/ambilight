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
    pub serial_connected: bool,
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
