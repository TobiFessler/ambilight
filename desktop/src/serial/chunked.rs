//! Chunked write implementation for serial communication

use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio_serial::SerialStream;

use crate::error::SerialError;

/// Write timeout in milliseconds
const WRITE_TIMEOUT_MS: u64 = 200;

/// Send payload in chunks to avoid USB buffer overflow
#[tracing::instrument(skip(stream, payload), fields(payload_len = payload.len()), level = "trace")]
pub async fn send_chunked(
    stream: &mut SerialStream,
    payload: &[u8],
    max_chunk_size: usize,
) -> Result<(), SerialError> {
    let mut offset = 0;

    tracing::trace!("Starting serial send: {} bytes", payload.len());

    while offset < payload.len() {
        let end = (offset + max_chunk_size).min(payload.len());
        let chunk = &payload[offset..end];

        tracing::trace!("Writing chunk: offset={}, size={}", offset, chunk.len());

        // CRITICAL: Add timeout to prevent infinite blocking when ESP8266 buffer is full
        tokio::time::timeout(
            Duration::from_millis(WRITE_TIMEOUT_MS),
            stream.write_all(chunk),
        )
        .await
        .map_err(|_| {
            tracing::warn!("Write timeout after {}ms (buffer full?)", WRITE_TIMEOUT_MS);
            SerialError::WriteFailed(format!("Write timeout ({}ms exceeded)", WRITE_TIMEOUT_MS))
        })?
        .map_err(|e| {
            tracing::warn!("Write failed: {}", e);
            SerialError::WriteFailed(e.to_string())
        })?;

        tracing::trace!("Chunk written successfully");
        offset = end;
    }

    tracing::trace!("Flushing serial buffer...");

    // CRITICAL: Add timeout to flush - this is where tcdrain() can block indefinitely!
    tokio::time::timeout(Duration::from_millis(WRITE_TIMEOUT_MS), stream.flush())
        .await
        .map_err(|_| {
            tracing::warn!(
                "Flush timeout after {}ms (tcdrain blocked)",
                WRITE_TIMEOUT_MS
            );
            SerialError::WriteFailed(format!("Flush timeout ({}ms exceeded)", WRITE_TIMEOUT_MS))
        })?
        .map_err(|e| {
            tracing::warn!("Flush failed: {}", e);
            SerialError::WriteFailed(e.to_string())
        })?;

    tracing::trace!("Serial send completed successfully");
    Ok(())
}
