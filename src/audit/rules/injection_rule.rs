use crate::api::models::{Issue, Severity};

pub struct InjectionRule;

impl InjectionRule {
    pub fn check(code: &str) -> Vec<Issue> {
        let mut issues = vec![];
        if code.contains("std::process::Command") {
            issues.push(Issue {
                level: Severity::Medium,
                message: "Appel système détecté".to_string(),
                line: None,
                suggestion: Some("Vérifiez les arguments injectés".to_string()),
            });
        }
        issues
    }
}