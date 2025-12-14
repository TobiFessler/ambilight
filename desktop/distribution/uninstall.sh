#!/bin/bash
set -e

# Ambilight-Rust Uninstaller
# Removes binary and LaunchAgent, keeps config

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo "Uninstalling Ambilight-Rust..."
echo ""

PLIST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"
BINARY="/usr/local/bin/ambilight-rust"
CONFIG_DIR="$HOME/.config/ambilight"

# Stop service if running
if launchctl list 2>/dev/null | grep -q "com.ambilight.rust"; then
    echo "Stopping service..."
    launchctl unload "$PLIST" 2>/dev/null || true
fi

# Remove plist
if [ -f "$PLIST" ]; then
    echo "Removing LaunchAgent..."
    rm -f "$PLIST"
fi

# Remove binary
if [ -f "$BINARY" ]; then
    echo "Removing binary (requires sudo)..."
    sudo rm -f "$BINARY"
fi

echo ""
echo -e "${GREEN}Uninstallation complete!${NC}"
echo ""

if [ -d "$CONFIG_DIR" ]; then
    echo -e "${YELLOW}Note: Config directory preserved at $CONFIG_DIR${NC}"
    echo "      Delete manually if no longer needed: rm -rf $CONFIG_DIR"
fi
