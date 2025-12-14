//! Shared state for API and controller communication
//!
//! Provides thread-safe state that can be modified via REST API
//! and read by the controller loop.

mod control;
mod mode;

use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::config::Config;

pub use control::ControlState;
pub use mode::Mode;

/// Thread-safe shared state type
pub type SharedState = Arc<RwLock<ControlState>>;

/// Create a new shared state instance with config
pub fn new_shared_state(config_path: PathBuf, config: Config) -> SharedState {
    Arc::new(RwLock::new(ControlState::new(config_path, config)))
}
