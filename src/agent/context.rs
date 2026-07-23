//! Gestion du contexte de l'agent

pub struct Context {
    pub current_file: Option<String>,
    pub language: String,
}

impl Context {
    pub fn new() -> Self {
        Self {
            current_file: None,
            language: "rust".to_string(),
        }
    }
 }