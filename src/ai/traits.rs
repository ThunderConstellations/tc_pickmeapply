use async_trait::async_trait;
use crate::job_boards::JobListing;

#[async_trait]
pub trait AIProvider: Send + Sync {
    async fn generate_text(&self, prompt: &str) -> Result<String, String>;
    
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
            .filter(|line| !line.trim().is_empty())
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
