import express from 'express';
import cors from 'cors';
import path from 'path';
import fs from 'fs';
import { fileURLToPath } from 'url';
import dotenv from 'dotenv';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

dotenv.config();

const app = express();
const PORT = process.env.PORT || 3001;

// Middleware
app.use(cors());
app.use(express.json());

// Initialize WASM module
let gateway = null;
let LLMGateway = null;

async function initializeWASM() {
  try {
    console.log('🔄 Initializing WASM module...');
    
    // Load WASM module
    const wasmPath = path.join(__dirname, '../llm-gateway-wasm/pkg/llm_gateway_wasm_bg.wasm');
    const wasmBytes = fs.readFileSync(wasmPath);
    
    const wasmModule = await import('../llm-gateway-wasm/pkg/llm_gateway_wasm.js');
    await wasmModule.default(wasmBytes);
    
    LLMGateway = wasmModule.LLMGateway;
    gateway = new LLMGateway();
    
    // Configure providers with environment variables
    if (process.env.AZURE_OPENAI_API_KEY) {
      gateway.set_azure_openai_full_config(
        process.env.AZURE_OPENAI_API_KEY,
        process.env.AZURE_OPENAI_ENDPOINT,
        process.env.AZURE_OPENAI_DEPLOYMENT_NAME,
        process.env.AZURE_OPENAI_API_VERSION
      );
      console.log('✅ Azure OpenAI configured');
    }
    
    if (process.env.GEMINI_API_KEY) {
      gateway.set_gemini_config(process.env.GEMINI_API_KEY);
      console.log('✅ Gemini configured');
    }
    
    if (process.env.PERPLEXITY_API_KEY) {
      gateway.set_perplexity_config(process.env.PERPLEXITY_API_KEY);
      console.log('✅ Perplexity configured');
    }
    
    console.log('🎉 WASM module initialized successfully!');
    return true;
  } catch (error) {
    console.error('❌ Failed to initialize WASM:', error);
    return false;
  }
}

// API Routes
app.post('/api/llm/chat', async (req, res) => {
  try {
    const { provider, model, messages } = req.body;
    
    if (!provider || !model || !messages) {
      return res.status(400).json({ error: 'Missing required fields: provider, model, messages' });
    }

    console.log(`📤 ${provider} request:`, { model, messages });
    
    const startTime = Date.now();
    
    // Create request object
    const request = {
      model,
      messages,
      max_tokens: 150,
      temperature: 0.7,
      stream: false
    };

    let result;
    let curlCommand = '';
    
    // Generate curl command for logging
    switch (provider) {
      case 'azure_openai':
        curlCommand = `curl -X POST '${process.env.AZURE_OPENAI_ENDPOINT}/openai/deployments/Jinvaani-gpt-4o/chat/completions?api-version=2024-12-01-preview' \\
  -H 'Content-Type: application/json' \\
  -H 'api-key: [REDACTED]' \\
  -d '${JSON.stringify(request)}'`;
        break;
      case 'gemini':
        curlCommand = `curl -X POST 'https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent' \\
  -H 'Content-Type: application/json' \\
  -H 'x-goog-api-key: [REDACTED]' \\
  -d '{"contents":[{"parts":[{"text":"${messages[0].content}"}]}],"generationConfig":{"maxOutputTokens":150,"temperature":0.7}}'`;
        break;
      case 'perplexity':
        curlCommand = `curl -X POST 'https://api.perplexity.ai/chat/completions' \\
  -H 'Content-Type: application/json' \\
  -H 'Authorization: Bearer [REDACTED]' \\
  -d '${JSON.stringify(request)}'`;
        break;
    }
    
    console.log(`🔍 ${provider} curl command:`);
    console.log(curlCommand);
    
    // Route to appropriate provider
    switch (provider) {
      case 'azure_openai':
        result = await gateway.call_azure_openai(messages[0].content);
        break;
      case 'gemini':
        result = await gateway.call_gemini(messages[0].content);
        break;
      case 'perplexity':
        result = await gateway.call_perplexity(messages[0].content);
        break;
      default:
        return res.status(400).json({ error: `Unsupported provider: ${provider}` });
    }

    const duration = Date.now() - startTime;
    
    // Parse the result
    const response = JSON.parse(result);
    
    console.log(`📥 ${provider} response (${duration}ms):`, response.content.substring(0, 50) + '...');
    
    // Add duration and curl command to response
    response.duration = duration;
    response.curlCommand = curlCommand;
    response.actualProvider = provider;
    response.actualModel = model;
    
    res.json(response);
    
  } catch (error) {
    console.error('❌ API Error:', error);
    res.status(500).json({ 
      error: error.message || 'Internal server error',
      provider: req.body.provider,
      model: req.body.model
    });
  }
});

// Health check
app.get('/api/health', (req, res) => {
  res.json({ 
    status: 'ok', 
    wasm_initialized: !!gateway,
    timestamp: new Date().toISOString()
  });
});

// Get available providers
app.get('/api/providers', (req, res) => {
  res.json({
    azure_openai: {
      name: 'Azure OpenAI',
      models: ['gpt-4o', 'gpt-4', 'gpt-35-turbo'],
      configured: !!process.env.AZURE_OPENAI_API_KEY
    },
    gemini: {
      name: 'Google Gemini',
      models: ['gemini-2.5-flash', 'gemini-2.5-flash-lite'],
      configured: !!process.env.GEMINI_API_KEY
    },
    perplexity: {
      name: 'Perplexity',
      models: ['llama-3.1-sonar-small-128k-online', 'llama-3.1-sonar-large-128k-online'],
      configured: !!process.env.PERPLEXITY_API_KEY
    }
  });
});

// Start server
async function startServer() {
  const wasmInitialized = await initializeWASM();
  
  if (!wasmInitialized) {
    console.log('⚠️  Server starting without WASM module (check build and environment)');
  }
  
  app.listen(PORT, () => {
    console.log(`🚀 LLM Gateway API Server running on http://localhost:${PORT}`);
    console.log(`📊 Health check: http://localhost:${PORT}/api/health`);
    console.log(`🎯 Providers: http://localhost:${PORT}/api/providers`);
    console.log(`💬 Chat endpoint: POST http://localhost:${PORT}/api/llm/chat`);
  });
}

startServer();
