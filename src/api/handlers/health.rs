use axum::Json;
use serde_json::json;

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn docs_handler() -> &'static str {
    r#"
╔═══════════════════════════════════════════════════════════╗
║                   📖 API DOCUMENTATION                    ║
╠═══════════════════════════════════════════════════════════╣
║                                                           ║
║  ENDPOINTS:                                               ║
║                                                           ║
║  POST /api/v1/chat     - Conversation avec l'agent       ║
║  POST /api/v1/audit    - Audit de code seulement         ║
║  POST /api/v1/execute  - Exécution de code seulement     ║
║  GET  /api/v1/memory   - Historique de la session        ║
║  POST /api/v1/memory/clear - Effacer la mémoire          ║
║  GET  /health          - Vérification de santé           ║
║  GET  /docs            - Cette documentation             ║
║                                                           ║
║  EXEMPLE:                                                 ║
║  curl -X POST http://localhost:8080/api/v1/chat \         ║
║    -H "Content-Type: application/json" \                  ║
║    -d '{"query":"Écris une fonction Rust qui..."}'        ║
║                                                           ║
╚═══════════════════════════════════════════════════════════╝
"#
}
