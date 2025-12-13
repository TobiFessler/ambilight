# Ambilight Desktop

macOS screen capture application for the Ambilight project. Captures screen edge colors via ScreenCaptureKit and sends RGB data to ESP8266 over serial.

## Requirements

- macOS 12.3+ (ScreenCaptureKit)
- Xcode Command Line Tools (`xcode-select --install`)
- Rust 1.75+
- Screen Recording permission

## Quick Start

```bash
# Build
cargo build --release

# Run
RUST_LOG=info ./target/release/ambilight-rust

# If successful, optionally install as LaunchAgent to run automatically on login
# See INSTALL.md for details
./scripts/install.sh
```

## Configuration

All settings are in `config.toml`. The app looks for this file in the working directory.

### LED Layout

> **Important**: The sum of `top + right + bottom + left` must equal `NUM_LEDS` in the firmware's [`config.h`](../firmware/include/config.h).
> Example: 48 + 19 + 48 + 19 = 134 LEDs

```toml
[leds]
top = 48      # LEDs on top edge
right = 19    # LEDs on right edge
bottom = 48   # LEDs on bottom edge
left = 19     # LEDs on left edge

# Where the LED strip data wire connects
# Options: top_left, top_right, bottom_right, bottom_left
start_corner = "bottom_right"

# Direction LEDs are wired from start_corner
# Options: clockwise, counter_clockwise
direction = "clockwise"
```

### Screen Capture

```toml
[capture]
# How much of each screen edge to sample (percentage of screen dimension)
# Higher = samples deeper into the screen, lower = only the very edge
top_area = 25
right_area = 25
bottom_area = 25
left_area = 25

# Pixel sampling rate (sample every Nth pixel)
# Higher = faster but less accurate colors
# 10 means sample 1% of pixels (1/10 x 1/10)
scale_factor = 10
```

### Serial Connection

> **Important**: `baud_rate` and `max_chunk_size` must match the firmware's [`config.h`](../firmware/include/config.h) (`BAUD_RATE`, `CHUNK_SIZE`).

```toml
[serial]
baud_rate = 115200
timeout_ms = 1000
max_chunk_size = 512    # USB buffer limit

# Auto-discovery patterns (first match wins)
port_patterns = ["usbmodem", "wchusbserial", "usbserial"]

# Or force a specific port:
# explicit_port = "/dev/cu.usbmodem1101"
```

### Controller

```toml
[controller]
# Target FPS (20-30 recommended)
# Higher = more responsive but more CPU usage
fps_cap = 20.0

# Resend last frame after this many seconds of no changes
# MUST be < FADE_TIMEOUT in firmware config.h (default: 5s)
max_idle_time_secs = 4.0

# Only send black frame after N consecutive black captures
# Prevents flickering during fade-outs
zero_frame_threshold = 3

# Error recovery
max_capture_retries = 5
retry_backoff_ms = 100
```

### Display Selection & Monitoring

Selects which display to capture by vendor/model/serial number.
Also automatically pauses capture when the display disconnects.

```toml
[display]
enabled = true          # If false, captures from main display (0)
check_interval = 5.0    # Seconds between connection checks

# Get these values with: cargo run --example display_info
vendor_number = 7789
model_number = 30550
serial_number = 437827
```

### REST API

```toml
[api]
enabled = true
host = "127.0.0.1"      # Use "0.0.0.0" for network access
port = 7865

# Serve web frontend (build with: cd ../web && npm run build)
web_dir = "../web/dist"
```

**Endpoints:**
- `GET /api/status` - Current state
- `POST /api/power` - Toggle on/off
- `POST /api/brightness` - Set brightness (0-255)
- `POST /api/mode` - Set mode ("ambilight" or "solid")
- `POST /api/solid-color` - Set solid color RGB

## CLI Options

```bash
ambilight-rust --help              # Show help
ambilight-rust --list-ports        # List serial ports
ambilight-rust --port /dev/...     # Force specific port
ambilight-rust --config other.toml # Use different config file
```

## Understanding the Logs

The controller logs stats every 10 seconds:

```
Controller stats fps=19.3 send_rate=16.7 send_pct=87% slow_frames=0.0% ...
```

| Metric | Meaning | Healthy Value |
|--------|---------|---------------|
| `fps` | Frames captured per second | ~20 (video), 2-10 (static screen) |
| `send_rate` | Frames sent to LEDs per second | Similar to fps |
| `send_pct` | % of frames sent (vs skipped) | 80-100% (video), 20-50% (static) |
| `slow_frames` | % with slow processing | 0% |
| `error_rate` | Errors per second | 0.00 |
| `serial_status` | ESP8266 connection | connected |

**Note:** Low `fps` and `send_pct` on static screens is **normal**. ScreenCaptureKit saves energy by not delivering frames when nothing changes on screen. The LEDs will keep their last color.

## Troubleshooting

**Screen Recording Permission:**
System Settings -> Privacy & Security -> Screen Recording -> Enable for Terminal

**ESP8266 not found:**
```bash
ambilight-rust --list-ports
```

**Serial port busy:**
Stop the LaunchAgent first: `./scripts/stop.sh`

## License

MIT
