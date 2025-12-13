// src/capture/screencapturekit.rs
//! ScreenCaptureKit FFI bindings for Rust
//!
//! Provides safe Rust interface to the Objective-C ScreenCaptureKit wrapper.
//! Only available on macOS 12.3+.

use anyhow::{anyhow, Result};
use std::ffi::CStr;
use std::os::raw::{c_char, c_uint, c_void};
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::{mpsc, Mutex};

use crate::led::RGB;

// MARK: - C FFI Bindings

/// Frame data structure (must match C struct in SCKCapture.h)
#[repr(C)]
struct SCKFrame {
    pixel_data: *const u8,
    width: u32,
    height: u32,
    bytes_per_row: u32,
    timestamp_ns: u64,
}

/// Error codes (must match C enum in SCKCapture.h)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum SCKErrorCode {
    Success = 0,
    InitFailed = -1,
    NotSupported = -2,
    PermissionDenied = -3,
    StreamStartFailed = -4,
    InvalidDisplay = -5,
}

type SCKCapturerHandle = *mut c_void;
type SCKFrameCallback = extern "C" fn(*const SCKFrame, *mut c_void);
type SCKErrorCallback = extern "C" fn(SCKErrorCode, *const c_char, *mut c_void);

// Link to our compiled Objective-C wrapper
#[link(name = "SCKCapture", kind = "static")]
extern "C" {
    fn sck_is_available() -> bool;

    fn sck_create_capturer(
        display_id: c_uint,
        width: c_uint,
        height: c_uint,
        fps: c_uint,
        pixel_format: c_uint,
        frame_callback: SCKFrameCallback,
        error_callback: SCKErrorCallback,
        user_data: *mut c_void,
    ) -> SCKCapturerHandle;

    fn sck_start_capture(handle: SCKCapturerHandle) -> SCKErrorCode;
    fn sck_stop_capture(handle: SCKCapturerHandle) -> SCKErrorCode;
    fn sck_destroy_capturer(handle: SCKCapturerHandle);
    fn sck_error_message(error_code: SCKErrorCode) -> *const c_char;
}

// MARK: - Safe Rust Wrapper

/// Raw frame data from ScreenCaptureKit
#[derive(Debug, Clone)]
pub struct RawFrame {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub bytes_per_row: u32,
    pub timestamp_ns: u64,
}

impl RawFrame {
    /// Get pixel at (x, y) as BGRA
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<(u8, u8, u8, u8)> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let offset = (y * self.bytes_per_row + x * 4) as usize;
        if offset + 4 > self.data.len() {
            return None;
        }

        // ScreenCaptureKit gives us BGRA
        Some((
            self.data[offset + 2], // R
            self.data[offset + 1], // G
            self.data[offset],     // B
            self.data[offset + 3], // A
        ))
    }

    /// Convert pixel to RGB (drop alpha, swap B and R)
    pub fn to_rgb(&self, x: u32, y: u32) -> Option<RGB> {
        self.get_pixel(x, y).map(|(r, g, b, _a)| RGB::new(r, g, b))
    }

    /// Get total data size in bytes
    pub fn size_bytes(&self) -> usize {
        self.data.len()
    }
}

/// Context passed to C callbacks
struct CallbackContext {
    frame_tx: mpsc::Sender<RawFrame>, // Changed to bounded sender
    error_tx: mpsc::UnboundedSender<String>,
}

/// ScreenCaptureKit capture backend
pub struct ScreenCaptureKitCapture {
    handle: SCKCapturerHandle,
    frame_rx: Arc<Mutex<mpsc::Receiver<RawFrame>>>, // Changed to bounded receiver
    error_rx: Arc<StdMutex<mpsc::UnboundedReceiver<String>>>,
    ctx_ptr: *mut CallbackContext,
    is_started: bool,
}

// SAFETY: handle is managed by Objective-C ARC, channels are Send+Sync
unsafe impl Send for ScreenCaptureKitCapture {}
unsafe impl Sync for ScreenCaptureKitCapture {}

impl ScreenCaptureKitCapture {
    /// Check if ScreenCaptureKit is available (macOS 12.3+)
    pub fn is_available() -> bool {
        unsafe { sck_is_available() }
    }

