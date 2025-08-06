use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationRecord {
    pub id: String,
    pub company: String,
    pub job_title: String,
    pub pay: Option<String>,
    pub location: String,
    pub phone: String,
    pub link: String,
    pub date_applied: DateTime<Utc>,
    pub status: ApplicationStatus,
    pub application_method: ApplicationMethod,
    pub follow_up_date: Option<DateTime<Utc>>,
    pub contacts: Vec<ApplicationContact>,
    pub notes: String,
    pub resume: String,
    pub cover_letter: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApplicationStatus {
    Applied,
    Viewed,
    InterviewScheduled,
    Interviewed,
    TechnicalTest,
    SecondInterview,
    FinalInterview,
    OfferReceived,
    OfferAccepted,
    OfferDeclined,
    Rejected,
    Withdrawn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApplicationMethod {
    JobBoard,
    CompanyWebsite,
    Email,
    Referral,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationContact {
    pub id: String,
    pub name: String,
    pub title: String,
    pub email: String,
    pub phone: String,
    pub notes: String,
}

pub struct ApplicationTracker {
    records: Vec<ApplicationRecord>,
}

impl ApplicationTracker {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }
    
    pub fn add_record(&mut self, record: ApplicationRecord) -> Result<(), String> {
        self.records.push(record);
        Ok(())
    }
    
    pub fn get_record(&self, id: &str) -> Option<&ApplicationRecord> {
        self.records.iter().find(|r| r.id == id)
    }
    
    pub fn get_records(&self) -> &[ApplicationRecord] {
        &self.records
    }
    
    pub fn update_application_status(&mut self, id: &str, status: ApplicationStatus) -> Result<(), String> {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == id) {
            record.status = status;
            Ok(())
        } else {
            Err("Application record not found".to_string())
        }
    }
    
    pub fn add_follow_up(&mut self, id: &str, date: DateTime<Utc>) -> Result<(), String> {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == id) {
            record.follow_up_date = Some(date);
            Ok(())
        } else {
            Err("Application record not found".to_string())
        }
    }
    
    pub fn add_contact(&mut self, id: &str, contact: ApplicationContact) -> Result<(), String> {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == id) {
            record.contacts.push(contact);
            Ok(())
        } else {
            Err("Application record not found".to_string())
        }
    }
    
    pub fn add_note(&mut self, id: &str, note: String) -> Result<(), String> {
        if let Some(record) = self.records.iter_mut().find(|r| r.id == id) {
            record.notes = note;
            Ok(())
        } else {
            Err("Application record not found".to_string())
        }
    }
    
    pub fn export_to_csv(&self) -> Result<Vec<u8>, String> {
        let mut wtr = csv::Writer::from_vec();
        
        // Write header
        wtr.write_record(&[
            "ID", "Company", "Job Title", "Pay", "Location", "Phone", "Link", 
            "Date Applied", "Status", "Application Method", "Follow Up Date", "Notes"
        ])?;
        
        // Write records
        for record in &self.records {
            wtr.write_record(&[
                &record.id,
                &record.company,
                &record.job_title,
                &record.pay.as_deref().unwrap_or(""),
                &record.location,
                &record.phone,
                &record.link,
                &record.date_applied.to_rfc3339(),
                &format!("{:?}", record.status),
                &format!("{:?}", record.application_method),
                &record.follow_up_date.map(|d| d.to_rfc3339()).unwrap_or_default(),
                &record.notes,
            ])?;
        }
        
        wtr.into_inner().map_err(|e| format!("Failed to write CSV: {}", e))
    }
    
    pub fn export_to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.records)
            .map_err(|e| format!("Failed to serialize to JSON: {}", e))
    }
    
    pub fn generate_statistics(&self) -> ApplicationStatistics {
        let mut stats = ApplicationStatistics::default();
        
        for record in &self.records {
            stats.total_applications += 1;
            
            match record.status {
                ApplicationStatus::InterviewScheduled | ApplicationStatus::Interviewed | 
                ApplicationStatus::TechnicalTest | ApplicationStatus::SecondInterview | 
                ApplicationStatus::FinalInterview => {
                    stats.interviews += 1;
                },
                ApplicationStatus::OfferReceived | ApplicationStatus::OfferAccepted => {
                    stats.offers += 1;
                },
                ApplicationStatus::Rejected => {
                    stats.rejections += 1;
                },
                _ => {}
            }
            
            match record.application_method {
                ApplicationMethod::JobBoard => stats.job_board_applications += 1,
                ApplicationMethod::CompanyWebsite => stats.company_website_applications += 1,
                ApplicationMethod::Email => stats.email_applications += 1,
                ApplicationMethod::Referral => stats.referral_applications += 1,
                ApplicationMethod::Other => stats.other_applications += 1,
            }
        }
        
        if stats.total_applications > 0 {
            stats.response_rate = ((stats.interviews + stats.offers + stats.rejections) as f32 / stats.total_applications as f32) * 100.0;
            stats.interview_rate = (stats.interviews as f32 / stats.total_applications as f32) * 100.0;
            stats.offer_rate = (stats.offers as f32 / stats.total_applications as f32) * 100.0;
        }
        
        stats
    }
}

#[derive(Debug, Default)]
pub struct ApplicationStatistics {
    pub total_applications: u32,
    pub interviews: u32,
    pub offers: u32,
    pub rejections: u32,
    pub response_rate: f32,
    pub interview_rate: f32,
    pub offer_rate: f32,
    pub job_board_applications: u32,
    pub company_website_applications: u32,
    pub email_applications: u32,
    pub referral_applications: u32,
    pub other_applications: u32,
}
