use async_trait::async_trait;
use crate::job_boards::JobListing;
use crate::app::tracking::ApplicationRecord;

#[async_trait]
pub trait JobBoard: Send + Sync {
    fn new() -> Self
    where
        Self: Sized;
    
    fn name(&self) -> &str;
    
    fn priority(&self) -> u32 {
        10 // Default priority
    }
    
    fn supports_domain(&self, url: &str) -> bool {
        url.contains(self.name().to_lowercase().replace(" ", ""))
    }
    
    async fn search(&self, query: &str, location: &str) -> Result<Vec<JobListing>, String>;
    
    async fn apply(&self, job: &JobListing, application: &ApplicationRecord) -> Result<(), String>;
    
    async fn apply_to_career_page(&self, url: &str, application: &ApplicationRecord) -> Result<(), String> {
        // Default implementation - can be overridden by specific job boards
        Err(format!("Career page applications not supported by {}", self.name()))
    }
}
