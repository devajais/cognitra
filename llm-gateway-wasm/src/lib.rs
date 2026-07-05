use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, RequestMode, Response};
use serde::{Deserialize, Serialize};
use js_sys::Promise;
use std::collections::HashMap;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
    
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LLMRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
    pub stream: Option<bool>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
pub struct LLMResponse {
    pub content: String,
    pub model: String,
    pub usage: Option<Usage>,
    pub provider: String,
}

#[derive(Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Clone)]
pub enum LLMProvider {
    AzureOpenAI,
    Gemini,
    Perplexity,
}

impl LLMProvider {
    fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "azure" | "azure_openai" | "azureopenai" => Ok(LLMProvider::AzureOpenAI),
            "gemini" | "google" => Ok(LLMProvider::Gemini),
            "perplexity" | "pplx" => Ok(LLMProvider::Perplexity),
            _ => Err(format!("Unsupported provider: {}", s)),
        }
    }

    fn to_string(&self) -> String {
        match self {
            LLMProvider::AzureOpenAI => "azure_openai".to_string(),
            LLMProvider::Gemini => "gemini".to_string(),
            LLMProvider::Perplexity => "perplexity".to_string(),
        }
    }
}

#[wasm_bindgen]
pub struct LLMGateway {
    azure_api_key: Option<String>,
    azure_endpoint: Option<String>,
    gemini_api_key: Option<String>,
    perplexity_api_key: Option<String>,
}

#[wasm_bindgen]
impl LLMGateway {
    #[wasm_bindgen(constructor)]
    pub fn new() -> LLMGateway {
        console_error_panic_hook::set_once();
        
        LLMGateway {
            azure_api_key: None,
            azure_endpoint: None,
            gemini_api_key: None,
            perplexity_api_key: None,
        }
    }

    #[wasm_bindgen]
    pub fn set_azure_config(&mut self, api_key: String, endpoint: String) {
        self.azure_api_key = Some(api_key);
        self.azure_endpoint = Some(endpoint);
        console_log!("Azure OpenAI configuration set");
    }

    #[wasm_bindgen]
    pub fn set_azure_config_full(&mut self, api_key: String, endpoint: String, deployment_name: String, api_version: String) {
        self.azure_api_key = Some(api_key);
        // Store deployment name and API version in endpoint for now
        let full_endpoint = format!("{}|{}|{}", endpoint, deployment_name, api_version);
        self.azure_endpoint = Some(full_endpoint);
        console_log!("Azure OpenAI full configuration set");
    }

    #[wasm_bindgen]
    pub fn set_gemini_api_key(&mut self, api_key: String) {
        self.gemini_api_key = Some(api_key);
        console_log!("Gemini API key set");
    }

    #[wasm_bindgen]
    pub fn set_perplexity_api_key(&mut self, api_key: String) {
        self.perplexity_api_key = Some(api_key);
        console_log!("Perplexity API key set");
    }

    #[wasm_bindgen]
    pub async fn chat_completion(&self, provider: String, request_json: String) -> Result<String, JsValue> {
        let provider = LLMProvider::from_str(&provider)
            .map_err(|e| JsValue::from_str(&e))?;

        let request: LLMRequest = serde_json::from_str(&request_json)
            .map_err(|e| JsValue::from_str(&format!("Invalid request JSON: {}", e)))?;

        match provider {
            LLMProvider::AzureOpenAI => self.call_azure_openai_internal(request).await,
            LLMProvider::Gemini => self.call_gemini_internal(request).await,
            LLMProvider::Perplexity => self.call_perplexity_internal(request).await,
        }
    }

