# 🦀 Cognitra - Universal Rust WASM LLM Gateway

## 🚨 CRITICAL: READ THIS FIRST! 🚨

This is a **COMPLETE, PRODUCTION-READY** ecosystem for universal LLM access through WebAssembly. Deploy once, use everywhere!

### ⚡ WHAT THIS PROJECT DOES
- **🦀 RUST WASM CORE** → High-performance LLM gateway compiled to WebAssembly
- **🌐 UNIVERSAL DEPLOYMENT** → Works in Node.js, browsers, React apps, edge computing
- **🎯 THREE LLM PROVIDERS** → Azure OpenAI, Google Gemini, Perplexity (all working!)
- **🧪 COMPLETE TESTING SUITE** → Node.js tests with real API calls
- **📱 REACT FRONTEND** → Beautiful UI for testing and demonstration
- **📚 COMPREHENSIVE DOCS** → Step-by-step guides for everything

### 🎯 QUICK STATUS CHECK
- ✅ **Rust WASM Module**: PRODUCTION READY (~144KB optimized binary)
- ✅ **Azure OpenAI**: WORKING (GPT-4o via `Jinvaani-gpt-4o` deployment)
- ✅ **Google Gemini**: WORKING (`gemini-2.0-flash-exp`)
- ✅ **Perplexity**: WORKING (`sonar` model)
- ✅ **Node.js Tests**: ALL PASSING (real API calls verified)
- ✅ **React App**: READY (beautiful UI with real-time logging)

## Project Structure

```
cognitra/                              # 📁 MAIN PROJECT ROOT
├── 🦀 llm-gateway-wasm/              # 🔥 CORE: Rust WebAssembly LLM Gateway
│   ├── src/lib.rs                    # 📝 Main Rust code (multi-provider support)
│   ├── pkg/                          # 📦 Generated WASM files (after build)
│   │   ├── llm_gateway_wasm_bg.wasm  # 🎯 The actual WASM binary
│   │   ├── llm_gateway_wasm.js       # 🔗 JavaScript bindings
│   │   └── llm_gateway_wrapper.js    # 🎨 High-level wrapper (USE THIS!)
│   ├── build.sh                      # 🔨 Build script (./build.sh)
│   └── README.md                     # 📖 WASM-specific documentation
├── 🧪 nodejs-test/                   # 🔥 TESTING: Node.js test environment
│   ├── test-wrapper-nodejs.js        # 🎯 Main test (real API calls)
│   ├── test-simple.js               # 🧪 Basic WASM loading test
│   ├── debug-azure.js               # 🔍 Azure OpenAI debugging
│   ├── .env                         # 🔑 API keys (CONFIGURE THIS!)
│   ├── package.json                 # 📦 Node.js dependencies
│   └── README.md                    # 📖 Testing documentation
├── 📱 react-llm-tester/             # 🔥 FRONTEND: React testing application
│   ├── src/App.tsx                  # 🎨 Main React component
│   ├── src/App.css                  # 💄 Beautiful styling
│   ├── public/                      # 📁 Static files (WASM goes here)
│   ├── package.json                 # 📦 React dependencies
│   └── README.md                    # 📖 React app documentation
└── README.md                        # 📖 THIS FILE - Complete overview
```

## Components

### 🦀 LLM Gateway WASM
A high-performance Rust WebAssembly module providing unified access to multiple LLM providers:

- **Azure OpenAI** - GPT-4, GPT-4-turbo, GPT-3.5-turbo
- **Google Gemini** - Gemini-1.5-pro, Gemini-1.5-flash, Gemini-pro
- **Perplexity** - Llama-3.1-sonar models with online search

**Key Features:**
- Universal deployment (Node.js, browsers, edge computing)
- Memory-safe Rust implementation
- Optimized WASM binary (~144KB)
- Async HTTP requests with error handling
- Secure API key management

### 🧪 Node.js Test Suite
Comprehensive testing environment for the WASM module:

- Basic integration tests
- Direct WASM bindings examples
- High-level JavaScript wrapper demos
- Environment variable configuration
- Multiple test scenarios

## Quick Start

### 1. Build the WASM Module
```bash
cd llm-gateway-wasm
make install  # Install Rust, wasm-pack, dependencies
make build    # Build the WASM module
```

