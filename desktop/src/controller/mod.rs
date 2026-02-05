//! Main controller module
//!
//! Orchestrates screen capture, LED processing, and serial transmission.

mod frame_handler;
mod state;
mod stats;

use std::time::{Duration, Instant};

use anyhow::Context as _;

use crate::capture::ScreenCapture;
use crate::config::{Config, ControllerConfig, LedsConfig};
use crate::display_monitor::DisplayMonitor;
use crate::error::CaptureError;
use crate::led::{
    apply_brightness, apply_standing_desk_mask, assemble_leds, create_payload, is_zero_frame, RGB,
};
use crate::serial::SerialConnection;
use crate::state::{Mode, SharedState};

use frame_handler::{FrameHandler, SendDecision};
use state::{ControllerState, SerialState, RECONNECT_BACKOFF_INITIAL_MS};
use stats::Stats;

/// Main controller state
pub struct Controller {
    capture: ScreenCapture,
    serial: Option<SerialConnection>,
    serial_config: crate::config::SerialConfig,
    display_monitor: DisplayMonitor,
    config: ControllerConfig,
    leds_config: LedsConfig,
    state: ControllerState,
    stats: Stats,
    frame_handler: FrameHandler,
    shared_state: SharedState,
}

impl Controller {
    pub async fn new(config: Config, shared_state: SharedState) -> anyhow::Result<Self> {
        // Create display monitor first to get display_id
        let mut display_monitor = DisplayMonitor::new(config.display);
        let display_id = display_monitor.get_display_id_or_default();

        tracing::info!("Using display_id={} for capture", display_id);

        // IMPORTANT: FPS must match controller target to prevent frame queue buildup
        let mut capture = ScreenCapture::new(
            config.leds.clone(),
            config.capture.clone(),
            display_id,
            config.controller.fps_cap,
        )
        .context("Failed to initialize screen capture backend")?;

        capture.start().context("Failed to start capture backend")?;

        // Try to connect to serial port, but don't fail if not found
        let (serial, initial_serial_state) = match SerialConnection::new(config.serial.clone()) {
            Ok(conn) => {
                tracing::info!("Serial port connected on startup");
                (Some(conn), SerialState::Connected)
            }
            Err(e) => {
                tracing::warn!("Serial port not available on startup: {}. Will retry...", e);
                (None, SerialState::Disconnected)
            }
        };

        let frame_handler = FrameHandler::new(config.controller.clone());
        let mut state = ControllerState::new();
        state.serial_state = initial_serial_state;

        Ok(Self {
            capture,
            serial,
            serial_config: config.serial,
            display_monitor,
            config: config.controller,
            leds_config: config.leds,
            state,
            stats: Stats::new(),
            frame_handler,
            shared_state,
        })
    }

