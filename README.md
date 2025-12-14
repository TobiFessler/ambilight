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

## Installation

### Quick Start (Pre-built Release)

1. **Download** the latest release for your Mac:
   - [Releases](https://github.com/TobiFessler/ambilight/releases)
   - Choose `ambilight-vX.X.X-macos-arm64.tar.gz` (Apple Silicon) or `-x64` (Intel)

2. **Install**:
   ```bash
   tar xzf ambilight-v*.tar.gz
   cd ambilight-v*
   ./install.sh
   ```

3. **Grant permissions** when prompted:
   - Screen Recording (required for capture)
   - The installer will ask for sudo password

4. **Done!** The service starts automatically at login.

### Installed Files

| Path | Description |
|------|-------------|
| `/usr/local/bin/ambilight-rust` | Binary |
| `~/.config/ambilight/config.toml` | Configuration |
| `~/Library/LaunchAgents/com.ambilight.rust.plist` | Auto-start service |
| `~/Library/Logs/ambilight-rust.log` | Logs |

### Useful Commands

```bash
# View logs
tail -f ~/Library/Logs/ambilight-rust.log

# Stop service
launchctl unload ~/Library/LaunchAgents/com.ambilight.rust.plist

# Start service
launchctl load ~/Library/LaunchAgents/com.ambilight.rust.plist

# Uninstall
./uninstall.sh
```

### Web Dashboard

Open http://127.0.0.1:7865 to control brightness, colors, and modes.

## Hardware Setup

See [firmware/README.md](firmware/README.md) for:
- Required components (ESP8266, APA102 LEDs, power supply)
- Wiring diagram
- Flashing the firmware

## Configuration

Edit `~/.config/ambilight/config.toml`:

```toml
[leds]
top = 48      # LEDs on top edge
right = 19   # LEDs on right edge
bottom = 48  # LEDs on bottom edge
left = 19    # LEDs on left edge

[serial]
port_patterns = ["usbmodem", "wchusbserial"]  # Auto-detect ESP8266

[controller]
fps_cap = 20.0  # Target refresh rate
```

Restart the service after changes.

## Building from Source

See component READMEs for build instructions:
- [desktop/](desktop/) - macOS capture app (Rust)
- [firmware/](firmware/) - ESP8266 controller (PlatformIO)
- [web/](web/) - Control dashboard (React)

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