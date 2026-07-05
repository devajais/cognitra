#!/bin/bash

# Build script for LLM Gateway WASM

set -e

echo "🦀 Building Rust WebAssembly LLM Gateway..."

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "❌ wasm-pack is not installed. Installing..."
    curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
fi

# Build the WebAssembly package
echo "📦 Building WASM package..."
wasm-pack build --target web --out-dir pkg

# Copy the wrapper file to the correct location
echo "📄 Setting up JavaScript wrapper..."
if [ ! -f "pkg/llm_gateway_wrapper.js" ]; then
    echo "⚠️  Wrapper file not found in pkg directory, copying from source..."
    cp pkg/llm_gateway_wrapper.js pkg/llm_gateway_wrapper.js 2>/dev/null || echo "Wrapper already in place"
fi

echo "✅ Build completed successfully!"
echo "📁 Generated files are in the 'pkg' directory"
echo "🚀 You can now use the WASM module in your JavaScript/Node.js applications"

# List generated files
echo ""
echo "Generated files:"
ls -la pkg/
