use std::process::{Command};
use std::time::Instant;
use crate::sandbox::traits::{Executor, ExecutionResult};
use std::future::Future;
use std::pin::Pin;

pub struct NativeExecutor;

impl NativeExecutor {
    pub fn new() -> Self {
        Self
    }
}

impl Executor for NativeExecutor {
    fn execute(&self, code: &str, _timeout_secs: u64) -> Pin<Box<dyn Future<Output = Result<ExecutionResult, Box<dyn std::error::Error>>> + Send>> {
        let code = code.to_string();
        Box::pin(async move {
            let start = Instant::now();
            
            let temp_dir = tempfile::tempdir()?;
            let file_path = temp_dir.path().join("main.rs");
            std::fs::write(&file_path, &code)?;
            
            let compile_output = Command::new("rustc")
                .arg("-o")
                .arg(temp_dir.path().join("output"))
                .arg(&file_path)
                .output()?;
            
            if !compile_output.status.success() {
                return Ok(ExecutionResult {
                    stdout: String::from_utf8_lossy(&compile_output.stdout).to_string(),
                    stderr: String::from_utf8_lossy(&compile_output.stderr).to_string(),
                    exit_code: compile_output.status.code().unwrap_or(-1),
                    duration_ms: start.elapsed().as_millis() as u64,
                });
            }
            
            let output = Command::new(temp_dir.path().join("output"))
                .output()?;
            
            let duration = start.elapsed().as_millis() as u64;
            
            Ok(ExecutionResult {
                stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                exit_code: output.status.code().unwrap_or(-1),
                duration_ms: duration,
            })
        })
    }
}