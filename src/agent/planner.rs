//! Module de planification pour l'agent
//! Interface avec le LLM

#[derive(Debug, Clone)]
pub enum AgentIntent {
    Full,
    AuditOnly,
    ExecuteOnly,
    GenerateOnly,
}

impl AgentIntent {
    pub fn as_str(&self) -> &'static str {
        match self {
            AgentIntent::Full => "full",
            AgentIntent::AuditOnly => "audit_only",
            AgentIntent::ExecuteOnly => "execute_only",
            AgentIntent::GenerateOnly => "generate_only",
        }
    }

    pub fn allows_audit(&self) -> bool {
        matches!(self, AgentIntent::Full | AgentIntent::AuditOnly)
    }

    pub fn allows_execute(&self) -> bool {
        matches!(self, AgentIntent::Full | AgentIntent::ExecuteOnly)
    }

    pub fn allows_generate(&self) -> bool {
        matches!(self, AgentIntent::Full | AgentIntent::GenerateOnly)
    }
}

pub struct Planner;

impl Planner {
    pub fn new() -> Self {
        Self
    }

    pub fn plan(query: &str, mode: Option<&str>) -> AgentIntent {
        if let Some(mode) = mode {
            return match mode.to_lowercase().as_str() {
                "audit_only" => AgentIntent::AuditOnly,
                "execute_only" => AgentIntent::ExecuteOnly,
                "generate_only" => AgentIntent::GenerateOnly,
                _ => AgentIntent::Full,
            };
        }

        let query_lower = query.to_lowercase();
        if query_lower.contains("audite")
            || query_lower.contains("audit")
            || query_lower.contains("vuln")
            || query_lower.contains("sécurité")
            || query_lower.contains("secure")
        {
            return AgentIntent::AuditOnly;
        }

        if query_lower.contains("exécute")
            || query_lower.contains("execute")
            || query_lower.contains("compile")
            || query_lower.contains("run")
            || query_lower.contains("test")
        {
            return AgentIntent::ExecuteOnly;
        }

        if query_lower.contains("code") || query_lower.contains("fonction") || query_lower.contains("implé") {
            return AgentIntent::GenerateOnly;
        }

        AgentIntent::Full
    }
}
