pub mod firebase;

use firebase::FirebaseService;
use crate::config::FirebaseConfig;

pub struct BackendManager {
    firebase: Option<FirebaseService>,
}

impl BackendManager {
    pub fn new(firebase_config: Option<FirebaseConfig>) -> Result<Self, String> {
        let firebase = if let Some(config) = firebase_config {
            if !config.api_key.is_empty() {
                Some(FirebaseService::new(config)?)
            } else {
                None
            }
        } else {
            None
        };
        
        Ok(Self { firebase })
    }
    
    pub fn get_firebase(&self) -> Option<&FirebaseService> {
        self.firebase.as_ref()
    }
}