    /// Create a new ScreenCaptureKit capture instance
    ///
    /// # Arguments
    /// * `display_id` - CGDirectDisplayID (0 = main display)
    /// * `width` - Desired output width (0 = native resolution)
    /// * `height` - Desired output height (0 = native resolution)
    /// * `fps` - Target frames per second
    ///
    /// # Returns
    /// * `Ok(Self)` on success
    /// * `Err(anyhow::Error)` if creation fails
    pub fn new(display_id: u32, width: u32, height: u32, fps: u32) -> Result<Self> {
        if !Self::is_available() {
            return Err(anyhow!(
                "ScreenCaptureKit not available (requires macOS 12.3+)"
            ));
        }

        // Create bounded channels for callbacks
        // Capacity of 2: One frame being processed, one waiting (older frames dropped in next_frame())
        // This prevents memory buildup - replayd was observed using 6GB with unbounded channel!
        let (frame_tx, frame_rx) = mpsc::channel(2);
        let (error_tx, error_rx) = mpsc::unbounded_channel();

        // Box context for C callbacks
        let ctx = Box::new(CallbackContext { frame_tx, error_tx });
        let ctx_ptr = Box::into_raw(ctx);

        let width_str = if width == 0 {
            "native".to_string()
        } else {
            width.to_string()
        };
        let height_str = if height == 0 {
            "native".to_string()
        } else {
            height.to_string()
        };

        tracing::debug!(
            "Creating ScreenCaptureKit capturer: display={}, {}x{} @ {} FPS",
            display_id,
            width_str,
            height_str,
            fps
        );

        // Create capturer via C API
        let handle = unsafe {
            sck_create_capturer(
                display_id,
                width,
                height,
                fps,
                0, // Default BGRA pixel format
                Self::frame_callback,
                Self::error_callback,
                ctx_ptr as *mut c_void,
            )
        };

        if handle.is_null() {
            // Cleanup context on failure
            unsafe {
                let _ = Box::from_raw(ctx_ptr);
            }
            return Err(anyhow!("Failed to create ScreenCaptureKit capturer"));
        }

        Ok(Self {
            handle,
            frame_rx: Arc::new(Mutex::new(frame_rx)),
            error_rx: Arc::new(StdMutex::new(error_rx)),
            ctx_ptr,
            is_started: false,
        })
    }

    /// Start capturing frames
    ///
    /// Frames will begin arriving via `next_frame()` after this call.
    pub fn start(&mut self) -> Result<()> {
        if self.is_started {
            return Ok(()); // Already started
        }

        let result = unsafe { sck_start_capture(self.handle) };

        match result {
            SCKErrorCode::Success => {
                self.is_started = true;
                tracing::info!("ScreenCaptureKit capture started");
                Ok(())
            }
            code => {
                let msg = unsafe {
                    let c_str = sck_error_message(code);
                    CStr::from_ptr(c_str).to_string_lossy().into_owned()
                };
                Err(anyhow!("Failed to start capture: {}", msg))
            }
        }
    }

    /// Stop capturing frames
    ///
    /// Frames will stop arriving after this call completes.
    pub fn stop(&mut self) -> Result<()> {
        if !self.is_started {
            return Ok(()); // Already stopped
        }

        let result = unsafe { sck_stop_capture(self.handle) };

        self.is_started = false;

        match result {
            SCKErrorCode::Success => {
                tracing::info!("ScreenCaptureKit capture stopped");
                Ok(())
            }
            code => {
                let msg = unsafe {
                    let c_str = sck_error_message(code);
                    CStr::from_ptr(c_str).to_string_lossy().into_owned()
                };
                Err(anyhow!("Failed to stop capture: {}", msg))
            }
        }
    }

    /// Get next frame (async, blocks until frame available)
    ///
    /// **IMPORTANT**: Always gets the LATEST frame and drops any queued old frames.
    /// This is critical for low-latency ambilight - we never want to process stale frames!
    ///
    /// Returns `None` if the stream has ended or encountered an error.
    pub async fn next_frame(&self) -> Option<RawFrame> {
        use tokio::time::{timeout, Duration};

        // Check for errors first (non-blocking)
        if let Some(error) = self.poll_error() {
            tracing::error!("ScreenCaptureKit stream error detected: {}", error);
            return None;
        }

        let mut rx = self.frame_rx.lock().await;

        // CRITICAL FIX: Drop all queued frames except the newest one!
        // ScreenCaptureKit can queue multiple frames if processing is slow.
        // For real-time ambilight, we ALWAYS want the freshest frame.

        // Timeout after 500ms - shorter timeout for better responsiveness with static content
        // ScreenCaptureKit sends 0 FPS on static screens, so we need to timeout quickly
        // to allow fade-timeout resends and other periodic checks
        let frame_result = timeout(Duration::from_millis(500), rx.recv()).await;

        let mut latest_frame = match frame_result {
            Ok(Some(frame)) => frame,
            Ok(None) => {
                tracing::warn!("ScreenCaptureKit stream ended (channel closed)");
                return None;
            }
            Err(_) => {
                // Timeout - no frames for 500ms (likely static content, not an error)
                tracing::trace!("ScreenCaptureKit frame timeout - static content or slow updates");
                return None;
            }
        };

        let mut dropped_count = 0;

        // Drain all remaining frames and keep only the newest
        while let Ok(frame) = rx.try_recv() {
            latest_frame = frame;
            dropped_count += 1;
        }

        if dropped_count > 0 {
            // This is expected behavior - we always want the freshest frame
            tracing::debug!("Dropped {} stale frame(s) to get latest", dropped_count);
        }

        Some(latest_frame)
    }

