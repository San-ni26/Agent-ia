use std::future::Future;
use std::pin::Pin;

pub trait Executor: Send + Sync {
    fn execute(&self, code: &str, timeout_secs: u64) -> Pin<Box<dyn Future<Output = Result<ExecutionResult, Box<dyn std::error::Error>>> + Send>>;
}

pub struct ExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration_ms: u64,
}