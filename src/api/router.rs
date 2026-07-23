use axum::{
    routing::{post, get},
    Router,
};
use crate::agent::orchestrator::Orchestrator;
use super::handlers::*;

pub fn create(orchestrator: Orchestrator) -> Router {
    Router::new()
        .route("/", get(root_handler))
        .route("/api/v1/chat", post(chat_handler))
        .route("/api/v1/audit", post(audit_handler))
        .route("/api/v1/execute", post(execute_handler))
        .route("/api/v1/memory", get(memory_handler))
        .route("/api/v1/memory/clear", post(clear_memory_handler))
        .route("/api/v1/train", post(train_handler))
        .route("/health", get(health_handler))
        .route("/docs", get(docs_handler))
        .with_state(orchestrator)
}

async fn root_handler() -> &'static str {
    "🚀 Agent Core API - v0.1.0\n\n📖 Documentation: /docs\n❤️ Health: /health\n🧠 Train: /api/v1/train"
}