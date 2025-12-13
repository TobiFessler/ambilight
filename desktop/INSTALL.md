# Installation Guide - Ambilight-Rust

## Automatic Background Start (LaunchAgent)

The application can be configured to start automatically at login and run in the background.

### Installation

1. **Build the project (Release Mode)**:
   ```bash
   cargo build --release
   ```

2. **Install the LaunchAgent**:
   ```bash
   ./scripts/install.sh
   ```

   The script will:
   - Copy the binary to `/usr/local/bin/ambilight-rust`
   - Install the LaunchAgent in `~/Library/LaunchAgents/`
   - Start the service automatically
   - Create log files in `~/Library/Logs/`

### Verification

After installation, the application should be running automatically:

```bash
# Check status
launchctl list | grep ambilight

# View logs
tail -f ~/Library/Logs/ambilight-rust.log
tail -f ~/Library/Logs/ambilight-rust.error.log
```

### Management

**Stop service**:
```bash
./scripts/stop.sh
```

**Start service**:
```bash
./scripts/start.sh
```

**Restart service**:
```bash
./scripts/restart.sh
```

**After config changes**:
```bash
./scripts/restart.sh
```

### Uninstallation

```bash
./scripts/uninstall.sh
```

This removes:
- The LaunchAgent
- The binary in `/usr/local/bin/`
- **Not** the log files (can be deleted manually)

### Troubleshooting

**Service not running**:
1. Check error logs: `cat ~/Library/Logs/ambilight-rust.error.log`
2. Verify Screen Recording permission is granted
3. Verify ESP8266 is connected

**Not running after restart**:
- LaunchAgent should start automatically
- If not: `launchctl load ~/Library/LaunchAgents/com.ambilight.rust.plist`

**Config changes not applied**:
- Restart service (see above)
- Working directory is defined in plist: `/Users/tobiasfessler/workspace/ambilight/desktop`

**View logs**:
```bash
# Live logs
tail -f ~/Library/Logs/ambilight-rust.log

# Errors only
tail -f ~/Library/Logs/ambilight-rust.error.log

# Last 100 lines
tail -n 100 ~/Library/Logs/ambilight-rust.log
```

### Manual Installation (Alternative)

If you prefer not to use the script:

1. Copy binary:
   ```bash
   sudo cp target/release/ambilight-rust /usr/local/bin/
   sudo chmod +x /usr/local/bin/ambilight-rust
   ```

2. Copy plist:
   ```bash
   cp com.ambilight.rust.plist ~/Library/LaunchAgents/
   ```

3. Load service:
   ```bash
   launchctl load ~/Library/LaunchAgents/com.ambilight.rust.plist
   ```

## Manual Execution (without LaunchAgent)

If you only want to run the application manually:

```bash
# Development
cargo run

# Release (optimized)
cargo run --release

# With custom log level
RUST_LOG=debug cargo run --release
```
