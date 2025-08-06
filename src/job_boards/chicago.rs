use async_trait::async_trait;
use crate::job_boards::{JobBoard, JobListing, traits::JobBoard as JobBoardTrait};
use crate::app::tracking::ApplicationRecord;
use scraper::{Html, Selector};
use reqwest::Client;

pub struct ChicagoJobs {
    client: Client,
    base_url: String,
}

impl ChicagoJobs {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "https://www.chicagotribune.com".to_string(),
        }
    }
}

#[async_trait]
impl JobBoardTrait for ChicagoJobs {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self::new()
    }
    
    fn name(&self) -> &str {
        "Chicago Tribune Jobs"
    }
    
    fn priority(&self) -> u32 {
        15 // Higher priority for Chicago-specific jobs
    }
    
    async fn search(&self, query: &str, location: &str) -> Result<Vec<JobListing>, String> {
        let search_url = format!(
            "{}/jobs/search?q={}&l={}",
            self.base_url,
            urlencoding::encode(query),
            urlencoding::encode(location)
        );
        
        let response = self.client.get(&search_url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch Chicago Tribune jobs: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Failed to fetch Chicago Tribune jobs: HTTP {}", response.status()));
        }
        
        let html = response.text().await
            .map_err(|e| format!("Failed to parse Chicago Tribune jobs: {}", e))?;
        
        self.parse_job_listings(&html)
    }
    
    async fn apply(&self, job: &JobListing, _application: &ApplicationRecord) -> Result<(), String> {
        // In a real implementation, this would handle the application process
        // For now, we'll just log the application
        println!("Applying to {} at {} via Chicago Tribune Jobs", job.title, job.company);
        Ok(())
    }
}

impl ChicagoJobs {
    fn parse_job_listings(&self, html: &str) -> Result<Vec<JobListing>, String> {
        let document = Html::parse_document(html);
        let job_selector = Selector::parse(".job-listing").map_err(|e| e.to_string())?;
        let title_selector = Selector::parse(".job-title").map_err(|e| e.to_string())?;
        let company_selector = Selector::parse(".company-name").map_err(|e| e.to_string())?;
        let location_selector = Selector::parse(".job-location").map_err(|e| e.to_string())?;
        let link_selector = Selector::parse("a").map_err(|e| e.to_string())?;
        
        let mut jobs = Vec::new();
        
        for job_element in document.select(&job_selector) {
            let title = job_element.select(&title_selector)
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default();
                
            let company = job_element.select(&company_selector)
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default();
                
            let location = job_element.select(&location_selector)
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default();
                
            let link = job_element.select(&link_selector)
                .next()
                .and_then(|el| el.value().attr("href"))
                .map(|href| {
                    if href.starts_with("http") {
                        href.to_string()
                    } else {
                        format!("{}{}", self.base_url, href)
                    }
                })
                .unwrap_or_default();
                
            if !title.is_empty() && !link.is_empty() {
                jobs.push(JobListing {
                    id: uuid::Uuid::new_v4().to_string(),
                    title,
                    company,
                    location,
                    url: link,
                    description: String::new(), // Would need to fetch individual job pages
                    salary: None,
                    job_type: None,
                    posted_date: None,
                });
            }
        }
        
        Ok(jobs)
    }
}

pub struct ChicagoCompanyScraper {
    client: Client,
    chicago_companies: Vec<String>,
}

impl ChicagoCompanyScraper {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            chicago_companies: vec![
                "https://www.allstate.com/careers".to_string(),
                "https://www.boeing.com/careers".to_string(),
                "https://www.mcdonalds.com/careers".to_string(),
                "https://www.united.com/careers".to_string(),
                "https://www.caterpillar.com/careers".to_string(),
                "https://www.abbvie.com/careers".to_string(),
                "https://www.kraftheinz.com/careers".to_string(),
                "https://www.exeloncorp.com/careers".to_string(),
                "https://www.osfhealthcare.org/careers".to_string(),
                "https://www.uchospitals.edu/careers".to_string(),
                // Add more Chicago-based companies as needed
            ],
        }
    }
    
    pub async fn scrape_chicago_companies(&self) -> Result<Vec<JobListing>, String> {
        let mut all_jobs = Vec::new();
        
        for company_url in &self.chicago_companies {
            match self.scrape_company_jobs(company_url).await {
                Ok(mut jobs) => {
                    all_jobs.append(&mut jobs);
                },
                Err(e) => {
                    eprintln!("Failed to scrape {}: {}", company_url, e);
                }
            }
        }
        
        Ok(all_jobs)
    }
    
    async fn scrape_company_jobs(&self, company_url: &str) -> Result<Vec<JobListing>, String> {
        let response = self.client.get(company_url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch company website: {}", e))?;
        
        if !response.status().is_success() {
            return Ok(Vec::new());
        }
        
        let html = response.text().await
            .map_err(|e| format!("Failed to parse company website: {}", e))?;
        
        self.parse_company_jobs(company_url, &html)
    }
    
    fn parse_company_jobs(&self, company_url: &str, html: &str) -> Result<Vec<JobListing>, String> {
        let document = Html::parse_document(html);
        
        // Common selectors for job listings
        let job_selectors = vec![
            Selector::parse(".job-listing").unwrap_or_else(|_| Selector::parse(".job").unwrap()),
            Selector::parse(".career-opening").unwrap_or_else(|_| Selector::parse(".opening").unwrap()),
            Selector::parse(".position").unwrap_or_else(|_| Selector::parse(".opportunity").unwrap()),
            Selector::parse("a[href*='job']").unwrap_or_else(|_| Selector::parse("a[href*='career']").unwrap()),
        ];
        
        let mut jobs = Vec::new();
        
        for selector in job_selectors {
            for element in document.select(&selector) {
                let title = element.select(&Selector::parse(".title, .job-title, h3, h4").unwrap_or_else(|_| Selector::parse("h3").unwrap()))
                    .next()
                    .map(|el| el.text().collect::<String>())
                    .unwrap_or_default();
                    
                let link = element.select(&Selector::parse("a").unwrap())
                    .next()
                    .and_then(|el| el.value().attr("href"))
                    .map(|href| {
                        if href.starts_with("http") {
                            href.to_string()
                        } else if href.starts_with("/") {
                            let base_url = company_url.split('/').take(3).collect::<Vec<_>>().join("/");
                            format!("{}{}", base_url, href)
                        } else {
                            format!("{}/{}", company_url, href)
                        }
                    })
                    .unwrap_or_default();
                    
                if !title.is_empty() && !link.is_empty() {
                    jobs.push(JobListing {
                        id: uuid::Uuid::new_v4().to_string(),
                        title,
                        company: self.extract_company_name(company_url),
                        location: "Chicago, IL".to_string(),
                        url: link,
                        description: String::new(),
                        salary: None,
                        job_type: None,
                        posted_date: None,
                    });
                }
            }
        }
        
        Ok(jobs)
    }
    
    fn extract_company_name(&self, url: &str) -> String {
        // Extract company name from URL
        if let Some(domain) = url.split('/').nth(2) {
            if let Some(name) = domain.split('.').next() {
                return name.to_string();
            }
        }
        "Unknown Company".to_string()
    }
}
