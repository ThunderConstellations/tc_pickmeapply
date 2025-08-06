use lettre::{
    message::{header, Message, Mailbox},
    transport::smtp::authentication::Credentials,
    SmtpTransport, Transport,
};
use serde::{Deserialize, Serialize};
use crate::app::tracking::ApplicationRecord;

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailConfig {
    pub smtp_server: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub from_email: String,
}

pub struct EmailService {
    config: EmailConfig,
}

impl EmailService {
    pub fn new(config: EmailConfig) -> Self {
        Self { config }
    }
    
    pub async fn send_email(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        let from = Mailbox::new(None, self.config.from_email.parse().map_err(|e| e.to_string())?);
        let to = Mailbox::new(None, to.parse().map_err(|e| e.to_string())?);
        
        let email = Message::builder()
            .from(from)
            .to(to)
            .subject(subject)
            .body(body.to_string())
            .map_err(|e| e.to_string())?;
        
        let creds = Credentials::new(self.config.username.clone(), self.config.password.clone());
        
        let mailer = SmtpTransport::relay(&self.config.smtp_server)
            .map_err(|e| e.to_string())?
            .credentials(creds)
            .build();
        
        match mailer.send(&email) {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("Failed to send email: {}", e)),
        }
    }
    
    pub async fn send_follow_up(&self, application: &ApplicationRecord, days_since: u32) -> Result<(), String> {
        let subject = format!("Follow Up: Application for {} Position", application.job_title);
        let body = format!(
            "Dear Hiring Manager,\n\nI hope this email finds you well. \
            I applied for the {} position at {} {} days ago and wanted to follow up on my application. \
            I remain very interested in this opportunity and believe my skills and experience make me a strong candidate.\n\n\
            I would appreciate any updates you can provide regarding the status of my application. \
            Please let me know if there is any additional information I can provide.\n\n\
            Thank you for your time and consideration.\n\nSincerely,\n[Your Name]",
            application.job_title, application.company, days_since
        );
        
        self.send_email("hiring@example.com", &subject, &body).await
    }
    
    pub async fn send_thank_you(&self, interview: &Interview) -> Result<(), String> {
        let subject = format!("Thank You - {} Interview", interview.job_title);
        let body = format!(
            "Dear {},\n\nThank you so much for taking the time to interview me for the {} position at {}. \
            I enjoyed learning more about the role and the company, and I'm very excited about this opportunity.\n\n\
            Our conversation reinforced my interest in this position, and I'm confident that my skills in {} \
            would allow me to make a significant contribution to your team.\n\n\
            Please don't hesitate to contact me if you need any additional information. \
            I look forward to hearing from you about the next steps.\n\nSincerely,\n[Your Name]",
            interview.interviewer_name, interview.job_title, interview.company,
            interview.key_skills_discussed.join(", ")
        );
        
        self.send_email(&interview.interviewer_email, &subject, &body).await
    }
}

#[derive(Debug)]
pub struct Interview {
    pub job_title: String,
    pub company: String,
    pub interviewer_name: String,
    pub interviewer_email: String,
    pub key_skills_discussed: Vec<String>,
}
