#!/bin/bash
set -e

# Ambilight-Rust Installer
# Installs the binary, config, and LaunchAgent for automatic startup

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo "Installing Ambilight-Rust..."
echo ""

# Get script directory (where the release files are)
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Paths
BINARY_SRC="$SCRIPT_DIR/ambilight-rust"
BINARY_DEST="/usr/local/bin/ambilight-rust"
CONFIG_DIR="$HOME/.config/ambilight"
CONFIG_PATH="$CONFIG_DIR/config.toml"
LOG_DIR="$HOME/Library/Logs"
PLIST_TEMPLATE="$SCRIPT_DIR/plist.template"
PLIST_DEST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"

# Check if binary exists
if [ ! -f "$BINARY_SRC" ]; then
    echo -e "${RED}Error: Binary not found at $BINARY_SRC${NC}"
    exit 1
fi

# Check if plist template exists
if [ ! -f "$PLIST_TEMPLATE" ]; then
    echo -e "${RED}Error: plist.template not found at $PLIST_TEMPLATE${NC}"
    exit 1
fi

# Stop existing service if running
if launchctl list 2>/dev/null | grep -q "com.ambilight.rust"; then
    echo "Stopping existing service..."
    launchctl unload "$PLIST_DEST" 2>/dev/null || true
fi

# Install binary
echo "Installing binary to $BINARY_DEST (requires sudo)..."
sudo mkdir -p "$(dirname "$BINARY_DEST")"
sudo cp "$BINARY_SRC" "$BINARY_DEST"
sudo chmod +x "$BINARY_DEST"

# Create config directory and copy config (only if not exists)
mkdir -p "$CONFIG_DIR"
if [ ! -f "$CONFIG_PATH" ]; then
    if [ -f "$SCRIPT_DIR/config.toml" ]; then
        echo "Installing default config to $CONFIG_PATH..."
        cp "$SCRIPT_DIR/config.toml" "$CONFIG_PATH"
    else
        echo -e "${YELLOW}Warning: No config.toml found, you'll need to create one${NC}"
    fi
else
    echo "Config already exists at $CONFIG_PATH (keeping existing)"
fi

# Create log directory
mkdir -p "$LOG_DIR"

# Generate plist from template
echo "Installing LaunchAgent..."
mkdir -p "$(dirname "$PLIST_DEST")"
sed -e "s|{{BINARY_PATH}}|$BINARY_DEST|g" \
    -e "s|{{CONFIG_PATH}}|$CONFIG_PATH|g" \
    -e "s|{{LOG_DIR}}|$LOG_DIR|g" \
    "$PLIST_TEMPLATE" > "$PLIST_DEST"

# Load LaunchAgent
echo "Starting service..."
launchctl load "$PLIST_DEST"

# Wait and check status
sleep 2
if launchctl list 2>/dev/null | grep -q "com.ambilight.rust"; then
    echo ""
    echo -e "${GREEN}Installation successful!${NC}"
    echo ""
    echo "Service Info:"
    echo "  Binary:  $BINARY_DEST"
    echo "  Config:  $CONFIG_PATH"
    echo "  Web UI:  http://127.0.0.1:7865"
    echo "  Logs:    $LOG_DIR/ambilight-rust.log"
    echo ""
    echo "Commands:"
    echo "  View logs:    tail -f $LOG_DIR/ambilight-rust.log"
    echo "  Stop:         launchctl unload $PLIST_DEST"
    echo "  Start:        launchctl load $PLIST_DEST"
    echo "  Uninstall:    ./uninstall.sh"
    echo ""
    echo "Opening Web UI in Safari..."
    echo "(Tip: Add to Dock via File > Add to Dock)"
    open -a Safari "http://127.0.0.1:7865"
else
    echo -e "${RED}Failed to start service${NC}"
    echo "Check logs at: $LOG_DIR/ambilight-rust.error.log"
    exit 1
fi
