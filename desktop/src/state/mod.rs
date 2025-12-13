//! Shared state for API and controller communication
//!
//! Provides thread-safe state that can be modified via REST API
//! and read by the controller loop.

mod control;
mod mode;

use std::sync::Arc;
use tokio::sync::RwLock;

pub use control::ControlState;
pub use mode::Mode;

/// Thread-safe shared state type
pub type SharedState = Arc<RwLock<ControlState>>;

/// Create a new shared state instance with default values
pub fn new_shared_state() -> SharedState {
    Arc::new(RwLock::new(ControlState::default()))
}
