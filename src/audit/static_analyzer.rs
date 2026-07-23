use crate::api::models::{AuditReport, Severity, Issue};

pub fn analyze(code: &str) -> Result<AuditReport, Box<dyn std::error::Error>> {
    let mut issues = vec![];
    
    if code.contains("unsafe") {
        issues.push(Issue {
            level: Severity::High,
            message: "Bloc 'unsafe' détecté".to_string(),
            line: None,
            suggestion: Some("Utilisez safe Rust ou justifiez l'usage".to_string()),
        });
    }
    
    if code.contains("std::process::Command") {
        issues.push(Issue {
            level: Severity::Medium,
            message: "Appel système détecté".to_string(),
            line: None,
            suggestion: Some("Vérifiez les arguments injectés".to_string()),
        });
    }
    
    let secret_patterns = ["password", "secret", "api_key", "token"];
    for pattern in secret_patterns {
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
    
    let severity = if issues.iter().any(|i| matches!(i.level, Severity::Critical)) {
        Severity::Critical
    } else if issues.iter().any(|i| matches!(i.level, Severity::High)) {
        Severity::High
    } else if issues.is_empty() {
        Severity::Info
    } else {
        Severity::Medium
    };
    
    Ok(AuditReport {
        severity,
        issues: issues.clone(),
        summary: format!("{} problème(s) détecté(s)", issues.len()),
    })
}