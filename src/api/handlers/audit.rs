use axum::{extract::State, Json};
use crate::agent::orchestrator::Orchestrator;
use super::super::models::{AuditRequest, ChatResponse};

pub async fn audit_handler(
    State(orchestrator): State<Orchestrator>,
    Json(request): Json<AuditRequest>,
) -> Json<ChatResponse> {
    tracing::info!("🔍 Requête audit");
    
    let result = orchestrator.process_user_request(
        &format!("Audite ce code:\n{}", request.code),
        None,
        Some(&request.language),
        Some("audit_only"),
    ).await;
    
    match result {
        Ok(response) => Json(ChatResponse {
            success: true,
            code: None,
            audit_report: response.audit_report,
            execution_output: None,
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