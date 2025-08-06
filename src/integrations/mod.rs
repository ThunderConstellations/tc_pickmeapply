pub mod calendar;
pub mod email;

use calendar::{CalendarProvider, GoogleCalendar};
use email::EmailService;
use crate::config::EmailConfig;

pub struct IntegrationManager {
    calendar: Option<Box<dyn CalendarProvider>>,
    email: Option<EmailService>,
}

impl IntegrationManager {
    pub fn new(email_config: Option<EmailConfig>) -> Self {
        let email = email_config.map(EmailService::new);
        
        Self {
            calendar: None, // Would be initialized based on user preference
            email,
        }
    }
    
    pub fn set_calendar_provider(&mut self, provider: Box<dyn CalendarProvider>) {
        self.calendar = Some(provider);
    }
    
    pub fn get_calendar(&self) -> Option<&dyn CalendarProvider> {
        self.calendar.as_deref()
    }
    
    pub fn get_email(&self) -> Option<&EmailService> {
        self.email.as_ref()
    }
}
