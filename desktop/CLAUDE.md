# CLAUDE.md

macOS Ambilight controller in Rust (requires macOS 12.3+). Captures screen edges via ScreenCaptureKit, sends RGB data to ESP8266 LED strips over serial.

## Commands

```bash
# Build & Run
cargo build --release                              # Release build
cargo run --release                                # Run release
RUST_LOG=info cargo run --release                  # Run with logging
RUST_LOG=debug cargo run                           # Debug build with verbose logs

# Testing & Quality
cargo test                                         # Run tests
cargo clippy -- -D warnings                        # Lint
cargo fmt                                          # Format

# Service Management (LaunchAgent)
./scripts/stop.sh                                  # Stop service
./scripts/start.sh                                 # Start service
./scripts/restart.sh                               # Restart service
launchctl list | grep ambilight                    # Check status
tail -f ~/Library/Logs/ambilight-rust.log          # Monitor logs

# Installation (for development)
./scripts/install.sh                               # Build + install as service

# Release
./scripts/release.sh                               # Create release tarball
```

**IMPORTANT**: Stop the LaunchAgent before manual testing! Otherwise serial port is busy.

## Project Structure

```
src/
├── main.rs                  # CLI, config loading, entry point
├── lib.rs                   # Public API exports
├── display_monitor.rs       # Auto-pause on display disconnect
│
├── api/                     # REST API for web dashboard
│   ├── mod.rs               # Server setup, routing
│   ├── handlers.rs          # Request handlers
│   └── models.rs            # Request/response types
│
├── capture/                 # Screen capture
│   ├── mod.rs               # ScreenCapture wrapper, edge extraction
│   ├── region.rs            # Region calculations for edge sampling
│   └── screencapturekit.rs  # ScreenCaptureKit FFI bindings
│
├── config/                  # Configuration loading
│   ├── mod.rs               # Config struct, load()
│   ├── api.rs               # ApiConfig
│   ├── capture.rs           # CaptureConfig
│   ├── controller.rs        # ControllerConfig
│   ├── serial.rs            # SerialConfig
│   └── validation.rs        # All validation logic
│
├── controller/              # Main control loop
│   ├── mod.rs               # Controller struct, run loop
│   ├── frame_handler.rs     # Send decision logic (testable)
│   ├── state.rs             # ControllerState, SerialState
│   └── stats.rs             # Statistics tracking
│
├── error/                   # Error types
│   ├── mod.rs               # Re-exports
│   ├── capture.rs           # CaptureError
│   ├── config.rs            # ConfigError
│   └── serial.rs            # SerialError
│
├── led/                     # LED domain module
│   ├── mod.rs               # Public API
│   ├── rgb.rs               # RGB color type
│   ├── strip.rs             # StripConfig, StartCorner, Direction
│   ├── edge_colors.rs       # EdgeColors type
│   ├── assembly.rs          # assemble_leds() traversal logic
│   ├── brightness.rs        # apply_brightness()
│   └── protocol.rs          # create_payload(), START_BYTE
│
├── serial/                  # Serial communication
│   ├── mod.rs               # SerialConnection
│   ├── discovery.rs         # Port discovery logic
│   └── chunked.rs           # Chunked write implementation
│
└── state/                   # Shared runtime state
    ├── mod.rs               # SharedState, new_shared_state()
    ├── control.rs           # ControlState struct
    └── mode.rs              # Mode enum (Ambilight, Solid)
```

## Architecture

```
Controller loop (fps_cap)
  -> capture_frame()     # ScreenCaptureKit
  -> extract edges       # top/right/bottom/left
  -> assemble_leds()     # reverse bottom & left, concatenate
  -> create_payload()    # START_BYTE (0xFF) + RGB bytes
  -> serial.send()       # chunked async write
```

**LED Strip Order**: bottom-reversed -> left-reversed -> top -> right (134 LEDs total: 48+19+48+19)

**Payload Format**: `[0xFF, R0, G0, B0, R1, G1, B1, ...]`

## Key Patterns

### Send Optimization
- Skip unchanged payloads (unless idle timeout exceeded)
- Zero-frame threshold: only send black after N consecutive blacks
- Idle timeout: resend after `max_idle_time_secs` to prevent LED fade

### Error Handling
- Transient errors (display sleep, serial timeout): retry with exponential backoff
- Fatal errors (no port, permission denied): propagate and exit
- Use `anyhow::Result` with `?` operator
- Domain-specific errors in `error/` module

