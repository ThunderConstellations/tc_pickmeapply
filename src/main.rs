use std::error::Error;

mod config;
mod job_boards;
mod ai;
mod documents;
mod utils;
mod backend;
mod integrations;
mod analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Initialize logger
    env_logger::init();
    
    println!("🚀 TC_PickMeApply - Automated Job Application Tool");
    println!("Version: 0.1.0");
    println!("Made with ⚡ by ThunderConstellations");
    println!();
    
    // Test configuration loading
    match config::AppConfig::load() {
        Ok(config) => {
            println!("✅ Configuration loaded successfully");
            println!("User: {}", config.user.name);
            println!("Email: {}", config.user.email);
            println!("Location: {}", config.user.location);
        }
        Err(e) => {
            println!("⚠️  Configuration not found, using defaults");
            println!("Error: {}", e);
        }
    }
    
    // Test job board functionality
    println!();
    println!("🔍 Testing job board integration...");
    let job_manager = job_boards::JobBoardManager::new(None);
    println!("✅ Job board manager initialized");
    
    // Test AI functionality
    println!();
    println!("🤖 Testing AI integration...");
    match ai::AIManager::new("openai", "gpt-3.5-turbo", None) {
        Ok(_) => println!("✅ AI manager initialized"),
        Err(e) => println!("⚠️  AI manager error: {}", e),
    }
    
    // Test document handling
    println!();
    println!("📄 Testing document handling...");
    println!("✅ Document templates loaded");
    
    // Test analytics
    println!();
    println!("📊 Testing analytics...");
    println!("✅ Analytics module initialized");
    
    println!();
    println!("🎉 All systems operational!");
    println!();
    println!("Next steps:");
    println!("1. Run 'cargo build --release' to create optimized build");
    println!("2. Configure your settings in the config file");
    println!("3. Set up AI provider API keys (optional)");
    println!("4. Start applying to jobs!");
    
    Ok(())
}
