import { readFileSync } from 'fs';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';
import dotenv from 'dotenv';

// Load environment variables
dotenv.config();

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

async function testLLMGateway() {
    console.log('🚀 Starting LLM Gateway WASM Test (Node.js specific)...\n');

    try {
        // Load WASM binary directly
        const wasmPath = join(__dirname, '../llm-gateway-wasm/pkg/llm_gateway_wasm_bg.wasm');
        const wasmBytes = readFileSync(wasmPath);
        
        // Import the JS bindings
        const wasmModule = await import('../llm-gateway-wasm/pkg/llm_gateway_wasm.js');
        
        // Initialize with the WASM bytes
        await wasmModule.default(wasmBytes);
        
        // Create gateway instance
        const gateway = new wasmModule.LLMGateway();
        console.log('✅ LLM Gateway instance created successfully');

        // Configure providers (using test keys)
        if (process.env.AZURE_OPENAI_API_KEY && process.env.AZURE_OPENAI_ENDPOINT) {
            gateway.set_azure_config(process.env.AZURE_OPENAI_API_KEY, process.env.AZURE_OPENAI_ENDPOINT);
            console.log('✅ Azure OpenAI configured');
        }

        if (process.env.GEMINI_API_KEY) {
            gateway.set_gemini_api_key(process.env.GEMINI_API_KEY);
            console.log('✅ Gemini configured');
        }

        if (process.env.PERPLEXITY_API_KEY) {
            gateway.set_perplexity_api_key(process.env.PERPLEXITY_API_KEY);
            console.log('✅ Perplexity configured');
        }

        // Get supported providers
        const providers = JSON.parse(gateway.get_supported_providers());
        console.log('\n📋 Supported Providers:');
        providers.providers.forEach(provider => {
            console.log(`  - ${provider.display_name} (${provider.name})`);
            console.log(`    Models: ${provider.models.join(', ')}`);
        });

        console.log('\n✅ WASM module loaded and initialized successfully!');
        console.log('🎉 Basic functionality test completed!');
        
        // Note about API testing
        console.log('\n📝 Note: To test actual API calls, replace the test API keys in .env with real ones');
        console.log('   Then the module will make actual requests to the LLM providers');

    } catch (error) {
        console.error('❌ Test failed:', error);
        process.exit(1);
    }
}

// Run the test
testLLMGateway();
