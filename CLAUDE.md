# CLAUDE.md

DIY Ambilight for macOS. Captures screen edge colors via ScreenCaptureKit and displays them on APA102 LED strips controlled by ESP8266.

## Project Structure

```
ambilight/
├── desktop/     # macOS capture app (Rust) - see desktop/CLAUDE.md
├── firmware/    # ESP8266 LED controller (PlatformIO) - see firmware/CLAUDE.md
└── web/         # Control dashboard (React) - see web/CLAUDE.md
```

## Quick Commands

```bash
# Desktop (Rust)
cd desktop && cargo build --release
cd desktop && RUST_LOG=info cargo run --release

# Firmware (PlatformIO)
cd firmware && pio run -t upload

# Web (React)
cd web && npm install && npm run dev
```

## Architecture

```
┌─────────────┐    Serial     ┌─────────────┐    SPI      ┌─────────────┐
│   Desktop   │──────────────▶│   ESP8266   │────────────▶│   APA102    │
│   (Rust)    │   115200 baud │  (Firmware) │             │    LEDs     │
└─────────────┘               └─────────────┘             └─────────────┘
       │
       │ REST API :7865
       ▼
┌─────────────┐
│     Web     │
│  Dashboard  │
└─────────────┘
```

## Serial Protocol

- Start byte: 0xFF
- Payload: [R0, G0, B0, R1, G1, B1, ..., Rn, Gn, Bn]
- LED order: bottom (reversed) → left (reversed) → top → right
- Baud: 115200

## Development

Each subfolder has its own CLAUDE.md with component-specific instructions.
Open each subfolder in its respective IDE:
- RustRover → desktop/
- CLion + PlatformIO → firmware/
- WebStorm → web/

## Style Guidelines

- No emojis in code, logs, or comments
- Keep commits focused and atomic
