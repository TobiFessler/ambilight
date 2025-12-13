//! Serial port communication with Arduino
//!
//! Handles serial port discovery, connection, and async data transmission.

mod chunked;
mod discovery;

use std::time::Duration;

use tokio_serial::{SerialPortBuilderExt, SerialStream};

use crate::config::SerialConfig;
use crate::error::SerialError;

pub use discovery::list_ports;

/// Resolve serial port from config (explicit or auto-discovery)
fn resolve_port(config: &SerialConfig) -> Result<String, SerialError> {
    if let Some(ref explicit) = config.explicit_port {
        tracing::info!("Using explicit serial port: {}", explicit);
        return Ok(explicit.clone());
    }

    tracing::info!(
        "Auto-discovering serial port with patterns: {:?}",
        config.port_patterns
    );
    discovery::find_port(&config.port_patterns)
}

pub struct SerialConnection {
    stream: SerialStream,
    config: SerialConfig,
}

impl SerialConnection {
    pub fn new(config: SerialConfig) -> Result<Self, SerialError> {
        let port = resolve_port(&config)?;
        Self::connect(&port, &config)
    }

    #[tracing::instrument(skip(self), level = "debug")]
    pub fn reconnect(&mut self) -> Result<(), SerialError> {
        tracing::warn!("Attempting to reconnect serial port...");

        let port = resolve_port(&self.config)?;

        // Flush output buffer before reconnecting to avoid blocking
        self.flush_output_buffer();

        // Replace the entire SerialConnection
        *self = Self::connect(&port, &self.config)?;

        tracing::info!("Serial port reconnected successfully");
        Ok(())
    }

    fn connect(port: &str, config: &SerialConfig) -> Result<Self, SerialError> {
        let stream = tokio_serial::new(port, config.baud_rate)
            .timeout(Duration::from_millis(config.timeout_ms))
            .open_native_async()
            .map_err(|e| SerialError::ConnectionFailed {
                port: port.to_string(),
                reason: e.to_string(),
            })?;

        tracing::info!(
            "Serial port opened successfully @ {} baud",
            config.baud_rate
        );

        Ok(Self {
            stream,
            config: config.clone(),
        })
    }

    /// Sends payload in chunks to avoid USB buffer overflow
    pub async fn send(&mut self, payload: &[u8]) -> Result<(), SerialError> {
        chunked::send_chunked(&mut self.stream, payload, self.config.max_chunk_size).await
    }

    /// Flush output buffer to prevent blocking
    #[cfg(unix)]
    fn flush_output_buffer(&self) {
        use std::os::fd::AsRawFd;
        let fd = self.stream.as_raw_fd();
        unsafe {
            libc::tcflush(fd, libc::TCOFLUSH);
        }
    }

    #[cfg(not(unix))]
    fn flush_output_buffer(&self) {
        // No-op on non-Unix systems
    }
}

impl Drop for SerialConnection {
    fn drop(&mut self) {
        // CRITICAL: Abort output immediately to prevent blocking on tcdrain()
        // This prevents 2+ minute hangs during shutdown when ESP8266 buffer is full
        self.flush_output_buffer();

        tracing::debug!("Serial connection dropped (output flushed immediately)");
    }
}
