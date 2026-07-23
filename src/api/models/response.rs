use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit_report: Option<AuditReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuditReport {
    pub severity: Severity,
    pub issues: Vec<Issue>,
    pub summary: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Issue {
    pub level: Severity,
    pub message: String,
    pub line: Option<usize>,
    pub suggestion: Option<String>,
}
