use std::path::PathBuf;
use eframe::egui;
use crate::config::{AppConfig, FirebaseConfig};
use crate::job_boards::JobBoardManager;
use crate::ai::AIManager;
use crate::backend::firebase::FirebaseService;
use crate::app::tracking::{ApplicationTracker, ApplicationRecord, ApplicationStatus};
use crate::app::features::ApplicationFeatures;
use crate::app::onboarding::OnboardingStep;

pub struct AppState {
    pub config: AppConfig,
    pub job_board_manager: JobBoardManager,
    pub ai_manager: Option<AIManager>,
    pub firebase_service: Option<FirebaseService>,
    pub features: Option<ApplicationFeatures>,
    pub application_tracker: ApplicationTracker,
    
    // UI State
    pub current_tab: Tab,
    pub show_settings: bool,
    pub show_about: bool,
    pub show_onboarding: bool,
    pub onboarding_complete: bool,
    pub onboarding_step: OnboardingStep,
    
    // Job Search
    pub search_query: String,
    pub search_location: String,
    pub job_results: Vec<crate::job_boards::JobListing>,
    pub saved_jobs: Vec<crate::job_boards::JobListing>,
    
    // Applications
    pub applications: Vec<ApplicationRecord>,
    pub selected_application_id: Option<String>,
    
    // Settings inputs
    pub job_titles_input: String,
    pub locations_input: String,
    pub avoid_keywords_input: String,
    pub avoid_companies_input: String,
    pub api_key_input: String,
    
    // Firebase
    pub use_firebase: bool,
    pub firebase_config: FirebaseConfig,
    
    // Messages
    pub success_message: Option<String>,
    pub error_message: Option<String>,
    
    // Statistics
    pub stats: ApplicationStatistics,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    JobSearch,
    Applications,
    Analytics,
    Settings,
}

#[derive(Debug, Default)]
pub struct ApplicationStatistics {
    pub applications_sent: u32,
    pub interviews_scheduled: u32,
    pub offers_received: u32,
    pub response_rate: u32,
    pub rejections: u32,
}

impl AppState {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Load configuration
        let config = AppConfig::load().unwrap_or_else(|_| {
            let default_config = AppConfig::default();
            default_config.save().unwrap();
            default_config
        });
        
        // Initialize managers
        let job_board_manager = JobBoardManager::new(None);
        let ai_manager = if !config.ai_settings.provider.is_empty() {
            Some(AIManager::new(
                &config.ai_settings.provider,
                &config.ai_settings.model,
                config.ai_settings.api_key.clone(),
            ))
        } else {
            None
        };
        
        let application_tracker = ApplicationTracker::new();
        
        // Check if onboarding is needed
        let onboarding_complete = !config.user.name.is_empty() 
            && !config.user.email.is_empty() 
            && !config.job_preferences.keywords.is_empty();
        
