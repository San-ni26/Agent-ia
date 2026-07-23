use axum::{extract::State, Json};
use crate::agent::orchestrator::Orchestrator;
use super::super::models::{ChatRequest, ChatResponse};

pub async fn chat_handler(
    State(orchestrator): State<Orchestrator>,
    Json(request): Json<ChatRequest>,
) -> Json<ChatResponse> {
    tracing::info!("📩 Requête chat: {}", request.query);
    
    let result = orchestrator.process_user_request(
        &request.query,
        request.file_context.as_deref(),
        Some(&request.language),
        Some(&request.mode),
    ).await;
    
    match result {
        Ok(response) => Json(ChatResponse {
            success: true,
            code: response.code,
            audit_report: response.audit_report,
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