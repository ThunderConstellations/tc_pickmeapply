use async_trait::async_trait;
use crate::ai::traits::AIProvider;
use crate::job_boards::JobListing;

pub struct ZAIProvider {
    model: String,
}

impl ZAIProvider {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
        }
    }
}

#[async_trait]
impl AIProvider for ZAIProvider {
    async fn generate_text(&self, prompt: &str) -> Result<String, String> {
        // Use the z-ai-web-dev-sdk to generate text
        match ZAI::create().await {
            Ok(zai) => {
                let completion = zai.chat.completions.create({
                    messages: vec![
                        {
                            role: "user".to_string(),
                            content: prompt.to_string(),
                        }
                    ],
                    model: self.model.clone(),
                    // Other parameters like temperature, max_tokens, etc. can be added here.
                }).await;

                match completion {
                    Ok(response) => {
                        // Extract the message content from the first choice
                        if let Some(choice) = response.choices.first() {
                            if let Some(message) = &choice.message {
                                return Ok(message.content.clone());
                            }
                        }
                        Err("No content in Z.ai response".to_string())
                    },
                    Err(e) => Err(format!("Z.ai API error: {}", e)),
                }
            },
            Err(e) => Err(format!("Failed to initialize Z.ai: {}", e)),
        }
    }
    
    async fn generate_interview_questions(&self, job_description: &str) -> Result<Vec<String>, String> {
        let prompt = format!(
            "Generate 10 common interview questions for a job with this description:\n\n{}",
            job_description
        );
        
        let response = self.generate_text(&prompt).await?;
        
        // Parse the response to extract questions
        // In a real implementation, this would be more robust
        let questions: Vec<String> = response
            .split('\n')
            .filter(|line| !line.trim().is_empty() && (line.trim().starts_with('?') || line.trim().starts_with数字.to_string() + "."))
            .map(|s| s.trim().to_string())
            .collect();
        
        Ok(questions)
    }
    
    async fn generate_sample_answers(&self, questions: &[String]) -> Result<Vec<String>, String> {
        let prompt = format!(
            "Provide sample answers for these interview questions:\n\n{}",
            questions.join("\n")
        );
        
        let response = self.generate_text(&prompt).await?;
        
        // Parse the response to extract answers
        // In a real implementation, this would be more robust
        let answers: Vec<String> = response
            .split('\n')
            .filter(|line| !line.trim().is_empty())
            .map(|s| s.trim().to_string())
            .collect();
        
        Ok(answers)
    }
    
    async fn generate_interview_tips(&self, job: &JobListing) -> Result<String, String> {
        let prompt = format!(
            "Provide tips for interviewing for a {} position at {}. \
            Include advice on how to prepare, what to expect, and how to stand out.",
            job.title, job.company
        );
        
        self.generate_text(&prompt).await
    }
}
