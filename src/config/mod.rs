pub mod settings;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use directories::ProjectDirs;

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub user: UserInfo,
    pub job_preferences: JobPreferences,
    pub ai_settings: AISettings,
    pub job_boards: Vec<JobBoardConfig>,
    pub firebase: FirebaseConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub resume_path: String,
    pub skills: Vec<String>,
    pub experience: Vec<WorkExperience>,
    pub education: Vec<Education>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkExperience {
    pub title: String,
    pub company: String,
    pub start_date: String,
    pub end_date: Option<String>,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Education {
    pub degree: String,
    pub field: String,
    pub institution: String,
    pub graduation_year: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobPreferences {
    pub keywords: Vec<String>,
    pub locations: Vec<String>,
    pub remote_only: bool,
    pub avoid_keywords: Vec<String>,
    pub avoid_companies: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AISettings {
    pub provider: String,
    pub model: String,
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobBoardConfig {
    pub name: String,
    pub enabled: bool,
    pub credentials: Option<Credentials>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String, // Should be encrypted
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FirebaseConfig {
    pub api_key: String,
    pub database_url: String,
    pub project_id: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            user: UserInfo {
                name: String::new(),
                email: String::new(),
                phone: String::new(),
                location: String::new(),
                resume_path: String::new(),
                skills: Vec::new(),
                experience: Vec::new(),
                education: Vec::new(),
            },
            job_preferences: JobPreferences {
                keywords: Vec::new(),
                locations: Vec::new(),
                remote_only: false,
                avoid_keywords: Vec::new(),
                avoid_companies: Vec::new(),
            },
            ai_settings: AISettings {
                provider: "z-ai".to_string(), // Default to Z.ai
                model: "default".to_string(),
                api_key: None,
            },
            job_boards: Vec::new(),
            firebase: FirebaseConfig {
                api_key: String::new(),
                database_url: String::new(),
                project_id: String::new(),
            },
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self, String> {
        let proj_dirs = ProjectDirs::from("com", "tc", "PickMeApply")
            .ok_or("Failed to get project directory")?;
        
        let config_dir = proj_dirs.config_dir();
        let config_path = config_dir.join("config.toml");
        
        if !config_path.exists() {
            return Ok(Self::default());
        }
        
        let config_str = fs::read_to_string(config_path)
            .map_err(|e| format!("Failed to read config: {}", e))?;
        
        toml::from_str(&config_str)
            .map_err(|e| format!("Failed to parse config: {}", e))
    }
    
    pub fn save(&self) -> Result<(), String> {
        let proj_dirs = ProjectDirs::from("com", "tc", "PickMeApply")
            .ok_or("Failed to get project directory")?;
        
        let config_dir = proj_dirs.config_dir();
        fs::create_dir_all(config_dir)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
        
        let config_path = config_dir.join("config.toml");
        let config_str = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        
        fs::write(config_path, config_str)
            .map_err(|e| format!("Failed to write config: {}", e))?;
        
        Ok(())
    }
}
