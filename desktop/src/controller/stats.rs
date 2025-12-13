//! Controller statistics tracking and logging

use std::time::Instant;

use super::state::SerialState;

/// Interval between stats logging
const STATS_INTERVAL_SECS: u64 = 10;

/// Runtime statistics for monitoring
pub struct Stats {
    frame_count: u64,
    send_count: u64,
    error_count: u64,
    slow_frames: u64,
    start_time: Instant,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            frame_count: 0,
            send_count: 0,
            error_count: 0,
            slow_frames: 0,
            start_time: Instant::now(),
        }
    }

    /// Record a processed frame
    pub fn record_frame(&mut self) {
        self.frame_count += 1;
    }

    /// Record a successful send
    pub fn record_send(&mut self) {
        self.send_count += 1;
    }

    /// Record an error
    pub fn record_error(&mut self) {
        self.error_count += 1;
    }

    /// Record a slow frame (exceeded target frame time)
    pub fn record_slow_frame(&mut self) {
        self.slow_frames += 1;
    }

    /// Check if it's time to log stats
    pub fn should_log(&self) -> bool {
        self.start_time.elapsed().as_secs() >= STATS_INTERVAL_SECS
    }

    /// Log current stats and reset counters
    pub fn log_and_reset(&mut self, serial_state: SerialState) {
        let elapsed = self.start_time.elapsed().as_secs_f64();

        let fps = self.frame_count as f64 / elapsed;
        let send_rate = self.send_count as f64 / elapsed;
        let error_rate = self.error_count as f64 / elapsed;

        let send_percentage = if self.frame_count > 0 {
            (self.send_count as f64 / self.frame_count as f64) * 100.0
        } else {
            0.0
        };

        let slow_frame_percentage = if self.frame_count > 0 {
            (self.slow_frames as f64 / self.frame_count as f64) * 100.0
        } else {
            0.0
        };

        tracing::info!(
            fps = %format_args!("{:.1}", fps),
            send_rate = %format_args!("{:.1}", send_rate),
            send_pct = %format_args!("{:.0}%", send_percentage),
            slow_frames = %format_args!("{:.1}%", slow_frame_percentage),
            error_rate = %format_args!("{:.2}", error_rate),
            serial_status = %serial_state,
            frames = self.frame_count,
            sends = self.send_count,
            errors = self.error_count,
            "Controller stats"
        );

        // Reset counters
        self.frame_count = 0;
        self.send_count = 0;
        self.error_count = 0;
        self.slow_frames = 0;
        self.start_time = Instant::now();
    }
}

impl Default for Stats {
    fn default() -> Self {
        Self::new()
    }
}
