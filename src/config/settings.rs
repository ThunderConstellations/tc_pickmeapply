// This file contains additional configuration settings and helpers
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UISettings {
    pub theme: String,
    pub window_width: u32,
    pub window_height: u32,
    pub font_size: u32,
}

impl Default for UISettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            window_width: 1280,
            window_height: 800,
            font_size: 14,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub application_updates: bool,
    pub interview_reminders: bool,
    pub follow_up_reminders: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            application_updates: true,
            interview_reminders: true,
            follow_up_reminders: true,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdvancedSettings {
    pub auto_apply: bool,
    pub daily_application_limit: u32,
    pub application_interval_minutes: u32,
    pub enable_debug_logging: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            auto_apply: false,
            daily_application_limit: 10,
            application_interval_minutes: 30,
            enable_debug_logging: false,
        }
    }
}