### Async
- Tokio runtime with `#[tokio::main]`
- FPS capping via `tokio::time::interval`
- Non-blocking serial writes with timeout protection

## Controller Stats (Log Output)

The controller logs stats every 10 seconds:

```
Controller stats fps=19.3 send_rate=16.7 send_pct=87% slow_frames=0.0% ...
```

| Metric | Meaning | Good Value |
|--------|---------|------------|
| `fps` | Frames processed per second | ~20 (dynamic), 2-10 (static) |
| `send_rate` | Frames sent to LEDs per second | Similar to fps |
| `send_pct` | % of frames sent (vs skipped as unchanged) | 80-100% (dynamic), 20-50% (static) |
| `slow_frames` | % with slow processing (>55ms) | 0% |
| `error_rate` | Errors per second | 0.00 |
| `serial_status` | Connection to ESP8266 | connected |

**Note:** Low `fps` and `send_pct` on static screens is normal - ScreenCaptureKit saves energy by not delivering frames when nothing changes.

## Config (config.toml)

Key settings:
- `leds.*`: LED counts per edge
- `capture.scale_factor`: downscale ratio (10 = 100x fewer pixels)
- `controller.fps_cap`: target FPS (20-30 optimal)
- `controller.max_idle_time_secs`: must be < 5.0 (ESP8266 fade timeout)
- `serial.port_patterns`: auto-discovery patterns

## Style Guidelines

**IMPORTANT**: No emojis in log messages or code comments.

- Use `tracing` macros with structured fields
- Keep log messages concise: `tracing::info!(fps = %fps, "stats")`
- Prefer `Result<T>` over `Option<T>` for operations that can fail
- Use `thiserror` for custom error types
- Keep modules focused (single responsibility)

## macOS Permissions

Requires **Screen Recording** permission. If denied:
```
System Preferences -> Security & Privacy -> Privacy -> Screen Recording
```

## Hardware Protocol

- Baud: 115200
- Chunk size: max 512 bytes per write
- ESP8266 expects: `0xFF` start byte, then RGB triplets
- ESP8266 has 5s fade timeout if no data received

## ScreenCaptureKit FFI

The primary capture backend uses Objective-C ScreenCaptureKit (macOS 12.3+) via C FFI.

**Files**: `src/capture/objc/` (ObjC) <-> `src/capture/screencapturekit.rs` (Rust)

**Key constraints:**
- `pixel_data` in callbacks is only valid during the callback - copy immediately!
- Use `try_send()` in callbacks - never block the SCK thread
- Bounded channel (capacity=2) prevents memory leaks
- SCK sends 0 FPS on static content - handle with timeout

See [docs/SCREENCAPTUREKIT.md](docs/SCREENCAPTUREKIT.md) for full FFI documentation.

## Release Process

### Creating a Release

```bash
# 1. Build release tarball (builds frontend + binary)
./scripts/release.sh

# Output: release/ambilight-v0.1.0-macos-arm64.tar.gz
```

The script automatically:
- Builds the React frontend (`npm run build`)
- Builds the Rust binary (`cargo build --release`)
- Packages everything into a distributable tarball

### Publishing to GitHub

```bash
# 1. Update version in Cargo.toml
# 2. Commit changes
git add -A && git commit -m "Release v0.1.0"

# 3. Create and push tag
git tag v0.1.0
git push origin main --tags

# 4. Create GitHub release and upload tarball
gh release create v0.1.0 release/ambilight-v0.1.0-macos-arm64.tar.gz \
  --title "v0.1.0" \
  --notes "Initial release"
```

### Release Contents

```
ambilight-v0.1.0-macos-arm64/
├── ambilight-rust      # Binary (with embedded frontend)
├── config.toml         # Default configuration
├── install.sh          # User installer
├── uninstall.sh        # Uninstaller
└── plist.template      # LaunchAgent template
```

### Distribution Files

| File | Purpose |
|------|---------|
| `distribution/install.sh` | Release installer (copied to tarball) |
| `distribution/uninstall.sh` | Release uninstaller |
| `distribution/plist.template` | LaunchAgent template with placeholders |
| `scripts/install.sh` | Developer installer (builds + installs) |
| `scripts/release.sh` | Creates release tarball |
