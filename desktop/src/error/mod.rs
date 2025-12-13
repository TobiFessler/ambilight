//! Application error types
//!
//! Each subsystem defines its own error type for better locality
//! and easier maintenance.

mod capture;
mod config;
mod serial;

pub use capture::CaptureError;
pub use config::ConfigError;
pub use serial::SerialError;
