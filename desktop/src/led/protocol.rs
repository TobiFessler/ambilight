//! Serial protocol encoding for ESP8266

use super::rgb::RGB;

/// Start byte for serial protocol (signals beginning of frame)
pub const START_BYTE: u8 = 0xFF;

/// Create serial payload from LED colors
///
/// Format: `[START_BYTE][R0][G0][B0][R1][G1][B1]...[Rn][Gn][Bn]`
pub fn create_payload(leds: &[RGB]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(1 + leds.len() * 3);

    // Start byte
    payload.push(START_BYTE);

    // Flatten RGB values
    for led in leds {
        payload.push(led.r);
        payload.push(led.g);
        payload.push(led.b);
    }

    payload
}

/// Check if all LEDs are black (zero frame)
#[inline]
pub fn is_zero_frame(leds: &[RGB]) -> bool {
    leds.iter().all(RGB::is_black)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_payload() {
        let leds = vec![RGB::new(255, 0, 0), RGB::new(0, 255, 0)];

        let payload = create_payload(&leds);

        assert_eq!(payload.len(), 1 + 2 * 3); // START_BYTE + 2 LEDs * 3 bytes
        assert_eq!(payload[0], START_BYTE);
        assert_eq!(payload[1], 255); // R0
        assert_eq!(payload[2], 0); // G0
        assert_eq!(payload[3], 0); // B0
        assert_eq!(payload[4], 0); // R1
        assert_eq!(payload[5], 255); // G1
        assert_eq!(payload[6], 0); // B1
    }

    #[test]
    fn test_is_zero_frame() {
        let all_black = vec![RGB::black(), RGB::black()];
        assert!(is_zero_frame(&all_black));

        let with_color = vec![RGB::black(), RGB::new(1, 0, 0)];
        assert!(!is_zero_frame(&with_color));

        let empty: Vec<RGB> = vec![];
        assert!(is_zero_frame(&empty));
    }

    #[test]
    fn test_payload_empty() {
        let leds: Vec<RGB> = vec![];
        let payload = create_payload(&leds);
        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0], START_BYTE);
    }
}
