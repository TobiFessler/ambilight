//! Frame processing and send decision logic

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;

use crate::config::ControllerConfig;

/// Frame handler for deciding when to send frames
pub struct FrameHandler {
    config: ControllerConfig,
}

/// Decision about whether to send a frame
#[derive(Debug)]
#[allow(dead_code)]
pub enum SendDecision {
    Send(SendReason),
    Skip(SkipReason),
}

/// Reason for sending a frame
#[derive(Debug)]
pub enum SendReason {
    FirstFrame,
    ContentChanged,
    IdleTimeout,
}

/// Reason for skipping a frame
#[derive(Debug)]
pub enum SkipReason {
    ZeroFrameThreshold,
    Unchanged,
}

impl FrameHandler {
    pub fn new(config: ControllerConfig) -> Self {
        Self { config }
    }

    /// Determine if payload should be sent based on change detection and idle timeout
    pub fn should_send(
        &self,
        payload: &[u8],
        is_zero: bool,
        zero_frame_count: u32,
        last_hash: Option<u64>,
        last_send_time: Instant,
    ) -> SendDecision {
        // Skip initial zero frames (screen may be transitioning)
        if is_zero && zero_frame_count < self.config.zero_frame_threshold {
            tracing::trace!(
                "Skipping zero frame ({}/{})",
                zero_frame_count,
                self.config.zero_frame_threshold
            );
            return SendDecision::Skip(SkipReason::ZeroFrameThreshold);
        }

        let current_hash = Self::hash_payload(payload);

        // Always send if no previous hash (first frame)
        if let Some(last_hash) = last_hash {
            // Send if content changed
            if last_hash != current_hash {
                tracing::trace!("Payload changed (hash differs), sending");
                return SendDecision::Send(SendReason::ContentChanged);
            }
        } else {
            tracing::debug!("First frame, sending");
            return SendDecision::Send(SendReason::FirstFrame);
        }

        // Send if idle timeout exceeded (keepalive)
        let elapsed = last_send_time.elapsed();
        if elapsed.as_secs_f64() >= self.config.max_idle_time_secs {
            tracing::trace!(
                "Max idle time exceeded ({:.1}s), resending (keepalive)",
                elapsed.as_secs_f64()
            );
            return SendDecision::Send(SendReason::IdleTimeout);
        }

        SendDecision::Skip(SkipReason::Unchanged)
    }

    /// Hash payload for change detection
    pub fn hash_payload(payload: &[u8]) -> u64 {
        let mut hasher = DefaultHasher::new();
        payload.hash(&mut hasher);
        hasher.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> ControllerConfig {
        ControllerConfig {
            fps_cap: 30.0,
            max_idle_time_secs: 4.0,
            zero_frame_threshold: 3,
            max_capture_retries: 3,
            retry_backoff_ms: 50,
        }
    }

    #[test]
    fn first_frame_always_sends() {
        let handler = FrameHandler::new(test_config());
        let payload = vec![0xFF, 1, 2, 3];

        let decision = handler.should_send(&payload, false, 0, None, Instant::now());

        assert!(matches!(
            decision,
            SendDecision::Send(SendReason::FirstFrame)
        ));
    }

    #[test]
    fn unchanged_content_skips() {
        let handler = FrameHandler::new(test_config());
        let payload = vec![0xFF, 1, 2, 3];
        let hash = FrameHandler::hash_payload(&payload);

        let decision = handler.should_send(&payload, false, 0, Some(hash), Instant::now());

        assert!(matches!(
            decision,
            SendDecision::Skip(SkipReason::Unchanged)
        ));
    }

    #[test]
    fn changed_content_sends() {
        let handler = FrameHandler::new(test_config());
        let old_payload = vec![0xFF, 1, 2, 3];
        let new_payload = vec![0xFF, 4, 5, 6];
        let old_hash = FrameHandler::hash_payload(&old_payload);

        let decision = handler.should_send(&new_payload, false, 0, Some(old_hash), Instant::now());

        assert!(matches!(
            decision,
            SendDecision::Send(SendReason::ContentChanged)
        ));
    }

    #[test]
    fn zero_frames_below_threshold_skip() {
        let handler = FrameHandler::new(test_config());
        let payload = vec![0xFF, 0, 0, 0];

        // Zero frame count 1, threshold 3 -> skip
        let decision = handler.should_send(&payload, true, 1, None, Instant::now());

        assert!(matches!(
            decision,
            SendDecision::Skip(SkipReason::ZeroFrameThreshold)
        ));
    }

    #[test]
    fn zero_frames_at_threshold_sends() {
        let handler = FrameHandler::new(test_config());
        let payload = vec![0xFF, 0, 0, 0];

        // Zero frame count 3, threshold 3 -> send (first frame)
        let decision = handler.should_send(&payload, true, 3, None, Instant::now());

        assert!(matches!(
            decision,
            SendDecision::Send(SendReason::FirstFrame)
        ));
    }
}
