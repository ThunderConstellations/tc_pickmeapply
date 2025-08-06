use crate::app::tracking::{ApplicationRecord, ApplicationStatus};
use chrono::{DateTime, Utc, Duration};

pub struct AnalyticsEngine {
    applications: Vec<ApplicationRecord>,
}

impl AnalyticsEngine {
    pub fn new(applications: Vec<ApplicationRecord>) -> Self {
        Self { applications }
    }
    
    pub fn generate_report(&self) -> AnalyticsReport {
        let mut report = AnalyticsReport::default();
        
        // Basic statistics
        report.total_applications = self.applications.len() as u32;
        
        // Status breakdown
        for application in &self.applications {
            match application.status {
                ApplicationStatus::Applied => report.applied += 1,
                ApplicationStatus::Viewed => report.viewed += 1,
                ApplicationStatus::InterviewScheduled | ApplicationStatus::Interviewed => report.interviews += 1,
                ApplicationStatus::TechnicalTest => report.technical_tests += 1,
                ApplicationStatus::SecondInterview => report.second_interviews += 1,
                ApplicationStatus::FinalInterview => report.final_interviews += 1,
                ApplicationStatus::OfferReceived => report.offers_received += 1,
                ApplicationStatus::OfferAccepted => report.offers_accepted += 1,
                ApplicationStatus::OfferDeclined => report.offers_declined += 1,
                ApplicationStatus::Rejected => report.rejections += 1,
                ApplicationStatus::Withdrawn => report.withdrawn += 1,
            }
        }
        
        // Calculate rates
        if report.total_applications > 0 {
            report.response_rate = ((report.viewed + report.interviews + report.technical_tests + 
                report.second_interviews + report.final_interviews + report.offers_received + 
                report.offers_accepted + report.offers_declined + report.rejections) as f32 / report.total_applications as f32) * 100.0;
            
            report.interview_rate = (report.interviews as f32 / report.total_applications as f32) * 100.0;
            report.offer_rate = (report.offers_received as f32 / report.total_applications as f32) * 100.0;
            report.acceptance_rate = if report.offers_received > 0 {
                (report.offers_accepted as f32 / report.offers_received as f32) * 100.0
            } else {
                0.0
            };
        }
        
        // Calculate average response time
        let mut total_response_time = Duration::zero();
        let mut response_count = 0;
        
        for application in &self.applications {
            if let Some(response_event) = self.get_first_response_event(application) {
                let response_time = response_event.timestamp.signed_duration_since(application.date_applied);
                total_response_time = total_response_time + response_time;
                response_count += 1;
            }
        }
        
        if response_count > 0 {
            report.average_response_time = total_response_time / response_count;
        }
        
        // Company analysis
        let mut company_stats = std::collections::HashMap::new();
        
        for application in &self.applications {
            let entry = company_stats.entry(application.company.clone()).or_insert(CompanyStats::default());
            entry.applications += 1;
            
            match application.status {
                ApplicationStatus::InterviewScheduled | ApplicationStatus::Interviewed => entry.interviews += 1,
                ApplicationStatus::OfferReceived | ApplicationStatus::OfferAccepted => entry.offers += 1,
                ApplicationStatus::Rejected => entry.rejections += 1,
                _ => {}
            }
        }
        
        // Calculate company success rates
        for (company, stats) in company_stats {
            if stats.applications > 0 {
                let success_rate = ((stats.interviews + stats.offers) as f32 / stats.applications as f32) * 100.0;
                report.company_success_rates.insert(company, success_rate);
            }
        }
        
        // Job board analysis
        let mut job_board_stats = std::collections::HashMap::new();
        
        for application in &self.applications {
            let method_name = format!("{:?}", application.application_method);
            let entry = job_board_stats.entry(method_name).or_insert(JobBoardStats::default());
            entry.applications += 1;
            
            match application.status {
                ApplicationStatus::InterviewScheduled | ApplicationStatus::Interviewed => entry.interviews += 1,
                ApplicationStatus::OfferReceived | ApplicationStatus::OfferAccepted => entry.offers += 1,
                ApplicationStatus::Rejected => entry.rejections += 1,
                _ => {}
            }
        }
        
        // Calculate job board success rates
        for (board, stats) in job_board_stats {
            if stats.applications > 0 {
                let success_rate = ((stats.interviews + stats.offers) as f32 / stats.applications as f32) * 100.0;
                report.job_board_success_rates.insert(board, success_rate);
            }
        }
        
        // Time-based analysis
        let now = Utc::now();
        let last_week = now - Duration::weeks(1);
        let last_month = now - Duration::days(30);
        let last_quarter = now - Duration::days(90);
        
        for application in &self.applications {
            if application.date_applied > last_week {
                report.applications_last_week += 1;
            }
            
            if application.date_applied > last_month {
                report.applications_last_month += 1;
            }
            
            if application.date_applied > last_quarter {
                report.applications_last_quarter += 1;
            }
        }
        
        report
    }
    
    fn get_first_response_event(&self, application: &ApplicationRecord) -> Option<&crate::app::tracking::TimelineEvent> {
        // In a real implementation, this would check the application timeline
        // For now, we'll return None
        None
    }
}

#[derive(Debug, Default)]
pub struct AnalyticsReport {
    // Basic statistics
    pub total_applications: u32,
    pub applied: u32,
    pub viewed: u32,
    pub interviews: u32,
    pub technical_tests: u32,
    pub second_interviews: u32,
    pub final_interviews: u32,
    pub offers_received: u32,
    pub offers_accepted: u32,
    pub offers_declined: u32,
    pub rejections: u32,
    pub withdrawn: u32,
    
    // Rates
    pub response_rate: f32,
    pub interview_rate: f32,
    pub offer_rate: f32,
    pub acceptance_rate: f32,
    
    // Timing
    pub average_response_time: Duration,
    
    // Company analysis
    pub company_success_rates: std::collections::HashMap<String, f32>,
    
    // Job board analysis
    pub job_board_success_rates: std::collections::HashMap<String, f32>,
    
    // Time-based analysis
    pub applications_last_week: u32,
    pub applications_last_month: u32,
    pub applications_last_quarter: u32,
}

#[derive(Debug, Default)]
struct CompanyStats {
    pub applications: u32,
    pub interviews: u32,
    pub offers: u32,
    pub rejections: u32,
}

#[derive(Debug, Default)]
struct JobBoardStats {
    pub applications: u32,
    pub interviews: u32,
    pub offers: u32,
    pub rejections: u32,
}
