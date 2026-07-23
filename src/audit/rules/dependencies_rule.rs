use crate::api::models::{Issue, Severity};

pub struct DependenciesRule;

impl DependenciesRule {
    pub fn check(code: &str) -> Vec<Issue> {
        let mut issues = vec![];
        // Vérifier les dépendances dangereuses
        let dangerous = ["unsafe", "unmaintained"];
        for dep in dangerous {
            if code.contains(dep) {
                issues.push(Issue {
                    level: Severity::Medium,
                    message: format!("Dépendance potentielle: '{}'", dep),
                    line: None,
                    suggestion: Some("Vérifiez la sécurité de cette dépendance".to_string()),
                });
            }
        }
        issues
    }
}