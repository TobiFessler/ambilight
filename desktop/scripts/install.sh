#!/bin/bash
set -e

echo "🚀 Installing Ambilight-Rust as LaunchAgent..."
echo ""
echo "Note: This script will ask for your password to copy the binary to /usr/local/bin/"
echo ""

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Get script directory and project root
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_ROOT="$( cd "$SCRIPT_DIR/.." && pwd )"

# Paths
BINARY_SRC="$PROJECT_ROOT/target/release/ambilight-rust"
BINARY_DEST="/usr/local/bin/ambilight-rust"
PLIST_SRC="$PROJECT_ROOT/com.ambilight.rust.plist"
PLIST_DEST="$HOME/Library/LaunchAgents/com.ambilight.rust.plist"
LOG_DIR="$HOME/Library/Logs"

# Check if binary exists
if [ ! -f "$BINARY_SRC" ]; then
    echo -e "${RED}❌ Binary not found at $BINARY_SRC${NC}"
    echo "Please build the project first with: cargo build --release"
    exit 1
fi

# Build web frontend if package.json exists (in sibling directory)
WEB_DIR="$PROJECT_ROOT/../web"
if [ -f "$WEB_DIR/package.json" ]; then
    echo "🌐 Building web frontend..."

    # Check if npm is available
    if ! command -v npm &> /dev/null; then
        echo -e "${YELLOW}⚠️  npm not found, skipping frontend build${NC}"
        echo "   Install Node.js to enable web frontend"
    else
        cd "$WEB_DIR"

        # Install dependencies if node_modules doesn't exist
        if [ ! -d "node_modules" ]; then
            echo "   📦 Installing npm dependencies..."
            npm install --silent
        fi

        # Build frontend
        echo "   🔨 Running npm build..."
        npm run build --silent

        if [ -d "$WEB_DIR/dist" ]; then
            echo -e "   ${GREEN}✅ Frontend built successfully${NC}"
        else
            echo -e "${YELLOW}⚠️  Frontend build may have failed (dist/ not found)${NC}"
        fi

        cd "$PROJECT_ROOT"
    fi
fi

# Check if plist exists
if [ ! -f "$PLIST_SRC" ]; then
    echo -e "${RED}❌ Plist file not found at $PLIST_SRC${NC}"
    exit 1
fi

# Create LaunchAgents directory if it doesn't exist
mkdir -p "$HOME/Library/LaunchAgents"

# Create logs directory if it doesn't exist
mkdir -p "$LOG_DIR"

# Stop existing service if running
if launchctl list | grep -q "com.ambilight.rust"; then
    echo "⏸️  Stopping existing service..."
    launchctl unload "$PLIST_DEST" 2>/dev/null || true
fi

# Copy binary to /usr/local/bin
echo "📦 Installing binary to $BINARY_DEST..."
sudo cp "$BINARY_SRC" "$BINARY_DEST"
sudo chmod +x "$BINARY_DEST"

# Copy plist file
echo "📝 Installing LaunchAgent plist..."
cp "$PLIST_SRC" "$PLIST_DEST"

# Load the LaunchAgent
echo "▶️  Loading LaunchAgent..."
launchctl load "$PLIST_DEST"

# Wait a moment and check status
sleep 2

if launchctl list | grep -q "com.ambilight.rust"; then
    echo -e "${GREEN}✅ Ambilight-Rust installed and started successfully!${NC}"
    echo ""
    echo "📊 Service Info:"
    echo "   • Status: Running"
    echo "   • Binary: $BINARY_DEST"
    echo "   • Config: $PROJECT_ROOT/config.toml"
    echo "   • Web UI: http://127.0.0.1:7865"
    echo "   • Logs: $LOG_DIR/ambilight-rust.log"
    echo "   • Errors: $LOG_DIR/ambilight-rust.error.log"
    echo ""
    echo "🛠️  Useful Commands:"
    echo "   • View logs:   tail -f $LOG_DIR/ambilight-rust.log"
    echo "   • View errors: tail -f $LOG_DIR/ambilight-rust.error.log"
    echo "   • Stop:        launchctl unload $PLIST_DEST"
    echo "   • Start:       launchctl load $PLIST_DEST"
    echo "   • Restart:     launchctl unload $PLIST_DEST && launchctl load $PLIST_DEST"
    echo "   • Status:      launchctl list | grep ambilight"
else
    echo -e "${RED}❌ Failed to start service${NC}"
    echo "Check logs at: $LOG_DIR/ambilight-rust.error.log"
    exit 1
fi
