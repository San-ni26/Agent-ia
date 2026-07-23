//! Formatteur de rapports d'audit

use crate::api::models::AuditReport;

pub struct ReportFormatter;

impl ReportFormatter {
    pub fn to_json(report: &AuditReport) -> String {
        serde_json::to_string_pretty(report).unwrap()
    }
    
    pub fn to_text(report: &AuditReport) -> String {
        let mut output = String::from("=== RAPPORT D'AUDIT ===\n");
        output.push_str(&format!("Severité: {:?}\n", report.severity));
        output.push_str(&format!("Résumé: {}\n", report.summary));
        output.push_str("\nDétails:\n");
        for (i, issue) in report.issues.iter().enumerate() {
            output.push_str(&format!("  {}. [{:?}] {}\n", i+1, issue.level, issue.message));
            if let Some(suggestion) = &issue.suggestion {
                output.push_str(&format!("     Suggestion: {}\n", suggestion));
            }
        }
        output
    }
}