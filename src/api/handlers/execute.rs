use axum::{extract::State, Json};
use crate::agent::orchestrator::Orchestrator;
use super::super::models::{ExecuteRequest, ChatResponse};

pub async fn execute_handler(
    State(orchestrator): State<Orchestrator>,
    Json(request): Json<ExecuteRequest>,
) -> Json<ChatResponse> {
    tracing::info!("⚡ Requête exécution");
    
    let result = orchestrator.process_user_request(
        &format!("Exécute ce code:\n{}", request.code),
        None,
        Some(&request.language),
        Some("execute_only"),
    ).await;
    
    match result {
        Ok(response) => Json(ChatResponse {
            success: true,
            code: None,
            audit_report: None,
            execution_output: response.execution_output,
            error: None,
        }),
        Err(e) => Json(ChatResponse {
            success: false,
            code: None,
            audit_report: None,
            execution_output: None,
            error: Some(e.to_string()),
        }),
    }
}