# Node.js Test Application for LLM Gateway WASM

This directory contains test applications and examples for using the LLM Gateway WASM module in Node.js environments.

## Prerequisites

1. **Build the WASM module first:**
   ```bash
   cd ../llm-gateway-wasm
   ./build.sh
   ```

2. **Install Node.js dependencies:**
   ```bash
   npm install
   ```

3. **Configure API keys:**
   ```bash
   cp .env.example .env
   # Edit .env with your actual API keys
   ```

## Environment Configuration

Edit the `.env` file with your API credentials:

```env
# Azure OpenAI Configuration
AZURE_OPENAI_API_KEY=your_azure_openai_api_key_here
AZURE_OPENAI_ENDPOINT=https://your-resource-name.openai.azure.com

# Google Gemini Configuration
GEMINI_API_KEY=your_gemini_api_key_here

# Perplexity Configuration
PERPLEXITY_API_KEY=your_perplexity_api_key_here
```

## Available Test Scripts

### 1. Basic WASM Integration Test
```bash
npm test
# or
node test-simple.js
```
Tests basic WASM loading and provider configuration without making API calls.

### 2. Direct WASM Bindings Test
```bash
node test.js
```
Tests the low-level WASM bindings directly (requires real API keys for actual calls).

### 3. JavaScript Wrapper Test
```bash
node test-wrapper.js
```
Tests the high-level JavaScript wrapper with convenience methods.

## Test Files Overview

### `test-simple.js`
- ✅ **Recommended for initial testing**
- Tests WASM module loading and initialization
- Validates provider configuration
- No actual API calls (works with test keys)
- Shows supported providers and models

### `test.js`
- Tests direct WASM bindings
- Makes actual API calls to LLM providers
- Requires valid API keys
- Shows raw request/response handling

### `test-wrapper.js`
- Tests the JavaScript wrapper layer
- Uses convenience methods for each provider
- Cleaner API for production use
- Requires valid API keys for actual calls

## Usage Examples

### Basic Integration
```javascript
import { readFileSync } from 'fs';
import { join } from 'path';

// Load WASM binary
const wasmPath = join(__dirname, '../llm-gateway-wasm/pkg/llm_gateway_wasm_bg.wasm');
const wasmBytes = readFileSync(wasmPath);

// Import and initialize
const wasmModule = await import('../llm-gateway-wasm/pkg/llm_gateway_wasm.js');
await wasmModule.default(wasmBytes);

// Create gateway
const gateway = new wasmModule.LLMGateway();
gateway.set_azure_config(apiKey, endpoint);
```

### Using the Wrapper (Recommended)
```javascript
import { createLLMGateway } from '../llm-gateway-wasm/pkg/llm_gateway_wrapper.js';

// Initialize
const gateway = await createLLMGateway();
gateway.setAzureConfig(apiKey, endpoint);

// Make requests
const response = await gateway.azureOpenAI('gpt-4', [
    { role: "user", content: "Hello!" }
], { maxTokens: 100 });
```

## Troubleshooting

### WASM Module Not Found
If you get "ENOENT" errors:
1. Ensure you've built the WASM module first: `cd ../llm-gateway-wasm && ./build.sh`
2. Check that `../llm-gateway-wasm/pkg/` directory exists

### API Key Errors
If you get authentication errors:
1. Verify your API keys in `.env` are correct
2. Check that your Azure endpoint URL is properly formatted
3. Ensure your API keys have the necessary permissions

### Import Errors
If you get module import errors:
1. Ensure you're using Node.js with ES modules support
2. Check that `package.json` has `"type": "module"`
3. Use the correct file paths relative to your location

## API Response Format

All providers return responses in this standardized format:

```javascript
{
    content: "Generated response text",
    model: "model-name-used",
    provider: "provider-name",
    usage: {
        prompt_tokens: 10,
        completion_tokens: 20,
        total_tokens: 30
    }
}
```

## Development

To add new test scenarios:

1. Create a new test file following the existing patterns
2. Import the WASM module using one of the established methods
3. Add your test to the `package.json` scripts section
4. Document your test in this README

## Production Integration

For production use:
1. Copy the built WASM files (`../llm-gateway-wasm/pkg/`) to your project
2. Use the JavaScript wrapper for the cleanest API
3. Implement proper error handling and retry logic
4. Secure your API keys using your platform's secret management
5. Consider implementing rate limiting and caching
