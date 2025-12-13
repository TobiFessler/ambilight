# Ambilight

DIY Ambilight for macOS. Captures screen edge colors and displays them on LED strips behind your monitor.

```
        ┌──────────────────────────────────────┐
        │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│
        │░┌──────────────────────────────────┐░│
        │░│                                  │░│
        │░│            Your Screen           │░│
        │░│                                  │░│
        │░└──────────────────────────────────┘░│
        │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│
        └──────────────────────────────────────┘
```

## Components

| Component | Description | Documentation |
|-----------|-------------|---------------|
| [desktop/](desktop/) | macOS screen capture app (Rust) | [README](desktop/README.md) |
| [firmware/](firmware/) | ESP8266 LED controller (PlatformIO) | [README](firmware/README.md) |
| [web/](web/) | Control dashboard (React) | [README](web/README.md) |

## Getting Started

### 1. Hardware Setup

See [firmware/README.md](firmware/README.md) for:
- Required components (ESP8266, APA102 LEDs, power supply)
- Wiring diagram
- Flashing the firmware

### 2. Desktop App

See [desktop/README.md](desktop/README.md) for:
- Building and running the capture app
- Configuration options
- Installing as background service

### 3. Web Dashboard (Optional)

See [web/README.md](web/README.md) for:
- Running the control panel
- Available controls (brightness, color modes)

## Requirements

### Software

- **macOS 12.3+** (ScreenCaptureKit)
- **Rust** (desktop app)
- **PlatformIO** (firmware)
- **Node.js 18+** (web dashboard)

### Hardware

- **LEDs**: APA102 LED strip
- **Controller**: ESP8266 (NodeMCU v2)
- **Power**: 5V supply (~60mA per LED at full white)
- **Connection**: USB serial between Mac and ESP8266

## Architecture

```
┌─────────────┐    Serial     ┌─────────────┐    SPI      ┌─────────────┐
│   Desktop   │──────────────▶│   ESP8266   │────────────▶│   APA102    │
│   (Rust)    │   115200 baud │  (Firmware) │             │    LEDs     │
└─────────────┘               └─────────────┘             └─────────────┘
       │
       │ REST API
       ▼
┌─────────────┐
│     Web     │
│  Dashboard  │
└─────────────┘
```

## Serial Protocol

- Start byte: `0xFF`
- Payload: RGB data per LED
- LED order: bottom (reversed) → left (reversed) → top → right
- Baud rate: 115200

## License

MIT