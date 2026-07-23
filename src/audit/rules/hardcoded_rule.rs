use crate::api::models::{Issue, Severity};

pub struct HardcodedRule;

impl HardcodedRule {
    pub fn check(code: &str) -> Vec<Issue> {
        let mut issues = vec![];
        let patterns = ["password", "secret", "api_key", "token"];
        for pattern in patterns {
            if code.to_lowercase().contains(pattern) {
                issues.push(Issue {
                    level: Severity::Critical,
                    message: format!("Secret potentiel: '{}'", pattern),
                    line: None,
                    suggestion: Some("Utilisez des variables d'environnement".to_string()),
                });
                break;
            }
        }
        issues
    }
}