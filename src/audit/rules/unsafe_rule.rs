use crate::api::models::{Issue, Severity};

pub struct UnsafeRule;

impl UnsafeRule {
    pub fn check(code: &str) -> Vec<Issue> {
        let mut issues = vec![];
        if code.contains("unsafe") {
            issues.push(Issue {
                level: Severity::High,
                message: "Bloc 'unsafe' détecté".to_string(),
                line: None,
                suggestion: Some("Utilisez safe Rust ou justifiez l'usage".to_string()),
            });
        }
        issues
    }
}