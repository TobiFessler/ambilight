# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

ESP8266-based ambilight controller for addressable LED strips. Receives RGB color data via serial and controls LEDs with smooth color transitions and auto-fade.

**Hardware Target**: NodeMCU v2 (ESP8266)
**LED Chipset**: APA102 (configurable in [config.h](include/config.h))

## Build Commands

```bash
pio run                      # Build
pio run -t upload            # Upload to device
pio device monitor           # Serial monitor (115200 baud)
pio run -t upload && pio device monitor  # Build, upload, monitor
pio run -t clean             # Clean build
```

## Project Structure

```
firmware/
├── include/
│   └── config.h           # All user configuration
├── src/
│   ├── main.cpp           # Main loop & setup
│   ├── Stripe.h           # LED control interface
│   ├── Stripe.cpp         # LED control implementation
│   ├── SerialProtocol.h   # Serial protocol interface
│   └── SerialProtocol.cpp # Serial protocol implementation
└── platformio.ini
```

## Configuration

All settings in [include/config.h](include/config.h):

```cpp
// LED Strip
#define NUM_LEDS 134
#define DATA_PIN D7
#define CLOCK_PIN D5
#define CHIPSET APA102

// Blend Mode (BLEND_VERY_SMOOTH, BLEND_SMOOTH, BLEND_BALANCED, BLEND_FAST, BLEND_VERY_FAST, BLEND_NONE)
#define BLEND_MODE BLEND_BALANCED

// Serial
#define BAUD_RATE 115200
#define SERIAL_RX_BUFFER 512
#define CHUNK_SIZE 512

// Timing
#define FADE_TIMEOUT 5
#define TARGET_FPS 60
```

## Architecture

**Stripe** - Wraps FastLED, manages smooth color transitions via dual-buffer (current/target) with `nblend()`

**SerialProtocol** - Handles framed serial communication (start byte 0xFF + RGB data)

**Data Flow**:
1. Wait for start byte (0xFF)
2. Read NUM_LEDS * 3 bytes RGB data
3. Update target buffer
4. Blend current toward target each frame
5. Auto-fade to black after FADE_TIMEOUT seconds without data

## Implementation Details

- Hardware SPI enabled (`FASTLED_ALL_PINS_HARDWARE_SPI`, `ESP8266_SPI`)
- SPI data rate: 40MHz
- Color order: BGR (typical for APA102)
- Brightness: Fixed at 255