    /// Try to get next frame (non-blocking)
    ///
    /// Returns `Some(frame)` if a frame is immediately available,
    /// `None` otherwise.
    pub fn try_next_frame(&self) -> Option<RawFrame> {
        let mut rx = self.frame_rx.blocking_lock();
        rx.try_recv().ok()
    }

    /// Check for errors (non-blocking)
    ///
    /// Returns `Some(error_msg)` if an error occurred, `None` otherwise.
    pub fn poll_error(&self) -> Option<String> {
        let mut rx = self.error_rx.lock().unwrap();
        rx.try_recv().ok()
    }

    /// Check if currently capturing
    pub fn is_capturing(&self) -> bool {
        self.is_started
    }

    // MARK: - C Callbacks

    /// Frame callback (called from Objective-C on background thread)
    extern "C" fn frame_callback(frame: *const SCKFrame, user_data: *mut c_void) {
        unsafe {
            let callback_start = std::time::Instant::now();
            let frame_ref = &*frame;
            let ctx = &*(user_data as *mut CallbackContext);

            // Copy pixel data (CRITICAL: data is only valid during callback!)
            let size = (frame_ref.bytes_per_row * frame_ref.height) as usize;
            let copy_start = std::time::Instant::now();
            let data = std::slice::from_raw_parts(frame_ref.pixel_data, size).to_vec();
            let copy_duration = copy_start.elapsed();

            // Calculate frame age (system time - capture timestamp)
            let now_ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;
            let frame_age_ms = (now_ns.saturating_sub(frame_ref.timestamp_ns)) / 1_000_000;

            tracing::debug!(
                "SCK frame callback: size={}MB, copy={:.1}ms, age={:.0}ms, total={:.1}ms",
                size / 1_048_576,
                copy_duration.as_secs_f64() * 1000.0,
                frame_age_ms,
                callback_start.elapsed().as_secs_f64() * 1000.0
            );

            let raw_frame = RawFrame {
                data,
                width: frame_ref.width,
                height: frame_ref.height,
                bytes_per_row: frame_ref.bytes_per_row,
                timestamp_ns: frame_ref.timestamp_ns,
            };

            // Send to Rust receiver (NON-BLOCKING!)
            // CRITICAL: Use try_send() to never block the SCK callback thread!
            // If channel is full, drop the frame (old frames will be dropped anyway in next_frame)
            match ctx.frame_tx.try_send(raw_frame) {
                Ok(_) => {
                    tracing::trace!("Frame sent successfully");
                }
                Err(mpsc::error::TrySendError::Full(_)) => {
                    // Channel full - this is OK, means Rust side is processing
                    // The frame will be dropped here, and next_frame() will get the latest
                    tracing::trace!("Frame dropped (channel full - processing slow)");
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    tracing::warn!("Failed to send frame (receiver closed)");
                }
            }
        }
    }

    /// Error callback (called from Objective-C on background thread)
    extern "C" fn error_callback(
        error_code: SCKErrorCode,
        error_message: *const c_char,
        user_data: *mut c_void,
    ) {
        unsafe {
            let ctx = &*(user_data as *mut CallbackContext);

            let msg = if error_message.is_null() {
                format!("ScreenCaptureKit error: {:?}", error_code)
            } else {
                let c_str = CStr::from_ptr(error_message);
                format!("ScreenCaptureKit error: {}", c_str.to_string_lossy())
            };

            tracing::error!("{}", msg);

            // Send to Rust receiver
            let _ = ctx.error_tx.send(msg);
        }
    }
}

