//! Module LLM local - Version simplifiée

use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct LocalLLM {
    api_key: Option<String>,
    model_name: String,
    training_examples: Arc<Mutex<Vec<String>>>,
}

impl LocalLLM {
    pub async fn new(api_key: Option<String>, model_name: String) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            api_key,
            model_name,
            training_examples: Arc::new(Mutex::new(Vec::new())),
        })
    }
    
    pub async fn generate(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
        if let Some(key) = &self.api_key {
            let client = reqwest::Client::new();
            let response = client
                .post("https://api.openai.com/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", key))
                .json(&serde_json::json!({
                    "model": &self.model_name,
                    "messages": [
                        {"role": "system", "content": "Tu es un agent expert en programmation sécurisée et audit de sécurité."},
                        {"role": "user", "content": prompt}
                    ],
                    "temperature": 0.3,
                }))
                .send()
                .await?;
            
            let json: serde_json::Value = response.json().await?;
            let content = json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("Réponse non disponible")
                .to_string();
            Ok(content)
        } else {
            let examples = self.training_examples.lock().await;
            if examples.is_empty() {
                Ok(format!("// Mode local – réponse simple\n// Requête : {}\nJe suis un agent local prêt à générer du code sécurisé et à auditer la sécurité.", prompt))
            } else {
                let recent: Vec<String> = examples.iter().rev().take(3).cloned().collect();
                let mut response = String::from("// Mode local – basée sur exemples d'entraînement\n");
                for example in recent.iter().rev() {
                    response.push_str(example);
                    response.push_str("\n---\n");
                }
                response.push_str(&format!("// Requête : {}\n", prompt));
                response.push_str("Je génère un code sûr en utilisant la mémoire d'entraînement locale.");
                Ok(response)
            }
        }
    }
    
    pub async fn fine_tune(&self, training_data: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        let mut examples = self.training_examples.lock().await;
        for item in training_data {
            examples.push(item.clone());
        }
        tracing::info!("🧠 Fine-tuning local sur {} exemples", training_data.len());
        Ok(())
    }
}

// Rendre LocalLLM Sendable et Syncable
unsafe impl Send for LocalLLM {}
unsafe impl Sync for LocalLLM {}