        Self {
            config,
            job_board_manager,
            ai_manager,
            firebase_service: None,
            features: None,
            application_tracker,
            current_tab: Tab::Dashboard,
            show_settings: false,
            show_about: false,
            show_onboarding: !onboarding_complete,
            onboarding_complete,
            onboarding_step: OnboardingStep::Welcome,
            search_query: String::new(),
            search_location: String::new(),
            job_results: Vec::new(),
            saved_jobs: Vec::new(),
            applications: Vec::new(),
            selected_application_id: None,
            job_titles_input: config.job_preferences.keywords.join(", "),
            locations_input: config.job_preferences.locations.join(", "),
            avoid_keywords_input: config.job_preferences.avoid_keywords.join(", "),
            avoid_companies_input: config.job_preferences.avoid_companies.join(", "),
            api_key_input: config.ai_settings.api_key.clone().unwrap_or_default(),
            use_firebase: !config.firebase.api_key.is_empty(),
            firebase_config: config.firebase.clone(),
            success_message: None,
            error_message: None,
            stats: ApplicationStatistics::default(),
        }
    }
    
    pub async fn initialize_ai(&mut self) -> Result<(), String> {
        self.ai_manager = Some(AIManager::new(
            &self.config.ai_settings.provider,
            &self.config.ai_settings.model,
            self.config.ai_settings.api_key.clone(),
        ));
        
        self.features = Some(ApplicationFeatures::new(self.ai_manager.as_ref().unwrap().clone()));
        
        Ok(())
    }
    
    pub async fn initialize_firebase(&mut self) -> Result<(), String> {
        if self.config.firebase.api_key.is_empty() {
            return Err("Firebase not configured".to_string());
        }
        
        self.firebase_service = Some(FirebaseService::new(self.config.firebase.clone())?);
        
        // Load user data from Firebase
        self.load_applications().await?;
        
        Ok(())
    }
    
    pub async fn search_jobs(&mut self) {
        self.job_results = self.job_board_manager
            .search_jobs(&self.search_query, &self.search_location)
            .await;
    }
    
    pub async fn apply_to_job(&mut self, job: &crate::job_boards::JobListing) -> Result<(), String> {
        // Check if we have AI features
        if self.features.is_none() {
            self.initialize_ai().await?;
        }
        
        let features = self.features.as_ref().unwrap();
        
        // Generate customized resume
        let base_resume = std::fs::read_to_string(&self.config.user.resume_path)
            .map_err(|e| format!("Failed to read resume: {}", e))?;
        
        let job_analysis = features.analyze_job_description(&job.description).await?;
        let skill_match = features.match_skills(&self.config.user.skills, &job_analysis.required_skills);
        let tailored_resume = features.generate_tailored_resume(
            &crate::documents::Resume {
                content: base_resume,
                template: "Modern".to_string(),
                skills: self.config.user.skills.clone(),
                experience: self.config.user.experience.clone(),
                education: self.config.user.education.clone(),
            },
            job,
        ).await?;
        
        // Generate cover letter
        let company_research = features.research_company(&job.company).await?;
        let cover_letter = features.generate_cover_letter(
            &self.config.user,
            job,
            &company_research,
        ).await?;
        
        // Create application record
        let application = ApplicationRecord {
            id: uuid::Uuid::new_v4().to_string(),
            company: job.company.clone(),
            job_title: job.title.clone(),
            pay: job.salary.clone(),
            location: job.location.clone(),
            phone: String::new(), // Would need to be extracted or provided
            link: job.url.clone(),
            date_applied: chrono::Utc::now(),
            status: ApplicationStatus::Applied,
            application_method: crate::app::tracking::ApplicationMethod::JobBoard,
            follow_up_date: None,
            contacts: Vec::new(),
            notes: String::new(),
            resume: tailored_resume.content,
            cover_letter,
        };
        
        // Submit application
        let success = self.job_board_manager.apply_to_job(job, &application).await;
        
        if success {
            self.save_application_record(&application).await?;
            Ok(())
        } else {
            Err("Failed to apply to job".to_string())
        }
    }
    
    pub async fn save_application_record(&mut self, application: &ApplicationRecord) -> Result<(), String> {
        // Add to local tracker
        self.application_tracker.add_record(application.clone())?;
        
        // Add to applications list
        self.applications.push(application.clone());
        
        // Update statistics
        self.stats.applications_sent += 1;
        
        // Save to Firebase if configured
        if let Some(ref firebase) = self.firebase_service {
            firebase.save_application_record(application).await?;
        }
        
        Ok(())
    }
    
    pub async fn load_applications(&mut self) -> Result<(), String> {
        if let Some(ref firebase) = self.firebase_service {
            self.applications = firebase.get_application_records().await?;
            
            // Update statistics
            self.stats.applications_sent = self.applications.len() as u32;
            self.stats.interviews_scheduled = self.applications.iter()
                .filter(|app| matches!(app.status, ApplicationStatus::InterviewScheduled | ApplicationStatus::Interviewed))
                .count() as u32;
            self.stats.offers_received = self.applications.iter()
                .filter(|app| matches!(app.status, ApplicationStatus::OfferReceived | ApplicationStatus::OfferAccepted))
                .count() as u32;
            
            if self.stats.applications_sent > 0 {
                let responded = self.stats.interviews_scheduled + self.stats.offers_received + self.stats.rejections;
                self.stats.response_rate = (responded * 100) / self.stats.applications_sent;
            }
        }
        
        Ok(())
    }
    
    pub async fn complete_onboarding(&mut self) {
        // Process job preferences
        self.config.job_preferences.keywords = self.job_titles_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        self.config.job_preferences.locations = self.locations_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        self.config.job_preferences.avoid_keywords = self.avoid_keywords_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        self.config.job_preferences.avoid_companies = self.avoid_companies_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        // Process AI settings
        if !self.api_key_input.is_empty() {
            self.config.ai_settings.api_key = Some(self.api_key_input.clone());
        }
        
        // Process Firebase settings
        if self.use_firebase {
            self.config.firebase = self.firebase_config.clone();
        }
        
        // Save configuration
        self.config.save().unwrap();
        
        // Initialize services
        if self.config.ai_settings.provider != "z-ai" && self.config.ai_settings.api_key.is_some() {
            let _ = self.initialize_ai().await;
        }
        
        if self.use_firebase {
            let _ = self.initialize_firebase().await;
        }
        
        // Mark onboarding as complete
        self.onboarding_complete = true;
        self.show_onboarding = false;
    }
    
    // Application tracking methods
    pub fn get_application_record(&self, id: &str) -> Option<&ApplicationRecord> {
        self.application_tracker.get_record(id)
    }
    
    pub fn update_application_status(&mut self, id: &str, status: ApplicationStatus) -> Result<(), String> {
        self.application_tracker.update_application_status(id, status)
    }
    
    pub fn add_follow_up(&mut self, id: &str, date: chrono::DateTime<chrono::Utc>) -> Result<(), String> {
        self.application_tracker.add_follow_up(id, date)
    }
    
    pub fn add_application_contact(&mut self, id: &str, contact: crate::app::tracking::ApplicationContact) -> Result<(), String> {
        self.application_tracker.add_contact(id, contact)
    }
    
    pub fn add_application_note(&mut self, id: &str, note: String) -> Result<(), String> {
        self.application_tracker.add_note(id, note)
    }
    
    pub fn export_applications_to_csv(&self) -> Result<Vec<u8>, String> {
        self.application_tracker.export_to_csv()
    }
    
    pub fn export_applications_to_json(&self) -> Result<String, String> {
        self.application_tracker.export_to_json()
    }
    
    pub fn get_application_statistics(&self) -> crate::app::tracking::ApplicationStatistics {
        self.application_tracker.generate_statistics()
    }
    
    pub fn get_upcoming_follow_ups(&self) -> Vec<&ApplicationRecord> {
        crate::app::functions::get_upcoming_follow_ups(self.application_tracker.get_records())
    }
    
    pub fn get_applications_by_status(&self, status: ApplicationStatus) -> Vec<&ApplicationRecord> {
        crate::app::functions::get_applications_by_status(self.application_tracker.get_records(), status)
    }
    
    pub fn get_salary_statistics(&self) -> crate::app::functions::SalaryStatistics {
        crate::app::functions::get_salary_statistics(self.application_tracker.get_records())
    }
}
