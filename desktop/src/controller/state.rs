//! Controller internal state management

use std::time::Instant;

/// Reconnection backoff constants
pub const RECONNECT_BACKOFF_INITIAL_MS: u64 = 500;
pub const RECONNECT_BACKOFF_MAX_MS: u64 = 4000;
pub const RECONNECT_BACKOFF_MULTIPLIER: u64 = 2;

/// Serial connection state machine
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerialState {
    Connected,
    Disconnected,
    Reconnecting,
}

impl std::fmt::Display for SerialState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connected => write!(f, "connected"),
            Self::Disconnected => write!(f, "disconnected"),
            Self::Reconnecting => write!(f, "reconnecting"),
        }
    }
}

/// Controller runtime state
pub struct ControllerState {
    pub last_payload_hash: Option<u64>,
    pub last_send_time: Instant,
    pub zero_frame_count: u32,
    pub serial_state: SerialState,
    pub last_reconnect_attempt: Instant,
    pub reconnect_backoff_ms: u64,
    pub display_was_disconnected: bool,
    pub last_payload: Option<Vec<u8>>,
    /// Track if we were enabled last frame (to detect power off transition)
    pub was_enabled: bool,
}

impl ControllerState {
    pub fn new() -> Self {
        Self {
            last_payload_hash: None,
            last_send_time: Instant::now(),
            zero_frame_count: 0,
            serial_state: SerialState::Connected,
            last_reconnect_attempt: Instant::now(),
            reconnect_backoff_ms: RECONNECT_BACKOFF_INITIAL_MS,
            display_was_disconnected: false,
            last_payload: None,
            was_enabled: true,
        }
    }

    /// Reset reconnection backoff to initial value
    pub fn reset_reconnect_backoff(&mut self) {
        self.reconnect_backoff_ms = RECONNECT_BACKOFF_INITIAL_MS;
    }

    /// Increase reconnection backoff with exponential growth
    pub fn increase_reconnect_backoff(&mut self) {
        self.reconnect_backoff_ms = (self.reconnect_backoff_ms * RECONNECT_BACKOFF_MULTIPLIER)
            .min(RECONNECT_BACKOFF_MAX_MS);
    }

    /// Mark serial as disconnected and start backoff timer
    pub fn mark_serial_disconnected(&mut self) {
        self.serial_state = SerialState::Disconnected;
        self.last_reconnect_attempt = Instant::now();
        self.reset_reconnect_backoff();
    }

    /// Mark serial as reconnecting
    pub fn mark_serial_reconnecting(&mut self) {
        self.serial_state = SerialState::Reconnecting;
    }

    /// Mark serial as connected and reset backoff
    pub fn mark_serial_connected(&mut self) {
        self.serial_state = SerialState::Connected;
        self.reset_reconnect_backoff();
    }
}

impl Default for ControllerState {
    fn default() -> Self {
        Self::new()
    }
}
