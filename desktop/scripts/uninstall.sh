#!/bin/bash
set -e

echo "🗑️  Uninstalling Ambilight-Rust LaunchAgent..."

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Paths
BINARY_DEST="/usr/local/bin/ambilight-rust"
PLIST_DEST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"

# Stop and unload service if running
if launchctl list | grep -q "com.ambilight.rust"; then
    echo "⏸️  Stopping service..."
    launchctl unload "$PLIST_DEST" 2>/dev/null || true
    sleep 1
fi

# Remove plist file
if [ -f "$PLIST_DEST" ]; then
    echo "📝 Removing LaunchAgent plist..."
    rm "$PLIST_DEST"
fi

# Remove binary
if [ -f "$BINARY_DEST" ]; then
    echo "📦 Removing binary..."
    sudo rm "$BINARY_DEST"
fi

echo -e "${GREEN}✅ Ambilight-Rust uninstalled successfully!${NC}"
echo ""
echo "Note: Log files in ~/Library/Logs/ were kept."
echo "You can manually delete them if needed:"
echo "  rm ~/Library/Logs/ambilight-rust.log"
echo "  rm ~/Library/Logs/ambilight-rust.error.log"
