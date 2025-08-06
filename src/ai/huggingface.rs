use async_trait::async_trait;
use crate::ai::traits::AIProvider;
use crate::job_boards::JobListing;

pub struct HuggingFace {
    model: String,
    api_key: Option<String>,
    client: reqwest::Client,
}

impl HuggingFace {
    pub fn new(model: &str, api_key: Option<String>) -> Self {
        Self {
            model: model.to_string(),
            api_key,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AIProvider for HuggingFace {
    async fn generate_text(&self, prompt: &str) -> Result<String, String> {
        let mut request = self.client
            .post(&format!("https://api-inference.huggingface.co/models/{}", self.model))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "inputs": prompt
            }));
        
        if let Some(ref api_key) = self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }
        
        let response = request.send().await
            .map_err(|e| format!("Failed to send request to Hugging Face: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Hugging Face API error: HTTP {}", response.status()));
        }
        
        let response_text = response.text().await
            .map_err(|e| format!("Failed to read Hugging Face response: {}", e))?;
        
        let response_data: Vec<serde_json::Value> = serde_json::from_str(&response_text)
            .map_err(|e| format!("Failed to parse Hugging Face response: {}", e))?;
        
        if let Some(first_result) = response_data.first() {
            if let Some(content) = first_result["generated_text"].as_str() {
                return Ok(content.to_string());
            }
        }
        
        Err("No content in Hugging Face response".to_string())
    }
}
