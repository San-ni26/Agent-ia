use std::env;
use dotenvy::dotenv;
use crate::config::Settings;

pub fn load() -> Result<Settings, Box<dyn std::error::Error>> {
    // Charger .env si présent
    let _ = dotenv();
    
    // Lire les variables d'environnement
    let mut settings = Settings::default();
    
    settings.port = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    
    settings.log_level = env::var("LOG_LEVEL")
        .unwrap_or_else(|_| "info".to_string());
    
    settings.llm_provider = env::var("LLM_PROVIDER")
        .unwrap_or_else(|_| "openai".to_string());
    
    settings.llm_api_key = env::var("LLM_API_KEY").ok();
    
    settings.llm_model = env::var("LLM_MODEL")
        .unwrap_or_else(|_| "gpt-4-turbo".to_string());
    
    settings.llm_api_url = env::var("LLM_API_URL").ok();
    
    settings.use_docker = env::var("USE_DOCKER")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(false);
    
    settings.sandbox_timeout_secs = env::var("SANDBOX_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    
    settings.sandbox_memory_mb = env::var("SANDBOX_MEMORY_MB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(512);
    
    settings.sandbox_cpu_quota = env::var("SANDBOX_CPU_QUOTA")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.5);
    
    settings.database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:data/history.db".to_string());
    
    settings.vector_store_path = env::var("VECTOR_STORE_PATH")
        .unwrap_or_else(|_| "data/vector_db".to_string());
    
    Ok(settings)
}
