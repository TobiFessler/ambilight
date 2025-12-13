#ifndef CONFIG_H
#define CONFIG_H

// =============================================================================
// LED STRIP CONFIGURATION
// =============================================================================

// Number of addressable LEDs in the strip
#define NUM_LEDS 134

// LED chipset (APA102, WS2812, SK9822, etc.)
#define CHIPSET APA102

// GPIO pins (NodeMCU v2)
#define DATA_PIN  D7
#define CLOCK_PIN D5

// =============================================================================
// BLEND MODE CONFIGURATION
// =============================================================================

// Controls smoothness of color transitions
// Lower value = smoother/slower, higher = snappier/faster
enum BlendMode {
  BLEND_VERY_SMOOTH = 8,    // Very smooth, slow transitions
  BLEND_SMOOTH      = 32,   // Smooth transitions
  BLEND_BALANCED    = 64,   // Balanced blend
  BLEND_FAST        = 128,  // Fast with minimal smoothing
  BLEND_VERY_FAST   = 192,  // Very fast, almost instant
  BLEND_NONE        = 255   // Instant, no blend
};

#define BLEND_MODE BLEND_BALANCED

// =============================================================================
// SERIAL PROTOCOL CONFIGURATION
// =============================================================================

#define BAUD_RATE        115200
#define SERIAL_RX_BUFFER 512
#define CHUNK_SIZE       512

// =============================================================================
// TIMING CONFIGURATION
// =============================================================================

// Seconds without data before LEDs fade to black
#define FADE_TIMEOUT 5

// Target refresh rate for LED updates
#define TARGET_FPS 60
#define FRAME_TIME_MICROS (1000000 / TARGET_FPS)

#endif
