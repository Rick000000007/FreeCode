#!/usr/bin/env bash
set -euo pipefail

echo "FreeCode Build Script"
echo "===================="

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Parse arguments
RELEASE=false
TARGET=""
FEATURES=""

while [[ $# -gt 0 ]]; do
    case $1 in
        --release)
            RELEASE=true
            shift
            ;;
        --target)
            TARGET="$2"
            shift 2
            ;;
        --features)
            FEATURES="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --release        Build in release mode"
            echo "  --target TARGET  Build for specific target"
            echo "  --features LIST  Enable specific features"
            echo "  --help           Show this help message"
            exit 0
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            exit 1
            ;;
    esac
done

# Build flags
BUILD_FLAGS=""

if [ "$RELEASE" = true ]; then
    BUILD_FLAGS="$BUILD_FLAGS --release"
    echo -e "${GREEN}Building in release mode${NC}"
else
    echo -e "${YELLOW}Building in debug mode${NC}"
fi

if [ -n "$TARGET" ]; then
    BUILD_FLAGS="$BUILD_FLAGS --target $TARGET"
    echo "Target: $TARGET"
fi

if [ -n "$FEATURES" ]; then
    BUILD_FLAGS="$BUILD_FLAGS --features $FEATURES"
    echo "Features: $FEATURES"
fi

# Build
echo ""
echo "Building FreeCode..."
cargo build $BUILD_FLAGS --bin freecode

if [ "$RELEASE" = true ]; then
    echo ""
    echo -e "${GREEN}Build complete!${NC}"
    echo "Binary: target/release/freecode"
else
    echo ""
    echo -e "${GREEN}Build complete!${NC}"
    echo "Binary: target/debug/freecode"
fi

# Run tests if in debug mode
if [ "$RELEASE" = false ]; then
    echo ""
    echo "Running tests..."
    cargo test --workspace
fi

echo ""
echo "Done!"
