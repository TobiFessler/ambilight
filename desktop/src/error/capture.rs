//! Screen capture error types

use thiserror::Error;

/// Errors related to screen capture operations
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum CaptureError {
    #[error("Screen recording permission denied. Please grant permission in:\nSystem Preferences -> Security & Privacy -> Privacy -> Screen Recording\nThen restart the application.")]
    PermissionDenied,

    #[error("Display {0} not found")]
    DisplayNotFound(u32),

    #[error("Display disconnected (transient error, will retry)")]
    DisplayDisconnected,

    #[error("Invalid image data received from display")]
    InvalidImage,

    #[error("Image conversion error: {0}")]
    ImageConversion(String),

    #[error("Image resize error: {0}")]
    ResizeError(String),

    #[error("Failed to initialize capture backend: {0}")]
    InitializationFailed(String),

    #[error("Capture timeout (no new frames available, likely static content)")]
    Timeout,
}

impl CaptureError {
    /// Returns true if this error is transient and can be retried
    pub fn is_transient(&self) -> bool {
        matches!(
            self,
            Self::DisplayDisconnected
                | Self::InvalidImage
                | Self::ImageConversion(_)
                | Self::Timeout
        )
    }
}
