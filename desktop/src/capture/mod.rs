//! Screen capture using ScreenCaptureKit (macOS 12.3+)

pub mod region;
pub mod screencapturekit;

pub use screencapturekit::{RawFrame, ScreenCaptureKitCapture};

use region::Region;

use crate::config::{CaptureConfig, LedsConfig};
use crate::error::CaptureError;
use crate::led::{Edge, EdgeColors, RGB};

pub struct ScreenCapture {
    capturer: ScreenCaptureKitCapture,
    leds: LedsConfig,
    config: CaptureConfig,
    display_id: u32,
}

impl ScreenCapture {
    /// Creates a new ScreenCapture instance
    ///
    /// # Arguments
    /// * `leds` - LED counts per edge
    /// * `config` - Capture settings (areas, scale_factor)
    /// * `display_id` - CGDirectDisplayID to capture (0 = main display)
    /// * `fps` - Target frames per second (default: 20.0)
    pub fn new(
        leds: LedsConfig,
        config: CaptureConfig,
        display_id: u32,
        fps: f64,
    ) -> Result<Self, CaptureError> {
        tracing::info!(
            "Initializing ScreenCaptureKit (GPU-accelerated, display={}, 0-{} FPS)",
            display_id,
            fps as u32
        );

        let capturer = ScreenCaptureKitCapture::new(display_id, 0, 0, fps as u32)
            .map_err(|e| CaptureError::InitializationFailed(e.to_string()))?;

        Ok(Self {
            capturer,
            leds,
            config,
            display_id,
        })
    }

    pub fn start(&mut self) -> Result<(), CaptureError> {
        self.capturer
            .start()
            .map_err(|e| CaptureError::InitializationFailed(e.to_string()))
    }

    pub fn restart(&mut self, display_id: u32, fps: f64) -> Result<(), CaptureError> {
        tracing::info!(
            "Restarting ScreenCaptureKit (display={}, 0-{} FPS)",
            display_id,
            fps as u32
        );

        self.display_id = display_id;
        self.capturer = ScreenCaptureKitCapture::new(display_id, 0, 0, fps as u32)
            .map_err(|e| CaptureError::InitializationFailed(e.to_string()))?;

        self.start()
    }

    pub async fn capture_frame(&mut self) -> Result<EdgeColors, CaptureError> {
        let frame = match self.capturer.next_frame().await {
            Some(f) => f,
            None => {
                if let Some(error) = self.capturer.poll_error() {
                    tracing::error!("ScreenCaptureKit error: {}", error);
                    return Err(CaptureError::DisplayDisconnected);
                }
                return Err(CaptureError::Timeout);
            }
        };

        Ok(EdgeColors {
            top: self.extract_edge(&frame, Edge::Top),
            right: self.extract_edge(&frame, Edge::Right),
            bottom: self.extract_edge(&frame, Edge::Bottom),
            left: self.extract_edge(&frame, Edge::Left),
        })
    }

    /// Extracts LED colors from a screen edge
    ///
    /// Divides the edge region into segments (one per LED) and samples
    /// pixels within each segment to produce an average color.
    fn extract_edge(&self, frame: &RawFrame, edge: Edge) -> Vec<RGB> {
        let led_count = self.leds.edge_count(edge) as u32;
        let region = self.edge_region(frame, edge);
        let stride = self.config.scale_factor as u32;

        (0..led_count)
            .map(|i| {
                let segment = region.segment(i, led_count, edge.is_horizontal());
                self.sample_average(frame, &segment, stride)
            })
            .collect()
    }

    /// Calculates the bounding box for an edge region
    fn edge_region(&self, frame: &RawFrame, edge: Edge) -> Region {
        match edge {
            Edge::Top => {
                let h = (frame.height as f32 * self.config.top_area as f32 / 100.0) as u32;
                Region::new(0, 0, frame.width, h.max(1))
            }
            Edge::Bottom => {
                let h = (frame.height as f32 * self.config.bottom_area as f32 / 100.0) as u32;
                Region::new(
                    0,
                    frame.height.saturating_sub(h.max(1)),
                    frame.width,
                    frame.height,
                )
            }
            Edge::Left => {
                let w = (frame.width as f32 * self.config.left_area as f32 / 100.0) as u32;
                Region::new(0, 0, w.max(1), frame.height)
            }
            Edge::Right => {
                let w = (frame.width as f32 * self.config.right_area as f32 / 100.0) as u32;
                Region::new(
                    frame.width.saturating_sub(w.max(1)),
                    0,
                    frame.width,
                    frame.height,
                )
            }
        }
    }

    /// Samples pixels in a region and returns the average color
    fn sample_average(&self, frame: &RawFrame, region: &Region, stride: u32) -> RGB {
        let mut r_sum = 0u32;
        let mut g_sum = 0u32;
        let mut b_sum = 0u32;
        let mut count = 0u32;

        let mut y = region.y_start;
        while y < region.y_end {
            let mut x = region.x_start;
            while x < region.x_end {
                if let Some(rgb) = frame.to_rgb(x, y) {
                    r_sum += rgb.r as u32;
                    g_sum += rgb.g as u32;
                    b_sum += rgb.b as u32;
                    count += 1;
                }
                x += stride;
            }
            y += stride;
        }

        if count > 0 {
            RGB::new(
                (r_sum / count) as u8,
                (g_sum / count) as u8,
                (b_sum / count) as u8,
            )
        } else {
            RGB::black()
        }
    }
}
