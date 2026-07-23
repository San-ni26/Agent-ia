use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    // Serveur
    pub port: u16,
    pub log_level: String,
    
    // LLM
    pub llm_provider: String,
    pub llm_api_key: Option<String>,
    pub llm_model: String,
    pub llm_api_url: Option<String>,
    
    // Sandbox
    pub use_docker: bool,
    pub sandbox_timeout_secs: u64,
    pub sandbox_memory_mb: u64,
    pub sandbox_cpu_quota: f32,
    
    // Storage
    pub database_url: String,
    pub vector_store_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: 8080,
            log_level: "info".to_string(),
            llm_provider: "openai".to_string(),
            llm_api_key: None,
            llm_model: "gpt-4-turbo".to_string(),
            llm_api_url: None,
            use_docker: false,
            sandbox_timeout_secs: 5,
            sandbox_memory_mb: 512,
            sandbox_cpu_quota: 0.5,
            database_url: "sqlite:data/history.db".to_string(),
            vector_store_path: "data/vector_db".to_string(),
        }
    }
}
