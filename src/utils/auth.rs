use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub api_key: Option<String>,
}

pub struct AuthManager {
    stored_credentials: HashMap<String, Credentials>,
}

impl AuthManager {
    pub fn new() -> Self {
        Self {
            stored_credentials: HashMap::new(),
        }
    }
    
    pub fn store_credentials(&mut self, service: &str, credentials: Credentials) {
        self.stored_credentials.insert(service.to_string(), credentials);
    }
    
    pub fn get_credentials(&self, service: &str) -> Option<&Credentials> {
        self.stored_credentials.get(service)
    }
    
    pub fn remove_credentials(&mut self, service: &str) {
        self.stored_credentials.remove(service);
    }
    
    pub fn list_services(&self) -> Vec<&String> {
        self.stored_credentials.keys().collect()
    }
}
