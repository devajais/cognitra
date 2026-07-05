# 🦀 LLM Gateway WASM - Universal LLM Access

## 🚨 IMPORTANT: READ THIS FIRST! 🚨

This is a **PRODUCTION-READY** Rust WebAssembly LLM gateway that provides **UNIVERSAL ACCESS** to multiple LLM providers. Deploy once, use everywhere!

### ⚡ WHAT THIS DOES
- **ONE MODULE** → **THREE LLM PROVIDERS** (Azure OpenAI, Google Gemini, Perplexity)
- **UNIVERSAL DEPLOYMENT** → Works in Node.js, browsers, edge computing, React apps
- **HIGH PERFORMANCE** → Rust-compiled WebAssembly (~144KB optimized binary)
- **SECURE** → Environment variable API key management

### 🎯 QUICK STATUS CHECK
- ✅ Azure OpenAI: **WORKING** (GPT-4o via `Jinvaani-gpt-4o` deployment)
- ✅ Google Gemini: **WORKING** (`gemini-2.0-flash-exp`)
- ✅ Perplexity: **WORKING** (`sonar` model)

> **📁 For testing**: See `../nodejs-test/` | **📱 For React app**: See `../react-llm-tester/`

## Features

- **Multi-Provider Support**: Azure OpenAI, Google Gemini, and Perplexity
- **WebAssembly**: High performance, secure, and portable
- **Universal Deployment**: Works in Node.js, browsers, and edge environments
- **Type Safety**: Built with Rust for memory safety and performance
- **Easy Integration**: Simple JavaScript wrapper with fluent API
- **Environment Variables**: Secure API key management

## Supported Providers

### Azure OpenAI
- Models: `gpt-4`, `gpt-4-turbo`, `gpt-35-turbo`
- Requires: API key and endpoint URL

### Google Gemini
- Models: `gemini-1.5-pro`, `gemini-1.5-flash`, `gemini-pro`
- Requires: API key

### Perplexity
- Models: `llama-3.1-sonar-small-128k-online`, `llama-3.1-sonar-large-128k-online`, `llama-3.1-sonar-huge-128k-online`
- Requires: API key

## 🚀 STEP-BY-STEP SETUP (FOLLOW EXACTLY!)

### 🔥 STEP 1: INSTALL DEPENDENCIES (ONE-TIME SETUP)

```bash
# ⚠️ REQUIRED: Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# ⚠️ REQUIRED: Add WebAssembly target
rustup target add wasm32-unknown-unknown

# ⚠️ REQUIRED: Install wasm-pack
cargo install wasm-pack
```

### 🔥 STEP 2: BUILD THE WASM MODULE

```bash
# 📍 YOU ARE HERE: /cognitra/llm-gateway-wasm/
./build.sh

# ✅ SUCCESS: You should see "Done in X.XXs" message
# ✅ GENERATED: pkg/ directory with WASM files
```

### 🔥 STEP 3: VERIFY BUILD OUTPUT

After building, check `pkg/` directory contains:
```
pkg/
├── llm_gateway_wasm_bg.wasm     # ← The compiled WASM binary
├── llm_gateway_wasm.js          # ← JavaScript bindings  
└── llm_gateway_wrapper.js       # ← High-level wrapper (USE THIS!)
```

### 🔥 STEP 4: TEST THE MODULE

```bash
# 📍 NAVIGATE: Go to test directory
cd ../nodejs-test

# ⚠️ REQUIRED: Copy environment template
cp .env.example .env

# ⚠️ REQUIRED: Edit .env with YOUR API keys
# (See CONFIGURATION section below)

# ⚠️ REQUIRED: Install dependencies
npm install

# 🧪 RUN TESTS
npm test        # Basic WASM loading test
npm run test:api # Full API test with real calls
```

## 🔧 CONFIGURATION (CRITICAL!)

### ⚠️ BEFORE TESTING: Set Your API Keys

Edit `../nodejs-test/.env`:

```bash
# Azure OpenAI (REQUIRED for Azure tests)
AZURE_OPENAI_API_KEY=your_azure_api_key_here
AZURE_OPENAI_ENDPOINT=https://your-resource.openai.azure.com
AZURE_OPENAI_API_VERSION=2024-12-01-preview
AZURE_OPENAI_DEPLOYMENT_NAME=your-deployment-name

# Google Gemini (REQUIRED for Gemini tests)
GEMINI_API_KEY=your_gemini_api_key_here

# Perplexity (REQUIRED for Perplexity tests)
PERPLEXITY_API_KEY=your_perplexity_api_key_here
```

## 🆘 WHEN THINGS CHANGE - REBUILD PROCESS

### 🔄 IF YOU MODIFY RUST CODE (`src/lib.rs`):

```bash
# 📍 YOU ARE HERE: /cognitra/llm-gateway-wasm/
./build.sh

# ✅ ALWAYS rebuild after Rust changes!
# ✅ New WASM binary will be generated in pkg/
```

### 🔄 IF YOU CHANGE API KEYS:

```bash
# 📍 YOU ARE HERE: /cognitra/nodejs-test/
# Just edit .env file - NO rebuild needed!
nano .env

# 🧪 Test immediately
npm run test:api
```

### 🔄 IF TESTS FAIL:

