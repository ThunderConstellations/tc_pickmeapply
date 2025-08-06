use async_trait::async_trait;
use crate::ai::traits::AIProvider;
use crate::job_boards::JobListing;

pub struct OpenRouter {
    model: String,
    api_key: Option<String>,
    client: reqwest::Client,
}

impl OpenRouter {
    pub fn new(model: &str, api_key: Option<String>) -> Self {
        Self {
            model: model.to_string(),
            api_key,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AIProvider for OpenRouter {
    async fn generate_text(&self, prompt: &str) -> Result<String, String> {
        let mut request = self.client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": self.model,
                "messages": [
                    {
                        "role": "user",
                        "content": prompt
                    }
                ]
            }));
        
        if let Some(ref api_key) = self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }
        
        let response = request.send().await
            .map_err(|e| format!("Failed to send request to OpenRouter: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("OpenRouter API error: HTTP {}", response.status()));
        }
        
        let response_text = response.text().await
            .map_err(|e| format!("Failed to read OpenRouter response: {}", e))?;
        
        let response_data: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| format!("Failed to parse OpenRouter response: {}", e))?;
        
        let content = response_data["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("No content in OpenRouter response")?;
        
        Ok(content.to_string())
    }
}