    #[tracing::instrument(skip(self), name = "controller_run")]
    pub async fn run(&mut self) -> anyhow::Result<()> {
        let frame_duration = Duration::from_secs_f64(1.0 / self.config.fps_cap);
        // Allow 10% tolerance for "slow frame" detection (sleep timing isn't perfect)
        let slow_threshold = Duration::from_secs_f64(1.0 / self.config.fps_cap * 1.10);

        tracing::info!("Main loop started (target: {:.1} FPS)", self.config.fps_cap);

        loop {
            let frame_start = Instant::now();

            // Read shared control state
            let control = self.shared_state.read().await;
            let enabled = control.enabled;
            let mode = control.mode;
            let brightness = control.brightness;
            let solid_color = control.solid_color;
            let standing_desk_mode = control.standing_desk_mode;
            let serial_release_requested = control.serial_release_requested;
            drop(control);

            // Immediately release serial port if requested (for firmware updates)
            if serial_release_requested && self.serial.is_some() {
                tracing::info!("Releasing serial port for firmware update");
                self.serial = None;
                self.state.serial_state = SerialState::Disconnected;
                let display_connected = self.display_monitor.check_connected();
                self.update_connection_status(false, display_connected)
                    .await;
            }

            // Handle power off: send black to LEDs immediately
            if !enabled {
                self.handle_disabled_state().await;
                continue;
            }

            // Transition from off -> on
            if !self.state.was_enabled {
                tracing::info!("Power enabled via API");
                self.state.was_enabled = true;
                self.state.last_payload_hash = None; // Force resend on next frame
            }

            let display_connected = self.display_monitor.check_connected();
            let serial_connected = self.state.serial_state == SerialState::Connected;

            // Update connection status in shared state for API
            self.update_connection_status(serial_connected, display_connected)
                .await;

            if !display_connected {
                self.handle_display_disconnected().await;
                continue;
            }

            // Handle display reconnection
            if self.state.display_was_disconnected && !self.handle_display_reconnected().await {
                continue;
            }

            // Capture frame with retry logic
            let capture_start = Instant::now();
            let edges_result = self.capture_with_retry().await;

            let edges = match edges_result {
                Ok(e) => e,
                Err(CaptureError::DisplayDisconnected) => {
                    tracing::warn!(
                        "Capture stream died (DisplayDisconnected) - marking as disconnected"
                    );
                    self.state.display_was_disconnected = true;
                    self.state.last_payload_hash = None;
                    self.state.last_payload = None;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
                Err(CaptureError::Timeout) => {
                    self.handle_capture_timeout().await;
                    continue;
                }
                Err(e) => {
                    tracing::error!("Fatal capture error: {}", e);
                    return Err(e.into());
                }
            };
            let capture_duration = capture_start.elapsed();

            // Apply standing desk mask before assembly if enabled
            let mut edges = edges;
            if standing_desk_mode {
                apply_standing_desk_mask(&mut edges, 8);
            }

            // Process frame: assemble LEDs and apply brightness
            let mut leds = match mode {
                Mode::Ambilight => assemble_leds(edges, &self.leds_config),
                Mode::Solid => vec![solid_color; self.leds_config.total()],
            };
            apply_brightness(&mut leds, brightness);

            // Create payload and check if zero frame
            let payload = create_payload(&leds);
            let is_zero = is_zero_frame(&leds);
            if is_zero {
                self.state.zero_frame_count += 1;
            } else {
                self.state.zero_frame_count = 0;
            }

            // Try to reconnect serial if disconnected
            if self.state.serial_state != SerialState::Connected {
                self.try_reconnect().await;
            }

            // Decide whether to send and send if needed
            if self.state.serial_state == SerialState::Connected {
                self.maybe_send_payload(&payload, is_zero).await;
            }

            self.stats.record_frame();

            // Maintain frame rate
            let elapsed = frame_start.elapsed();
            // Only count as "slow" if PROCESSING time (excluding capture wait) exceeds threshold
            // This avoids false positives when SCK delivers frames slowly (static content)
            let processing_time = elapsed - capture_duration;
            if elapsed < frame_duration {
                tokio::time::sleep(frame_duration - elapsed).await;
            } else if processing_time > slow_threshold {
                self.stats.record_slow_frame();
                tracing::warn!(
                    "Frame processing slow: {:.1}ms (target: {:.1}ms)",
                    processing_time.as_secs_f64() * 1000.0,
                    frame_duration.as_secs_f64() * 1000.0
                );
            }

            // Log stats periodically
            if self.stats.should_log() {
                self.stats.log_and_reset(self.state.serial_state);
            }
        }
    }

    /// Handle disabled state (power off)
    async fn handle_disabled_state(&mut self) {
        if self.state.was_enabled {
            // Transition from on -> off: send black frame
            tracing::info!("Power disabled via API - sending black to LEDs");
            let black_leds = vec![RGB::new(0, 0, 0); self.leds_config.total()];
            let black_payload = create_payload(&black_leds);

            if self.state.serial_state == SerialState::Connected {
                if let Some(ref mut serial) = self.serial {
                    match serial.send(&black_payload).await {
                        Ok(_) => {
                            tracing::debug!("Sent black frame ({} bytes)", black_payload.len());
                            self.state.last_payload = Some(black_payload);
                            self.state.last_payload_hash = None;
                        }
                        Err(e) => {
                            tracing::warn!("Failed to send black frame: {}", e);
                        }
                    }
                }
            }
            self.state.was_enabled = false;
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    /// Handle display disconnected state
    async fn handle_display_disconnected(&mut self) {
        if !self.state.display_was_disconnected {
            tracing::warn!("Display disconnected - pausing capture");
            self.state.display_was_disconnected = true;
            self.state.last_payload_hash = None;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    /// Handle display reconnection, returns true if successfully reconnected
    async fn handle_display_reconnected(&mut self) -> bool {
        tracing::info!("Display reconnected - waiting for ScreenCaptureKit initialization...");

        // Wait for macOS to fully initialize the display before restarting SCK
        // CGDisplay API sees the display before ScreenCaptureKit does
        tokio::time::sleep(Duration::from_secs(2)).await;

        let display_id = self.display_monitor.get_display_id_or_default();
        tracing::info!("Restarting capture backend (display_id={})...", display_id);

        match self.capture.restart(display_id, self.config.fps_cap) {
            Ok(_) => {
                self.state.display_was_disconnected = false;
                tracing::info!(
                    "Capture restarted successfully after display reconnect (display_id={})",
                    display_id
                );
                true
            }
            Err(e) => {
                tracing::error!("Failed to restart capture after display reconnect: {}", e);
                tokio::time::sleep(Duration::from_secs(1)).await;
                false
            }
        }
    }

    /// Handle capture timeout (static content)
    async fn handle_capture_timeout(&mut self) {
        // No new frame - check if keepalive resend needed
        if let Some(last_payload) = &self.state.last_payload {
            let elapsed = self.state.last_send_time.elapsed();
            if elapsed.as_secs_f64() >= self.config.max_idle_time_secs {
                tracing::debug!(
                    "Max idle time ({:.1}s) exceeded - resending to prevent ESP8266 fade-to-black",
                    self.config.max_idle_time_secs
                );

                if self.state.serial_state == SerialState::Connected {
                    if let Some(ref mut serial) = self.serial {
                        let payload_clone = last_payload.clone();
                        match serial.send(&payload_clone).await {
                            Ok(_) => {
                                tracing::trace!("Resent {} bytes (keepalive)", payload_clone.len());
                                self.state.last_send_time = Instant::now();
                                self.stats.record_send();
                            }
                            Err(e) => {
                                tracing::warn!("Serial resend failed: {}", e);
                                self.stats.record_error();
                                self.state.mark_serial_disconnected();
                            }
                        }
                    }
                }
            }
        }
    }

    /// Try to reconnect serial port
    #[tracing::instrument(skip(self), level = "debug")]
    async fn try_reconnect(&mut self) {
        // Skip reconnect if user released port for firmware update
        let control = self.shared_state.read().await;
        if control.serial_release_requested {
            return;
        }
        drop(control);

        let elapsed = self.state.last_reconnect_attempt.elapsed();
        let backoff = Duration::from_millis(self.state.reconnect_backoff_ms);

        if elapsed < backoff {
            return;
        }

        self.state.mark_serial_reconnecting();
        tracing::info!(
            "Attempting serial connection (backoff: {}ms)...",
            self.state.reconnect_backoff_ms
        );

        // Try to reconnect existing connection or create new one
        let result = if let Some(ref mut serial) = self.serial {
            serial.reconnect()
        } else {
            // No connection exists, try to create one
            match SerialConnection::new(self.serial_config.clone()) {
                Ok(conn) => {
                    self.serial = Some(conn);
                    Ok(())
                }
                Err(e) => Err(e),
            }
        };

        match result {
            Ok(_) => {
                tracing::info!("Serial connected successfully");
                self.state.mark_serial_connected();
            }
            Err(e) => {
                tracing::debug!("Serial connection failed: {}. Will retry...", e);
                self.state.serial_state = SerialState::Disconnected;
                self.state.last_reconnect_attempt = Instant::now();
                self.state.increase_reconnect_backoff();
            }
        }
    }

    /// Capture frame with retry logic
    #[tracing::instrument(skip(self), level = "trace")]
    async fn capture_with_retry(&mut self) -> Result<crate::led::EdgeColors, CaptureError> {
        let mut retries = 0;
        let mut backoff_ms = self.config.retry_backoff_ms;

        loop {
            match self.capture.capture_frame().await {
                Ok(edges) => return Ok(edges),
                Err(e) if e.is_transient() && retries < self.config.max_capture_retries => {
                    if matches!(e, CaptureError::Timeout) {
                        tracing::debug!(
                            "Capture timeout (static content likely), retry {}/{}",
                            retries + 1,
                            self.config.max_capture_retries
                        );
                    } else {
                        tracing::warn!(
                            "Transient capture error (retry {}/{}): {}",
                            retries + 1,
                            self.config.max_capture_retries,
                            e
                        );
                    }
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                    retries += 1;
                    backoff_ms *= 2;
                    if !matches!(e, CaptureError::Timeout) {
                        self.stats.record_error();
                    }
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Decide whether to send payload and send if needed
    async fn maybe_send_payload(&mut self, payload: &[u8], is_zero: bool) {
        let decision = self.frame_handler.should_send(
            payload,
            is_zero,
            self.state.zero_frame_count,
            self.state.last_payload_hash,
            self.state.last_send_time,
        );

        if let SendDecision::Send(_) = decision {
            if let Some(ref mut serial) = self.serial {
                match serial.send(payload).await {
                    Ok(_) => {
                        tracing::trace!("Sent {} bytes (zero_frame: {})", payload.len(), is_zero);
                        self.state.last_payload_hash = Some(FrameHandler::hash_payload(payload));
                        self.state.last_payload = Some(payload.to_vec());
                        self.state.last_send_time = Instant::now();
                        self.stats.record_send();
                    }
                    Err(e) => {
                        tracing::warn!("Serial send failed: {}", e);
                        self.stats.record_error();
                        self.state.serial_state = SerialState::Disconnected;
                        self.state.last_reconnect_attempt = Instant::now();
                        self.state.reconnect_backoff_ms = RECONNECT_BACKOFF_INITIAL_MS;
                    }
                }
            }
        }
    }

    /// Update connection status in shared state for API consumers
    async fn update_connection_status(&self, serial_connected: bool, display_connected: bool) {
        let control = self.shared_state.read().await;
        if control.serial_connected != serial_connected
            || control.display_connected != display_connected
        {
            drop(control);
            let mut control = self.shared_state.write().await;
            control.serial_connected = serial_connected;
            control.display_connected = display_connected;
        }
    }
}
