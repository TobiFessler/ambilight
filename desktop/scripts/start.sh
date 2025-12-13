#!/bin/bash
set -e

echo "▶️  Starting Ambilight-Rust service..."

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Paths
PLIST_DEST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"
LOG_DIR="$HOME/Library/Logs"

# Check if plist exists
if [ ! -f "$PLIST_DEST" ]; then
    echo -e "${RED}❌ Service not installed. Run ./scripts/install.sh first${NC}"
    exit 1
fi

# Check if service is already running
if launchctl list | grep -q "com.ambilight.rust"; then
    echo -e "${YELLOW}⚠️  Service is already running${NC}"
    echo "Use ./scripts/restart.sh to restart"
    exit 0
fi

# Start the service
launchctl load "$PLIST_DEST"

# Wait a moment and check status
sleep 2

if launchctl list | grep -q "com.ambilight.rust"; then
    echo -e "${GREEN}✅ Service started successfully!${NC}"
    echo ""
    echo "📊 Useful Commands:"
    echo "   • View logs:   tail -f $LOG_DIR/ambilight-rust.log"
    echo "   • View errors: tail -f $LOG_DIR/ambilight-rust.error.log"
    echo "   • Status:      launchctl list | grep ambilight"
else
    echo -e "${RED}❌ Failed to start service${NC}"
    echo "Check logs at: $LOG_DIR/ambilight-rust.error.log"
    exit 1
fi
