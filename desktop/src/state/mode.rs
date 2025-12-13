//! Operating mode for the LED strip

use serde::{Deserialize, Serialize};

/// Operating mode for the LED strip
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Normal screen capture mode
    Ambilight,
    /// Fixed solid color mode
    Solid,
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ambilight => write!(f, "ambilight"),
            Self::Solid => write!(f, "solid"),
        }
    }
}
