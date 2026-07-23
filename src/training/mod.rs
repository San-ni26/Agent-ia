//! Système d'entraînement local

mod dataset;
mod trainer;

pub use dataset::Dataset;
pub use trainer::Trainer;

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingExample {
    pub prompt: String,
    pub completion: String,
    pub tags: Vec<String>,
}

pub struct TrainingConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub learning_rate: f64,
    pub model_path: PathBuf,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            epochs: 3,
            batch_size: 4,
            learning_rate: 0.001,
            model_path: PathBuf::from("data/models/fine_tuned"),
        }
    }
}