```bash
# 1. Check WASM build
cd ../llm-gateway-wasm && ./build.sh

# 2. Check API keys
cd ../nodejs-test && cat .env

# 3. Run debug
npm run test:basic  # Should always work
npm run test:api    # Requires valid API keys
```

## Usage

### Basic Usage with Direct WASM Bindings

```javascript
import { LLMGateway } from './pkg/llm_gateway_wasm.js';

// Create gateway instance
const gateway = new LLMGateway();

// Configure providers
gateway.set_azure_config(apiKey, endpoint);
gateway.set_gemini_api_key(apiKey);
gateway.set_perplexity_api_key(apiKey);

// Make a request
const request = {
    model: "gpt-4",
    messages: [
        { role: "user", content: "Hello, world!" }
    ],
    max_tokens: 100,
    temperature: 0.7
};

const response = await gateway.chat_completion('azure_openai', JSON.stringify(request));
const result = JSON.parse(response);
console.log(result.content);
```

### Using the JavaScript Wrapper (Recommended)

```javascript
import { createLLMGateway } from './pkg/llm_gateway_wrapper.js';

// Initialize gateway
const gateway = await createLLMGateway();

// Configure providers
gateway.setAzureConfig(apiKey, endpoint);
gateway.setGeminiApiKey(apiKey);
gateway.setPerplexityApiKey(apiKey);

// Use convenience methods
const messages = [
    { role: "user", content: "What is the capital of France?" }
];

// Azure OpenAI
const azureResponse = await gateway.azureOpenAI('gpt-4', messages, {
    maxTokens: 50,
    temperature: 0.7
});

// Gemini
const geminiResponse = await gateway.gemini('gemini-1.5-flash', messages);

// Perplexity
const perplexityResponse = await gateway.perplexity('llama-3.1-sonar-small-128k-online', messages);
```

## API Reference

### LLMGateway Class

#### Methods

- `set_azure_config(apiKey: string, endpoint: string)`: Configure Azure OpenAI
- `set_gemini_api_key(apiKey: string)`: Configure Google Gemini
- `set_perplexity_api_key(apiKey: string)`: Configure Perplexity
- `chat_completion(provider: string, requestJson: string)`: Make a chat completion request
- `get_supported_providers()`: Get list of supported providers and models

### LLMGatewayWrapper Class

#### Methods

- `initialize()`: Initialize the WASM module
- `setAzureConfig(apiKey, endpoint)`: Configure Azure OpenAI
- `setGeminiApiKey(apiKey)`: Configure Google Gemini
- `setPerplexityApiKey(apiKey)`: Configure Perplexity
- `chatCompletion(provider, request)`: Generic chat completion
- `azureOpenAI(model, messages, options)`: Azure OpenAI convenience method
- `gemini(model, messages, options)`: Gemini convenience method
- `perplexity(model, messages, options)`: Perplexity convenience method
- `getSupportedProviders()`: Get supported providers

### Request Format

```javascript
{
    model: string,           // Model name
    messages: [              // Conversation messages
        {
            role: string,    // "user", "assistant", or "system"
            content: string  // Message content
        }
    ],
    max_tokens?: number,     // Maximum tokens to generate (optional)
    temperature?: number,    // Temperature for randomness (optional)
    stream?: boolean         // Enable streaming (optional)
}
```

### Response Format

```javascript
{
    content: string,         // Generated response content
    model: string,           // Model used
    provider: string,        // Provider name
    usage?: {                // Token usage (if available)
        prompt_tokens: number,
        completion_tokens: number,
        total_tokens: number
    }
}
```

## Environment Variables

Create a `.env` file in your project:

```env
# Azure OpenAI Configuration
AZURE_OPENAI_API_KEY=your_azure_openai_api_key_here
AZURE_OPENAI_ENDPOINT=https://your-resource-name.openai.azure.com

# Google Gemini Configuration
GEMINI_API_KEY=your_gemini_api_key_here

# Perplexity Configuration
PERPLEXITY_API_KEY=your_perplexity_api_key_here
```

## Testing

Run the test suite:

```bash
cd nodejs-test

# Test all providers
npm test

# Test with wrapper
node test-wrapper.js

# Test specific providers
npm run test:azure
npm run test:gemini
npm run test:perplexity
```

## Deployment

### Node.js Applications

1. Copy the `pkg/` directory to your Node.js project
2. Import and use the gateway as shown in the usage examples
3. Set environment variables for API keys

### Browser Applications

1. Serve the `pkg/` directory as static files
2. Import the WASM module in your web application
3. Use the same API as Node.js (environment variables should be handled securely)

### Edge Computing (Cloudflare Workers, Vercel Edge, etc.)

1. Upload the WASM binary to your edge platform
2. Use the JavaScript wrapper for easy integration
3. Configure API keys through platform-specific environment variables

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
        └─ API Keys             │
                                └─ HTTP Requests
```

## Performance

- **Small Bundle Size**: Optimized WASM binary (~100KB)
- **Fast Execution**: Near-native performance with Rust
- **Memory Efficient**: Rust's memory management
- **Concurrent Requests**: Async/await support

## Security

- **Memory Safety**: Rust prevents buffer overflows and memory leaks
- **Sandboxed Execution**: WASM provides secure execution environment
- **API Key Management**: Environment variable based configuration
- **HTTPS Only**: All API requests use secure connections

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

MIT License - see LICENSE file for details
