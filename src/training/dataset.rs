use std::fs;
use std::path::PathBuf;
use serde_json;
use super::TrainingExample;

#[derive(Clone)]
pub struct Dataset {
    pub examples: Vec<TrainingExample>,
}

impl Dataset {
    pub fn from_file(path: &PathBuf) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let content = fs::read_to_string(path)?;
        let examples: Vec<TrainingExample> = serde_json::from_str(&content)?;
        Ok(Self { examples })
    }
    
    pub fn from_conversations(conversations: &[TrainingExample]) -> Self {
        Self {
            examples: conversations.to_vec(),
        }
    }
    
    pub fn augment(&self) -> Self {
        let mut augmented = self.examples.clone();
        for ex in &self.examples {
            augmented.push(TrainingExample {
                prompt: format!("Dans le contexte de programmation sécurisée, {}", ex.prompt),
                completion: ex.completion.clone(),
                tags: ex.tags.clone(),
            });
        }
        Self { examples: augmented }
    }
    
    pub fn save(&self, path: &PathBuf) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let json = serde_json::to_string_pretty(&self.examples)?;
        fs::write(path, json)?;
        Ok(())
    }
}