impl Drop for ScreenCaptureKitCapture {
    fn drop(&mut self) {
        tracing::debug!("Dropping ScreenCaptureKitCapture");

        // Stop capture if still running
        if self.is_started {
            let _ = self.stop();
        }

        // CRITICAL: Drain frame queue to free memory immediately!
        // Without this, frames can accumulate in replayd's memory (6GB+ leak observed)
        // Use try_lock to avoid panic when called from async context
        if let Ok(mut rx) = self.frame_rx.try_lock() {
            let mut drained = 0;
            while rx.try_recv().is_ok() {
                drained += 1;
            }
            drop(rx); // Release lock

            if drained > 0 {
                tracing::debug!(
                    "Drained {} queued frames during cleanup (~{} MB freed)",
                    drained,
                    drained * 8 // Approximate: 1920×1080×4 bytes ≈ 8MB per frame
                );
            }
        }

        // Destroy capturer
        unsafe {
            sck_destroy_capturer(self.handle);
        }

        // Cleanup context
        unsafe {
            let _ = Box::from_raw(self.ctx_ptr);
        }

        tracing::debug!("ScreenCaptureKitCapture dropped");
    }
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_availability() {
        let available = ScreenCaptureKitCapture::is_available();
        println!("ScreenCaptureKit available: {}", available);

        // On macOS 12.3+, should be true
        if cfg!(target_os = "macos") {
            // Can't assert since it depends on OS version
            println!("Running on macOS, availability: {}", available);
        }
    }

    #[tokio::test]
    async fn test_create_and_capture() {
        if !ScreenCaptureKitCapture::is_available() {
            println!("Skipping test: ScreenCaptureKit not available");
            return;
        }

        let mut capture = ScreenCaptureKitCapture::new(
            0,  // Main display
            0,  // Native width
            0,  // Native height
            30, // 30 FPS
        )
        .expect("Failed to create capturer");

        capture.start().expect("Failed to start capture");

        println!("Waiting for frames...");

        // Get a few frames
        for i in 0..5 {
            let frame =
                tokio::time::timeout(std::time::Duration::from_secs(2), capture.next_frame())
                    .await
                    .expect("Timeout waiting for frame")
                    .expect("No frame received");

            println!(
                "Frame {}: {}x{}, {} bytes, stride: {}",
                i,
                frame.width,
                frame.height,
                frame.data.len(),
                frame.bytes_per_row
            );

            assert!(frame.width > 0);
            assert!(frame.height > 0);
            assert!(!frame.data.is_empty());

            // Test pixel access
            if let Some(rgb) = frame.to_rgb(0, 0) {
                println!("  First pixel RGB: ({}, {}, {})", rgb.r, rgb.g, rgb.b);
            }
        }

        capture.stop().expect("Failed to stop capture");
        println!("Test completed successfully");
    }

    #[test]
    fn test_raw_frame_pixel_access() {
        // Create a fake 2x2 BGRA frame
        let data = vec![
            255, 0, 0, 255, // Pixel (0,0): Blue
            0, 255, 0, 255, // Pixel (1,0): Green
            0, 0, 255, 255, // Pixel (0,1): Red
            255, 255, 255, 255, // Pixel (1,1): White
        ];

        let frame = RawFrame {
            data,
            width: 2,
            height: 2,
            bytes_per_row: 8,
            timestamp_ns: 0,
        };

        // Test pixel (0,0) - should be Blue
        let (r, g, b, a) = frame.get_pixel(0, 0).unwrap();
        assert_eq!((r, g, b, a), (0, 0, 255, 255));

        // Test pixel (1,0) - should be Green
        let (r, g, b, a) = frame.get_pixel(1, 0).unwrap();
        assert_eq!((r, g, b, a), (0, 255, 0, 255));

        // Test pixel (0,1) - should be Red
        let (r, g, b, a) = frame.get_pixel(0, 1).unwrap();
        assert_eq!((r, g, b, a), (255, 0, 0, 255));

        // Test pixel (1,1) - should be White
        let (r, g, b, a) = frame.get_pixel(1, 1).unwrap();
        assert_eq!((r, g, b, a), (255, 255, 255, 255));

        // Test out of bounds
        assert!(frame.get_pixel(2, 0).is_none());
        assert!(frame.get_pixel(0, 2).is_none());

        // Test RGB conversion
        let rgb = frame.to_rgb(0, 0).unwrap();
        assert_eq!((rgb.r, rgb.g, rgb.b), (0, 0, 255));
    }
}
