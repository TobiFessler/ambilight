//! Serial port communication error types

use thiserror::Error;

/// Errors related to serial port communication
#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum SerialError {
    #[error("No serial port found matching patterns {patterns:?}. Available ports: {available:?}\nTry: --list-ports to see all ports, or --port <path> to specify manually")]
    PortNotFound {
        patterns: Vec<String>,
        available: Vec<String>,
    },

    #[error("Failed to connect to serial port {port}: {reason}")]
    ConnectionFailed { port: String, reason: String },

    #[error("Serial write failed: {0}")]
    WriteFailed(String),

    #[error("Serial operation timed out")]
    Timeout,

    #[error("Failed to enumerate serial ports: {0}")]
    EnumerationFailed(String),
}

#[allow(dead_code)]
impl SerialError {
    /// Returns true if this error is transient and can be retried
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::WriteFailed(_) | Self::Timeout)
    }
}
