pub mod logger;
pub mod crypto;
pub mod hash;
pub mod errors;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum AgentError {
    #[error("Erreur de configuration: {0}")]
    ConfigError(String),
    #[error("Erreur LLM: {0}")]
    LlmError(String),
    #[error("Erreur d'audit: {0}")]
    AuditError(String),
    #[error("Erreur d'exécution: {0}")]
    ExecutionError(String),
    #[error("Clé API manquante")]
    MissingApiKey,
}
