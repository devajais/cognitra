.PHONY: build test clean install help

# Default target
help:
	@echo "LLM Gateway WASM - Available commands:"
	@echo "  make install    - Install Rust, wasm-pack, and dependencies"
	@echo "  make build      - Build the WASM module"
	@echo "  make test       - Run Node.js tests"
	@echo "  make clean      - Clean build artifacts"
	@echo "  make all        - Install, build, and test"

# Install dependencies
install:
	@echo "🔧 Installing dependencies..."
	@if ! command -v rustc &> /dev/null; then \
		echo "Installing Rust..."; \
		curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y; \
		source $$HOME/.cargo/env; \
	fi
	@source $$HOME/.cargo/env && rustup target add wasm32-unknown-unknown
	@if ! command -v wasm-pack &> /dev/null; then \
		echo "Installing wasm-pack..."; \
		source $$HOME/.cargo/env && cargo install wasm-pack; \
	fi
	@cd nodejs-test && npm install
	@echo "✅ Dependencies installed"

# Build WASM module
build:
	@echo "🦀 Building WASM module..."
	@source $$HOME/.cargo/env && wasm-pack build --target web --out-dir pkg
	@echo "✅ WASM module built successfully"

# Run tests
test: build
	@echo "🧪 Running tests..."
	@cd nodejs-test && npm test
	@echo "✅ Tests completed"

# Clean build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	@rm -rf pkg/
	@rm -rf target/
	@rm -rf nodejs-test/node_modules/
	@echo "✅ Clean completed"

# Build and test everything
all: install build test
	@echo "🎉 All tasks completed successfully!"
