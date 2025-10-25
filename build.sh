#!/bin/bash

# WebAssembly Tetris Build Script
# This script builds the Rust project and generates WASM bindings

set -e

echo "🎮 Building WebAssembly Tetris..."

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "❌ wasm-pack not found. Installing..."
    cargo install wasm-pack
fi

# Build the project
echo "📦 Building WASM module..."
wasm-pack build --target web --out-dir pkg --release

echo "✅ Build complete!"
echo ""
echo "To run the game:"
echo "1. Start a local server: python3 -m http.server 8080"
echo "2. Open http://localhost:8080 in Chrome"
echo ""