    async fn call_azure_openai_internal(&self, request: LLMRequest) -> Result<String, JsValue> {
        let api_key = self.azure_api_key.as_ref()
            .ok_or_else(|| JsValue::from_str("Azure API key not set"))?;
        let endpoint_config = self.azure_endpoint.as_ref()
            .ok_or_else(|| JsValue::from_str("Azure endpoint not set"))?;

        // Parse endpoint configuration (endpoint|deployment_name|api_version or just endpoint)
        let (endpoint, deployment_name, api_version) = if endpoint_config.contains('|') {
            let parts: Vec<&str> = endpoint_config.split('|').collect();
            if parts.len() >= 3 {
                (parts[0], parts[1], parts[2])
            } else {
                (endpoint_config.as_str(), "Jinvaani-gpt-4o", "2024-12-01-preview")
            }
        } else {
            // Fallback to default deployment name
            (endpoint_config.as_str(), "Jinvaani-gpt-4o", "2024-12-01-preview")
        };

        let url = format!("{}/openai/deployments/{}/chat/completions?api-version={}", 
                         endpoint, deployment_name, api_version);

        let mut headers = js_sys::Object::new();
        js_sys::Reflect::set(&headers, &"Content-Type".into(), &"application/json".into())?;
        js_sys::Reflect::set(&headers, &"api-key".into(), &api_key.clone().into())?;

        let body = serde_json::json!({
            "messages": request.messages,
            "max_tokens": request.max_tokens.unwrap_or(1000),
            "temperature": request.temperature.unwrap_or(0.7),
            "stream": request.stream.unwrap_or(false)
        });

        // Log the exact curl command
        console_log!("🔍 Azure OpenAI curl command:");
        console_log!("curl -X POST '{}' \\", url);
        console_log!("  -H 'Content-Type: application/json' \\");
        console_log!("  -H 'api-key: [REDACTED]' \\");
        console_log!("  -d '{}'", body.to_string());

        let response = self.make_request(&url, &body.to_string(), headers).await?;
        let response_text = self.get_response_text(response).await?;
        
        let parsed: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse Azure response: {}", e)))?;

        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let llm_response = LLMResponse {
            content,
            model: request.model,
            usage: parsed["usage"].as_object().map(|u| Usage {
                prompt_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                completion_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
                total_tokens: u["total_tokens"].as_u64().unwrap_or(0) as u32,
            }),
            provider: "azure_openai".to_string(),
        };

        serde_json::to_string(&llm_response)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize response: {}", e)))
    }

    async fn call_gemini_internal(&self, request: LLMRequest) -> Result<String, JsValue> {
        let api_key = self.gemini_api_key.as_ref()
            .ok_or_else(|| JsValue::from_str("Gemini API key not set"))?;

        let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent", 
                         request.model);

        let mut headers = js_sys::Object::new();
        js_sys::Reflect::set(&headers, &"Content-Type".into(), &"application/json".into())?;
        js_sys::Reflect::set(&headers, &"x-goog-api-key".into(), &api_key.clone().into())?;

        let body = serde_json::json!({
            "contents": [{
                "parts": [{
                    "text": request.messages.last().unwrap().content
                }]
            }],
            "generationConfig": {
                "maxOutputTokens": request.max_tokens.unwrap_or(1000),
                "temperature": request.temperature.unwrap_or(0.7)
            }
        });

        // Log the exact curl command
        console_log!("🔍 Gemini curl command:");
        console_log!("curl -X POST '{}' \\", url);
        console_log!("  -H 'Content-Type: application/json' \\");
        console_log!("  -H 'x-goog-api-key: [REDACTED]' \\");
        console_log!("  -d '{}'", body.to_string());

        let response = self.make_request(&url, &body.to_string(), headers).await?;
        let response_text = self.get_response_text(response).await?;
        
        let parsed: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse Gemini response: {}", e)))?;

        let content = parsed["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let llm_response = LLMResponse {
            content,
            model: request.model,
            usage: parsed["usageMetadata"].as_object().map(|u| Usage {
                prompt_tokens: u["promptTokenCount"].as_u64().unwrap_or(0) as u32,
                completion_tokens: u["candidatesTokenCount"].as_u64().unwrap_or(0) as u32,
                total_tokens: u["totalTokenCount"].as_u64().unwrap_or(0) as u32,
            }),
            provider: "gemini".to_string(),
        };

