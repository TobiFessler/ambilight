#!/bin/bash
set -e

# Ambilight-Rust Release Builder
# Creates a distributable tarball with binary, config, and install scripts

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Get script directory and project root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
WEB_DIR="$(cd "$PROJECT_ROOT/../web" && pwd)"

# Detect architecture
ARCH=$(uname -m)
if [ "$ARCH" = "arm64" ]; then
    ARCH_NAME="arm64"
elif [ "$ARCH" = "x86_64" ]; then
    ARCH_NAME="x64"
else
    ARCH_NAME="$ARCH"
fi

# Get version from Cargo.toml
VERSION=$(grep '^version' "$PROJECT_ROOT/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')

# Release name
RELEASE_NAME="ambilight-v${VERSION}-macos-${ARCH_NAME}"
RELEASE_DIR="$PROJECT_ROOT/release/$RELEASE_NAME"
TARBALL="$PROJECT_ROOT/release/${RELEASE_NAME}.tar.gz"

echo "Building Ambilight-Rust Release"
echo "  Version:      $VERSION"
echo "  Architecture: $ARCH_NAME"
echo "  Output:       $TARBALL"
echo ""

# Step 1: Build web frontend
echo "Step 1/4: Building web frontend..."
if [ -d "$WEB_DIR" ] && [ -f "$WEB_DIR/package.json" ]; then
    cd "$WEB_DIR"

    if ! command -v npm &> /dev/null; then
        echo -e "${RED}Error: npm not found. Install Node.js first.${NC}"
        exit 1
    fi

    # Install dependencies if needed
    if [ ! -d "node_modules" ]; then
        echo "  Installing npm dependencies..."
        npm install --silent
    fi

    echo "  Running npm build..."
    npm run build --silent

    if [ ! -d "$WEB_DIR/dist" ]; then
        echo -e "${RED}Error: Frontend build failed (dist/ not found)${NC}"
        exit 1
    fi
    echo -e "  ${GREEN}Frontend built${NC}"
else
    echo -e "${YELLOW}Warning: web/ directory not found, skipping frontend build${NC}"
fi

# Step 2: Build Rust binary
echo "Step 2/4: Building Rust binary..."
cd "$PROJECT_ROOT"
cargo build --release --quiet
echo -e "  ${GREEN}Binary built${NC}"

# Step 3: Create release directory
echo "Step 3/4: Assembling release package..."
rm -rf "$RELEASE_DIR"
mkdir -p "$RELEASE_DIR"

# Copy files
cp "$PROJECT_ROOT/target/release/ambilight-rust" "$RELEASE_DIR/"
cp "$PROJECT_ROOT/config.toml" "$RELEASE_DIR/"
cp "$PROJECT_ROOT/distribution/plist.template" "$RELEASE_DIR/"
cp "$PROJECT_ROOT/distribution/install.sh" "$RELEASE_DIR/"
cp "$PROJECT_ROOT/distribution/uninstall.sh" "$RELEASE_DIR/"

# Copy README if exists
if [ -f "$PROJECT_ROOT/README.md" ]; then
    cp "$PROJECT_ROOT/README.md" "$RELEASE_DIR/"
elif [ -f "$PROJECT_ROOT/../README.md" ]; then
    cp "$PROJECT_ROOT/../README.md" "$RELEASE_DIR/"
fi

echo -e "  ${GREEN}Package assembled${NC}"

# Step 4: Create tarball
echo "Step 4/4: Creating tarball..."
cd "$PROJECT_ROOT/release"
tar czf "${RELEASE_NAME}.tar.gz" "$RELEASE_NAME"
rm -rf "$RELEASE_DIR"

# Show result
SIZE=$(du -h "$TARBALL" | cut -f1)
echo ""
echo -e "${GREEN}Release created successfully!${NC}"
echo ""
echo "  File: $TARBALL"
echo "  Size: $SIZE"
echo ""
echo "Contents:"
tar tzf "$TARBALL" | sed 's/^/  /'
echo ""
echo "To test locally:"
echo "  tar xzf $TARBALL"
echo "  cd $RELEASE_NAME"
echo "  ./install.sh"
