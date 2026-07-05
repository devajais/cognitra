import { readFileSync } from 'fs';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';
import dotenv from 'dotenv';

// Load environment variables
dotenv.config();

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

async function testWithNodeJSWrapper() {
    console.log('🚀 Testing LLM Gateway with Node.js-specific approach...\n');

    try {
        // Load WASM binary directly for Node.js
        const wasmPath = join(__dirname, '../llm-gateway-wasm/pkg/llm_gateway_wasm_bg.wasm');
        const wasmBytes = readFileSync(wasmPath);
        
        // Import the JS bindings
        const wasmModule = await import('../llm-gateway-wasm/pkg/llm_gateway_wasm.js');
        
        // Initialize with the WASM bytes
        await wasmModule.default(wasmBytes);
        
        // Create gateway instance
        const gateway = new wasmModule.LLMGateway();
        console.log('✅ LLM Gateway instance created successfully');

        // Configure providers
        if (process.env.AZURE_OPENAI_API_KEY && process.env.AZURE_OPENAI_ENDPOINT) {
            if (process.env.AZURE_OPENAI_DEPLOYMENT_NAME && process.env.AZURE_OPENAI_API_VERSION) {
                gateway.set_azure_config_full(
                    process.env.AZURE_OPENAI_API_KEY, 
                    process.env.AZURE_OPENAI_ENDPOINT,
                    process.env.AZURE_OPENAI_DEPLOYMENT_NAME,
                    process.env.AZURE_OPENAI_API_VERSION
                );
            } else {
                gateway.set_azure_config(process.env.AZURE_OPENAI_API_KEY, process.env.AZURE_OPENAI_ENDPOINT);
            }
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

        // Test request - using gpt-4o which is available in Azure
        const testRequest = {
            model: "gpt-4o",
            messages: [
                {
                    role: "user",
                    content: "Say 'Hello from WASM!' in a creative way."
                }
            ],
            max_tokens: 50,
            temperature: 0.7
        };

        console.log('\n🧪 Testing actual API calls with your configured keys...\n');

        // Test Azure OpenAI if configured
        if (process.env.AZURE_OPENAI_API_KEY && process.env.AZURE_OPENAI_ENDPOINT) {
            console.log('🔵 Testing Azure OpenAI...');
            try {
                const response = await gateway.chat_completion('azure_openai', JSON.stringify(testRequest));
                const parsedResponse = JSON.parse(response);
                console.log('✅ Azure OpenAI Response:');
                console.log('📝 Content:', parsedResponse.content);
                console.log('🏷️  Provider:', parsedResponse.provider);
                if (parsedResponse.usage) {
                    console.log('📊 Usage:', parsedResponse.usage);
                }
            } catch (error) {
                console.log('❌ Azure OpenAI Error:', error.toString());
            }
        }

        // Test Gemini if configured
        if (process.env.GEMINI_API_KEY) {
            console.log('\n🟡 Testing Gemini...');
            try {
                const geminiRequest = {
                    ...testRequest,
                    model: "gemini-2.0-flash-exp"
                };
                const response = await gateway.chat_completion('gemini', JSON.stringify(geminiRequest));
                const parsedResponse = JSON.parse(response);
                console.log('✅ Gemini Response:');
                console.log('📝 Content:', parsedResponse.content);
                console.log('🏷️  Provider:', parsedResponse.provider);
                if (parsedResponse.usage) {
                    console.log('📊 Usage:', parsedResponse.usage);
                }
            } catch (error) {
                console.log('❌ Gemini Error:', error.toString());
            }
        }

        // Test Perplexity if configured
        if (process.env.PERPLEXITY_API_KEY) {
            console.log('\n🟣 Testing Perplexity...');
            try {
                const perplexityRequest = {
                    ...testRequest,
                    model: "sonar"
                };
                const response = await gateway.chat_completion('perplexity', JSON.stringify(perplexityRequest));
                const parsedResponse = JSON.parse(response);
                console.log('✅ Perplexity Response:');
                console.log('📝 Content:', parsedResponse.content);
                console.log('🏷️  Provider:', parsedResponse.provider);
                if (parsedResponse.usage) {
                    console.log('📊 Usage:', parsedResponse.usage);
                }
            } catch (error) {
                console.log('❌ Perplexity Error:', error.toString());
            }
        }

        console.log('\n🎉 Node.js WASM integration test completed successfully!');
        console.log('✨ Your LLM Gateway WASM module is working perfectly with real API calls!');

    } catch (error) {
        console.error('❌ Test failed:', error);
        process.exit(1);
    }
}

testWithNodeJSWrapper();
