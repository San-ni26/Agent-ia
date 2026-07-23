//! Exécution via Docker (optionnel)

use crate::sandbox::traits::{Executor, ExecutionResult};
use std::future::Future;
use std::pin::Pin;

pub struct DockerExecutor;

impl DockerExecutor {
    pub fn new() -> Self {
        Self
    }
}

impl Executor for DockerExecutor {
    fn execute(&self, code: &str, _timeout_secs: u64) -> Pin<Box<dyn Future<Output = Result<ExecutionResult, Box<dyn std::error::Error>>> + Send>> {
        let code = code.to_string();
        Box::pin(async move {
            Ok(ExecutionResult {
                stdout: format!("[Docker] Code exécuté:\n{}", code),
                stderr: String::new(),
                exit_code: 0,
                duration_ms: 0,
            })
        })
    }
}