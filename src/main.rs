//! Agent Core - Serveur API pour agent IA

mod api;
mod agent;
mod sandbox;
mod audit;
mod storage;
mod config;
mod utils;
mod training;

use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use crate::storage::history::HistoryStore;
use crate::storage::vector_store::VectorStore;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Charger la configuration
    let config = config::loader::load()?;
    
    // 2. Initialiser les logs
    utils::logger::init(&config.log_level)?;
    
    tracing::info!("🚀 Démarrage de Agent Core v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("📋 Configuration chargée: port={}, llm={}", config.port, config.llm_provider);
    
    // 3. Initialiser l'orchestrateur
    let history = HistoryStore::new(&config.database_url);
    let memory = VectorStore::new(&config.vector_store_path);
    let orchestrator = agent::orchestrator::Orchestrator::new(&config, history, memory).await?;
    tracing::info!("🧠 Agent initialisé (mode: {})", 
        if config.llm_api_key.is_none() { "LOCAL" } else { "API" });
    
    // 4. Construire le routeur
    let app = api::router::create(orchestrator)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());
    
    // 5. Lancer le serveur
    let addr = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("🌐 Serveur démarré sur http://{}", addr);
    tracing::info!("📖 Documentation: http://{}/docs", addr);
    tracing::info!("✅ Prêt à recevoir des requêtes !");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}