use axum::{extract::State, Json, http::StatusCode};
use crate::agent::orchestrator::Orchestrator;
use crate::training::{Dataset, Trainer, TrainingConfig, TrainingExample};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct TrainRequest {
    pub examples: Vec<TrainingExample>,
    pub epochs: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct TrainResponse {
    pub success: bool,
    pub message: String,
    pub examples_processed: usize,
}

pub async fn train_handler(
    State(orchestrator): State<Orchestrator>,
    Json(request): Json<TrainRequest>,
) -> (StatusCode, Json<TrainResponse>) {
    tracing::info!("🧠 Requête d'entraînement: {} exemples", request.examples.len());
    
    let dataset = Dataset::from_conversations(&request.examples);
    let augmented = dataset.augment();
    let examples_processed = augmented.examples.len();
    let training_dataset = augmented.clone();
    
    let mut config = TrainingConfig::default();
    if let Some(epochs) = request.epochs {
        config.epochs = epochs;
    }
    
    let orchestrator_clone = orchestrator.clone();
    tokio::spawn(async move {
        match Trainer::new(config).await {
            Ok(trainer) => {
                if let Err(e) = trainer.train(&training_dataset).await {
                    tracing::error!("❌ Erreur d'entraînement: {}", e);
                    return;
                }

                let examples_text: Vec<String> = training_dataset.examples.iter()
                    .map(|ex| format!("PROMPT: {}\nCOMPLETION: {}", ex.prompt, ex.completion))
                    .collect();

                if let Err(e) = orchestrator_clone.fine_tune(examples_text).await {
                    tracing::error!("❌ Erreur fine-tuning local: {}", e);
                } else {
                    tracing::info!("✅ Fine-tuning local appliqué au LLM interne");
                }
            }
            Err(e) => tracing::error!("❌ Erreur de création du trainer: {}", e),
        }
    });
    
    (StatusCode::ACCEPTED, Json(TrainResponse {
        success: true,
        message: "Entraînement démarré en arrière-plan".to_string(),
        examples_processed,
    }))
}