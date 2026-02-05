//! LED strip domain module
//!
//! Contains all types and logic related to LED color management,
//! physical strip layout, and serial protocol encoding.

mod assembly;
mod brightness;
mod edge_colors;
mod masking;
mod protocol;
mod rgb;
mod strip;

// Public types
pub use edge_colors::EdgeColors;
pub use rgb::RGB;
pub use strip::{Direction, Edge, StartCorner, StripConfig};

// Public functions
pub use assembly::assemble_leds;
pub use brightness::apply_brightness;
pub use masking::apply_standing_desk_mask;
pub use protocol::{create_payload, is_zero_frame, START_BYTE};

// Type alias for backwards compatibility with config
pub type LedsConfig = StripConfig;
