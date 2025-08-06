pub mod traits;
pub mod adzuna;
pub mod indeed;
pub mod linkedin;
pub mod glassdoor;
pub mod monster;
pub mod careerbuilder;
pub mod ziprecruiter;
pub mod dice;
pub mod builtinnyc;
pub mod angelco;
pub mod remoteok;
pub mod wellfound;
pub mod upwork;
pub mod fiverr;
pub mod topcv;
pub mod reed;
pub mod totaljobs;
pub mod cwjobs;
pub mod generic_career_page;
pub mod chicago;

use traits::JobBoard;
use adzuna::Adzuna;
use indeed::Indeed;
use linkedin::LinkedIn;
use glassdoor::Glassdoor;
use monster::Monster;
use careerbuilder::CareerBuilder;
use ziprecruiter::ZipRecruiter;
use dice::Dice;
use builtinnyc::BuiltInNYC;
use angelco::AngelCo;
use remoteok::RemoteOK;
use wellfound::WellFound;
use upwork::Upwork;
use fiverr::Fiverr;
use topcv::TopCV;
use reed::Reed;
use totaljobs::TotalJobs;
use cwjobs::CWJobs;
use generic_career_page::GenericCareerPage;
use chicago::{ChicagoJobs, ChicagoCompanyScraper};

use crate::backend::firebase::FirebaseService;
use crate::app::tracking::ApplicationRecord;

pub struct JobBoardManager {
    boards: Vec<Box<dyn JobBoard>>,
    firebase: Option<FirebaseService>,
    chicago_company_scraper: ChicagoCompanyScraper,
}

impl JobBoardManager {
    pub fn new(firebase: Option<FirebaseService>) -> Self {
        let mut boards: Vec<Box<dyn JobBoard>> = vec![
            Box::new(Adzuna::new()),
            Box::new(Indeed::new()),
            Box::new(LinkedIn::new()),
            Box::new(Glassdoor::new()),
            Box::new(Monster::new()),
            Box::new(CareerBuilder::new()),
            Box::new(ZipRecruiter::new()),
            Box::new(Dice::new()),
            Box::new(BuiltInNYC::new()),
            Box::new(AngelCo::new()),
            Box::new(RemoteOK::new()),
            Box::new(WellFound::new()),
            Box::new(Upwork::new()),
            Box::new(Fiverr::new()),
            Box::new(TopCV::new()),
            Box::new(Reed::new()),
            Box::new(TotalJobs::new()),
            Box::new(CWJobs::new()),
            Box::new(GenericCareerPage::new()),
            Box::new(ChicagoJobs::new()),
        ];
        
        // Sort boards by priority
        boards.sort_by(|a, b| b.priority().cmp(&a.priority()));
        
        Self { 
            boards, 
            firebase,
            chicago_company_scraper: ChicagoCompanyScraper::new(),
        }
    }
    
    pub async fn search_jobs(&self, query: &str, location: &str) -> Vec<JobListing> {
        let mut results = Vec::new();
        
        for board in &self.boards {
            if let Ok(mut jobs) = board.search(query, location).await {
                results.append(&mut jobs);
            }
        }
        
        results
    }
    
    pub async fn apply_to_job(&self, job: &JobListing, application: &ApplicationRecord) -> bool {
        if let Some(board) = self.boards.iter().find(|b| b.supports_domain(&job.url)) {
            board.apply(job, application).await.is_ok()
        } else {
            false
        }
    }
    
    pub async fn apply_to_company_career_page(&self, url: &str, application: &ApplicationRecord) -> bool {
        if let Some(board) = self.boards.iter().find(|b| b.supports_domain(url)) {
            board.apply_to_career_page(url, application).await.is_ok()
        } else {
            false
        }
    }
    
    pub async fn scrape_chicago_companies(&self) -> Result<Vec<JobListing>, String> {
        self.chicago_company_scraper.scrape_chicago_companies().await
    }
    
    pub async fn save_to_firebase(&self, job: &JobListing, application: &ApplicationRecord) -> Result<(), String> {
        if let Some(ref firebase) = self.firebase {
            firebase.save_application(job, application).await
        } else {
            Err("Firebase not configured".to_string())
        }
    }
}

#[derive(Debug, Clone)]
pub struct JobListing {
    pub id: String,
    pub title: String,
    pub company: String,
    pub location: String,
    pub url: String,
    pub description: String,
    pub salary: Option<String>,
    pub job_type: Option<String>,
    pub posted_date: Option<String>,
}
