use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: Option<String>,
    pub attendees: Vec<String>,
    pub reminders: Vec<CalendarReminder>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CalendarReminder {
    pub minutes_before: u32,
    pub method: String, // "email", "popup", etc.
}

#[async_trait]
pub trait CalendarProvider: Send + Sync {
    async fn create_event(&self, event: &CalendarEvent) -> Result<String, String>;
    async fn update_event(&self, event_id: &str, event: &CalendarEvent) -> Result<(), String>;
    async fn delete_event(&self, event_id: &str) -> Result<(), String>;
    async fn get_events(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<CalendarEvent>, String>;
}

pub struct GoogleCalendar {
    access_token: String,
    client: reqwest::Client,
}

impl GoogleCalendar {
    pub fn new(access_token: String) -> Self {
        Self {
            access_token,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl CalendarProvider for GoogleCalendar {
    async fn create_event(&self, event: &CalendarEvent) -> Result<String, String> {
        // Implementation for creating Google Calendar event
        Ok("event_id".to_string())
    }
    
    async fn update_event(&self, event_id: &str, event: &CalendarEvent) -> Result<(), String> {
        // Implementation for updating Google Calendar event
        Ok(())
    }
    
    async fn delete_event(&self, event_id: &str) -> Result<(), String> {
        // Implementation for deleting Google Calendar event
        Ok(())
    }
    
    async fn get_events(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<CalendarEvent>, String> {
        // Implementation for getting Google Calendar events
        Ok(Vec::new())
    }
}

// Similar implementations for Outlook, Apple Calendar, etc.
