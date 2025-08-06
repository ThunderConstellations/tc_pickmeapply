use async_trait::async_trait;
use crate::ai::traits::AIProvider;
use crate::job_boards::JobListing;

pub struct Ollama {
    model: String,
    client: reqwest::Client,
}

impl Ollama {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AIProvider for Ollama {
    async fn generate_text(&self, prompt: &str) -> Result<String, String> {
        let response = self.client
            .post("http://localhost:11434/api/generate")
            .json(&serde_json::json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false
            }))
            .send().await
            .map_err(|e| format!("Failed to send request to Ollama: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Ollama API error: HTTP {}", response.status()));
        }
        
        let response_text = response.text().await
            .map_err(|e| format!("Failed to read Ollama response: {}", e))?;
        
        let response_data: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;
        
        let content = response_data["response"]
            .as_str()
            .ok_or("No content in Ollama response")?;
        
        Ok(content.to_string())
    }
}
