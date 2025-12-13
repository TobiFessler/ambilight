# Ambilight Firmware

ESP8266 firmware for controlling APA102 LED strips. Receives RGB data via serial and displays it with smooth color transitions.

## Requirements

### Software

- [PlatformIO](https://platformio.org/) (CLI or IDE plugin)

### Hardware

- **Microcontroller**: NodeMCU v2 (ESP8266)
- **LEDs**: APA102 strip (134 LEDs default, configurable)
- **Wiring**:
  - Data: GPIO13 (D7)
  - Clock: GPIO14 (D5)
- **Power**: 5V supply (calculate ~60mA per LED at full white)

## Build & Upload

```bash
# Build
pio run

# Upload to ESP8266
pio run -t upload

# Monitor serial output (for debugging)
pio device monitor
```

**Important**: The desktop app must be stopped before uploading! Otherwise the serial port is busy.

```bash
# If using LaunchAgent:
cd ../desktop && ./scripts/stop.sh

# Then upload:
pio run -t upload

# Restart desktop app after upload:
cd ../desktop && ./scripts/start.sh
```

## Configuration

All settings are in `include/config.h`.

> **Important**: Some values must match the desktop app's [`config.toml`](../desktop/config.toml):
> - `NUM_LEDS` = sum of `top + right + bottom + left` from desktop config
> - `BAUD_RATE` = `baud_rate` from desktop config
> - `CHUNK_SIZE` = `max_chunk_size` from desktop config
> - `FADE_TIMEOUT` must be > `max_idle_time_secs` from desktop config

```cpp
// LED Strip
#define NUM_LEDS 134      // Must match desktop: top + right + bottom + left
#define CHIPSET APA102    // LED type (APA102, WS2812, SK9822, etc.)
#define DATA_PIN D7       // GPIO13
#define CLOCK_PIN D5      // GPIO14

// Blend Mode
#define BLEND_MODE BLEND_BALANCED  // BLEND_VERY_SMOOTH, BLEND_SMOOTH, BLEND_BALANCED, BLEND_FAST, BLEND_VERY_FAST, BLEND_NONE

// Serial (must match desktop config.toml)
#define BAUD_RATE 115200
#define SERIAL_RX_BUFFER 512
#define CHUNK_SIZE 512

// Timing
#define FADE_TIMEOUT 5    // Seconds until fade to black (desktop max_idle_time_secs must be less)
#define TARGET_FPS 60     // LED refresh rate
```

## Project Structure

```
firmware/
├── include/
│   └── config.h           # All user configuration
├── src/
│   ├── main.cpp           # Main loop & setup
│   ├── Stripe.h/.cpp      # LED control
│   └── SerialProtocol.h/.cpp
└── platformio.ini
```

## Serial Protocol

- Baud rate: 115200
- Start byte: `0xFF`
- Payload: `NUM_LEDS * 3` bytes (RGB per LED)
- LED order: bottom (reversed) -> left (reversed) -> top -> right

## Features

- Smooth color blending via FastLED `nblend()`
- Configurable blend speed (from very smooth to instant)
- Auto-fade to black after timeout without data
- Chunked serial reading for reliable data transfer
- 60 FPS LED refresh rate

## License

MIT
