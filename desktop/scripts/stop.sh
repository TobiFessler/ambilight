#!/bin/bash
set -e

echo "⏸️  Stopping Ambilight-Rust service..."

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Paths
PLIST_DEST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"

# Check if service is running
if launchctl list | grep -q "com.ambilight.rust"; then
    launchctl unload "$PLIST_DEST"
    echo -e "${GREEN}✅ Service stopped successfully${NC}"
else
    echo -e "${YELLOW}⚠️  Service is not running${NC}"
fi
