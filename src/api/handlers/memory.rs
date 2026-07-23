use axum::{extract::State, Json, http::StatusCode};
use crate::agent::orchestrator::Orchestrator;
use serde_json::json;

pub async fn memory_handler(
    State(orchestrator): State<Orchestrator>,
) -> Json<serde_json::Value> {
    match orchestrator.get_memory(None) {
        Ok(entries) => Json(json!({
            "entries": entries,
            "count": entries.len(),
        })),
        Err(err) => Json(json!({
            "entries": [],
            "count": 0,
            "error": err.to_string(),
        })),
    }
}

pub async fn clear_memory_handler(
    State(orchestrator): State<Orchestrator>,
) -> (StatusCode, Json<serde_json::Value>) {
    match orchestrator.clear_memory() {
        Ok(_) => (StatusCode::OK, Json(json!({
            "status": "ok",
            "message": "Mémoire effacée"
        }))),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
            "status": "error",
            "message": err.to_string()
        }))),
    }
}
