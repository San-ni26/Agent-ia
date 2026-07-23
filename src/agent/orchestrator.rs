use crate::api::models::AuditReport;
use crate::agent::llm_local::LocalLLM;
use crate::agent::planner::Planner;
use crate::audit::static_analyzer;
use crate::config::Settings;
use crate::sandbox::docker::DockerExecutor;
use crate::sandbox::native::NativeExecutor;
use crate::sandbox::traits::Executor;
use crate::storage::history::HistoryStore;
use crate::storage::vector_store::VectorStore;
use std::sync::Arc;

pub struct Orchestrator {
    executor: Arc<Box<dyn Executor + Send + Sync>>,
    llm: LocalLLM,
    history: HistoryStore,
    memory: VectorStore,
}

impl Orchestrator {
    pub async fn new(
        config: &Settings,
        history: HistoryStore,
        memory: VectorStore,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let executor: Box<dyn Executor + Send + Sync> = if config.use_docker {
            Box::new(DockerExecutor::new())
        } else {
            Box::new(NativeExecutor::new())
        };

        let llm = LocalLLM::new(config.llm_api_key.clone(), config.llm_model.clone()).await?;

        Ok(Self {
            executor: Arc::new(executor),
            llm,
            history,
            memory,
        })
    }

    pub async fn fine_tune(&self, examples: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        self.llm.fine_tune(&examples).await
    }

    pub fn get_memory(&self, query: Option<&str>) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        match query {
            Some(q) => Ok(self.memory.search(q)),
            None => self.memory.list(),
        }
    }

    pub fn clear_memory(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.memory.clear()
    }

    pub async fn process_user_request(
        &self,
        query: &str,
        _file_context: Option<&str>,
        language: Option<&str>,
        mode: Option<&str>,
    ) -> Result<AgentResponse, Box<dyn std::error::Error>> {
        let _lang = language.unwrap_or("rust");
        let intent = Planner::plan(query, mode);
        let mode = mode.unwrap_or("full");

        tracing::info!("🔧 Traitement: query='{}', mode='{}'", query, mode);
        self.history.save(&format!("[user] {}", query))?;
        let _ = self.memory.add(query);

        let code_clean = if intent.allows_generate() {
            let code = self.llm.generate(query).await?;
            self.extract_code(&code)
        } else {
            self.extract_code_from_prompt(query)
        };

        let audit_report = if intent.allows_audit() && mode != "execute_only" {
            Some(static_analyzer::analyze(&code_clean)?)
        } else {
            None
        };

        let execution_output = if intent.allows_execute() || mode == "execute_only" {
            let result = self.executor.execute(&code_clean, 5).await?;
            Some(result.stdout)
        } else {
            None
        };

        self.history.save(&format!("[agent] code={} audit={:?} exec={:?}", code_clean, audit_report, execution_output))?;

        Ok(AgentResponse {
            code: Some(code_clean),
            audit_report,
            execution_output,
        })
    }

    fn generate_mock_code(&self, query: &str) -> String {
        format!(
            "// Code généré pour: {}\n// Mode: Démonstration (sans API key)\nfn main() {{\n    println!(\"Bonjour depuis l'agent IA !\");\n    // TODO: Implémenter la logique\n}}\n",
            query
        )
    }

    fn extract_code(&self, text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let mut in_code_block = false;
        let mut code_lines = Vec::new();

        for line in lines {
            if line.trim().starts_with("```") {
                in_code_block = !in_code_block;
                continue;
            }
            if in_code_block || !line.trim().is_empty() {
                code_lines.push(line);
            }
        }

        if code_lines.is_empty() {
            text.to_string()
        } else {
            code_lines.join("\n")
        }
    }

    fn extract_code_from_prompt(&self, prompt: &str) -> String {
        let lines: Vec<&str> = prompt.lines().collect();
        let mut code_lines = Vec::new();

        for line in lines {
            if line.trim().starts_with("Exécute ce code:") || line.trim().starts_with("Execute ce code:") {
                continue;
            }
            code_lines.push(line);
        }

        code_lines.join("\n")
    }
}

// Implémenter Clone manuellement
impl Clone for Orchestrator {
    fn clone(&self) -> Self {
        Self {
            executor: Arc::clone(&self.executor),
            llm: self.llm.clone(),
            history: self.history.clone(),
            memory: self.memory.clone(),
        }
    }
}

pub struct AgentResponse {
    pub code: Option<String>,
    pub audit_report: Option<AuditReport>,
    pub execution_output: Option<String>,
}