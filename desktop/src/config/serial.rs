//! Serial port configuration

use serde::{Deserialize, Serialize};

/// Serial port configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SerialConfig {
    /// Baud rate for serial communication
    pub baud_rate: u32,

    /// Timeout for serial operations in milliseconds
    pub timeout_ms: u64,

    /// Maximum bytes per serial write (USB buffer limit)
    pub max_chunk_size: usize,

    /// Regex patterns to match serial port names (tried in order)
    pub port_patterns: Vec<String>,

    /// Optional explicit port path (overrides auto-discovery)
    pub explicit_port: Option<String>,
}
