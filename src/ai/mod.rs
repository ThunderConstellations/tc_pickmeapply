pub mod traits;
pub mod openrouter;
pub mod ollama;
pub mod huggingface;
pub mod zai; // Added Z.ai module

use traits::AIProvider;
use openrouter::OpenRouter;
use ollama::Ollama;
use huggingface::HuggingFace;
use zai::ZAIProvider; // Added Z.ai provider

pub struct AIManager {
    provider: Box<dyn AIProvider>,
}

impl AIManager {
    pub fn new(provider_type: &str, model: &str, api_key: Option<String>) -> Self {
        let provider: Box<dyn AIProvider> = match provider_type {
            "openrouter" => Box::new(OpenRouter::new(model, api_key)),
            "ollama" => Box::new(Ollama::new(model)),
            "huggingface" => Box::new(HuggingFace::new(model, api_key)),
            "z-ai" => Box::new(ZAIProvider::new(model)), // Added Z.ai provider
            _ => Box::new(OpenRouter::new("gpt-3.5-turbo", None)),
        };
        
        Self { provider }
    }
    
    pub async fn generate_text(&self, prompt: &str) -> Result<String, String> {
        self.provider.generate_text(prompt).await
    }
    
    pub async fn generate_interview_questions(&self, job_description: &str) -> Result<Vec<String>, String> {
        self.provider.generate_interview_questions(job_description).await
    }
    
    pub async fn generate_sample_answers(&self, questions: &[String]) -> Result<Vec<String>, String> {
        self.provider.generate_sample_answers(questions).await
    }
    
    pub async fn generate_interview_tips(&self, job: &crate::job_boards::JobListing) -> Result<String, String> {
        self.provider.generate_interview_tips(job).await
    }
}
