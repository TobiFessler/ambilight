#!/bin/bash
set -e

# Ambilight-Rust Developer Install Script
# Builds the binary (if needed) and installs using distribution/install.sh

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo "Ambilight-Rust Developer Installation"
echo ""

# Get script directory and project root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# Paths
BINARY_SRC="$PROJECT_ROOT/target/release/ambilight-rust"
DISTRIBUTION_DIR="$PROJECT_ROOT/distribution"

# Check if binary exists, build if not
if [ ! -f "$BINARY_SRC" ]; then
    echo "Release binary not found, building..."
    cd "$PROJECT_ROOT"
    cargo build --release
fi

# Create temporary directory with flat structure for installation
TEMP_DIR=$(mktemp -d)
trap "rm -rf $TEMP_DIR" EXIT

echo "Preparing installation files..."
cp "$BINARY_SRC" "$TEMP_DIR/ambilight-rust"
cp "$PROJECT_ROOT/config.toml" "$TEMP_DIR/config.toml"
cp "$DISTRIBUTION_DIR/plist.template" "$TEMP_DIR/plist.template"
cp "$DISTRIBUTION_DIR/install.sh" "$TEMP_DIR/install.sh"
cp "$DISTRIBUTION_DIR/uninstall.sh" "$TEMP_DIR/uninstall.sh"

# Run the distribution installer
echo ""
cd "$TEMP_DIR"
./install.sh