        serde_json::to_string(&llm_response)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize response: {}", e)))
    }

    async fn call_perplexity_internal(&self, request: LLMRequest) -> Result<String, JsValue> {
        let api_key = self.perplexity_api_key.as_ref()
            .ok_or_else(|| JsValue::from_str("Perplexity API key not set"))?;

        let url = "https://api.perplexity.ai/chat/completions";

        let mut headers = js_sys::Object::new();
        js_sys::Reflect::set(&headers, &"Content-Type".into(), &"application/json".into())?;
        js_sys::Reflect::set(&headers, &"Authorization".into(), &format!("Bearer {}", api_key).into())?;

        let body = serde_json::json!({
            "model": request.model,
            "messages": request.messages,
            "max_tokens": request.max_tokens.unwrap_or(1000),
            "temperature": request.temperature.unwrap_or(0.7),
            "stream": request.stream.unwrap_or(false)
        });

        // Log the exact curl command
        console_log!("🔍 Perplexity curl command:");
        console_log!("curl -X POST {} \\", url);
        console_log!("  -H 'Content-Type: application/json' \\");
        console_log!("  -H 'Authorization: Bearer [REDACTED]' \\");
        console_log!("  -d '{}'", body.to_string());

        let response = self.make_request(url, &body.to_string(), headers).await?;
        let response_text = self.get_response_text(response).await?;
        
        // Log the raw response for debugging
        console_log!("🔍 Perplexity raw response: {}", response_text);
        
        let parsed: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse Perplexity response: {}", e)))?;

        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let llm_response = LLMResponse {
            content,
            model: request.model,
            usage: parsed["usage"].as_object().map(|u| Usage {
                prompt_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                completion_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
                total_tokens: u["total_tokens"].as_u64().unwrap_or(0) as u32,
            }),
            provider: "perplexity".to_string(),
        };

        serde_json::to_string(&llm_response)
            .map_err(|e| JsValue::from_str(&format!("Failed to serialize response: {}", e)))
    }

    async fn make_request(&self, url: &str, body: &str, headers: js_sys::Object) -> Result<Response, JsValue> {
        let mut opts = RequestInit::new();
        opts.method("POST");
        opts.mode(RequestMode::Cors);
        opts.headers(&headers);
        opts.body(Some(&JsValue::from_str(body)));

        let request = Request::new_with_str_and_init(url, &opts)?;

        // Use global fetch function instead of window.fetch for Node.js compatibility
        let global = js_sys::global();
        let fetch_fn = js_sys::Reflect::get(&global, &"fetch".into())?;
        let fetch_fn = fetch_fn.dyn_into::<js_sys::Function>()?;
        
        let resp_value = JsFuture::from(
            fetch_fn.call1(&JsValue::undefined(), &request)?
                .dyn_into::<js_sys::Promise>()?
        ).await?;
        
        let resp: Response = resp_value.dyn_into()?;

        if !resp.ok() {
            return Err(JsValue::from_str(&format!("HTTP error: {}", resp.status())));
        }

        Ok(resp)
    }

    async fn get_response_text(&self, response: Response) -> Result<String, JsValue> {
        let text_promise = response.text()?;
        let text_value = JsFuture::from(text_promise).await?;
        Ok(text_value.as_string().unwrap_or_default())
    }

    // Public wrapper methods for direct provider calls
    #[wasm_bindgen]
    pub async fn call_azure_openai(&self, message: String) -> Result<String, JsValue> {
        let request = LLMRequest {
            model: "gpt-4o".to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: message,
            }],
            max_tokens: Some(150),
            temperature: Some(0.7),
            stream: Some(false),
        };
        self.call_azure_openai_internal(request).await
    }

    #[wasm_bindgen]
    pub async fn call_gemini(&self, message: String) -> Result<String, JsValue> {
        let request = LLMRequest {
            model: "gemini-2.5-flash".to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: message,
            }],
            max_tokens: Some(150),
            temperature: Some(0.7),
            stream: Some(false),
        };
        self.call_gemini_internal(request).await
    }

    #[wasm_bindgen]
    pub async fn call_perplexity(&self, message: String) -> Result<String, JsValue> {
        let request = LLMRequest {
            model: "llama-3.1-sonar-small-128k-online".to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: message,
            }],
            max_tokens: Some(150),
            temperature: Some(0.7),
            stream: Some(false),
        };
        self.call_perplexity_internal(request).await
    }

    #[wasm_bindgen]
    pub fn set_azure_openai_full_config(&mut self, api_key: String, endpoint: String, deployment_name: String, api_version: String) {
        self.azure_api_key = Some(api_key);
        let full_endpoint = format!("{}|{}|{}", endpoint, deployment_name, api_version);
        self.azure_endpoint = Some(full_endpoint);
        console_log!("Azure OpenAI full configuration set");
    }

    #[wasm_bindgen]
    pub fn set_gemini_config(&mut self, api_key: String) {
        self.gemini_api_key = Some(api_key);
        console_log!("Gemini configuration set");
    }

    #[wasm_bindgen]
    pub fn set_perplexity_config(&mut self, api_key: String) {
        self.perplexity_api_key = Some(api_key);
        console_log!("Perplexity configuration set");
    }

    #[wasm_bindgen]
    pub fn get_supported_providers(&self) -> String {
        serde_json::json!({
            "providers": [
                {
                    "name": "azure_openai",
                    "display_name": "Azure OpenAI",
                    "models": ["gpt-4", "gpt-4-turbo", "gpt-35-turbo"]
                },
                {
                    "name": "gemini",
                    "display_name": "Google Gemini",
                    "models": ["gemini-2.5-flash", "gemini-2.5-flash-lite"]
                },
                {
                    "name": "perplexity",
                    "display_name": "Perplexity",
                    "models": ["llama-3.1-sonar-small-128k-online", "llama-3.1-sonar-large-128k-online", "llama-3.1-sonar-huge-128k-online"]
                }
            ]
        }).to_string()
    }
}

// Initialize the module
#[wasm_bindgen(start)]
pub fn main() {
    console_log!("LLM Gateway WASM module initialized");
}