### 2. Set Up Testing Environment
```bash
cd ../nodejs-test
cp .env.example .env
# Edit .env with your API keys
npm install
```

### 3. Run Tests
```bash
# Basic integration test (recommended first)
npm test

# Test with JavaScript wrapper
node test-wrapper.js

# Test direct WASM bindings
node test.js
```

## Usage Examples

### JavaScript Wrapper (Recommended)
```javascript
import { createLLMGateway } from './llm-gateway-wasm/pkg/llm_gateway_wrapper.js';

// Initialize gateway
const gateway = await createLLMGateway();
gateway.setAzureConfig(apiKey, endpoint);
gateway.setGeminiApiKey(apiKey);
gateway.setPerplexityApiKey(apiKey);

// Use convenience methods
const messages = [{ role: "user", content: "Hello!" }];

const azureResponse = await gateway.azureOpenAI('gpt-4', messages);
const geminiResponse = await gateway.gemini('gemini-1.5-flash', messages);
const perplexityResponse = await gateway.perplexity('llama-3.1-sonar-small-128k-online', messages);
```

### Direct WASM Bindings
```javascript
import { readFileSync } from 'fs';
const wasmBytes = readFileSync('./llm-gateway-wasm/pkg/llm_gateway_wasm_bg.wasm');
const wasmModule = await import('./llm-gateway-wasm/pkg/llm_gateway_wasm.js');
await wasmModule.default(wasmBytes);

const gateway = new wasmModule.LLMGateway();
gateway.set_azure_config(apiKey, endpoint);

const request = {
    model: "gpt-4",
    messages: [{ role: "user", content: "Hello!" }],
    max_tokens: 100
};

const response = await gateway.chat_completion('azure_openai', JSON.stringify(request));
```

## Environment Configuration

Create a `.env` file in the `nodejs-test` directory:

```env
# Azure OpenAI
AZURE_OPENAI_API_KEY=your_api_key
AZURE_OPENAI_ENDPOINT=https://your-resource.openai.azure.com

# Google Gemini
GEMINI_API_KEY=your_api_key

# Perplexity
PERPLEXITY_API_KEY=your_api_key
```

## Deployment

### Node.js Applications
1. Copy the `llm-gateway-wasm/pkg/` directory to your project
2. Import and initialize the WASM module
3. Configure API keys via environment variables

### Web Browsers
1. Serve the `pkg/` directory as static files
2. Use the same JavaScript API
3. Handle API keys securely (avoid client-side exposure)

### Edge Computing
- **Cloudflare Workers**: Upload WASM binary, use JavaScript wrapper
- **Vercel Edge**: Deploy with platform-specific configuration
- **Other platforms**: Follow platform WASM deployment guidelines

## Development

### Building from Source
```bash
cd llm-gateway-wasm
make all  # Install, build, test everything
```

### Adding New Providers
1. Extend the Rust implementation in `src/lib.rs`
2. Add provider-specific request/response handling
3. Update the JavaScript wrapper
4. Add tests in `nodejs-test/`

### Testing
```bash
# Run all tests
cd nodejs-test
npm run test:all

# Individual provider tests
npm run test:azure
npm run test:gemini
npm run test:perplexity
```

## Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   JavaScript    │    │      Rust       │    │   LLM APIs      │
│   Application   │───▶│   WASM Module   │───▶│   Providers     │
└─────────────────┘    └─────────────────┘    └─────────────────┘
        │                       │                       │
        │                       │                       ├─ Azure OpenAI
        │                       │                       ├─ Google Gemini
        │                       │                       └─ Perplexity
        │                       │
        └─ Environment Variables │
                                └─ HTTP Requests (CORS-enabled)
```

## Performance & Security

**Performance:**
- Near-native speed with Rust/WASM
- Small bundle size (~144KB optimized)
- Efficient memory management
- Async request handling

**Security:**
- Memory-safe Rust implementation
- Sandboxed WASM execution
- Environment variable API key management
- HTTPS-only API communications

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make changes in the appropriate directory
4. Add tests for new functionality
5. Update documentation
6. Submit a pull request

## License

MIT License - see individual component directories for specific details.

---

For detailed usage instructions, see the README files in each component directory:
- [LLM Gateway WASM Documentation](./llm-gateway-wasm/README.md)
- [Node.js Testing Documentation](./nodejs-test/README.md)
