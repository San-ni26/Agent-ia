//! Historique des conversations et des entraînements

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

#[derive(Clone)]
pub struct HistoryStore {
    path: PathBuf,
}

impl HistoryStore {
    pub fn new(path: &str) -> Self {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = OpenOptions::new().create(true).append(true).open(&path);
        Self { path }
    }
    
    pub fn save(&self, entry: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        writeln!(file, "{}", entry)?;
        Ok(())
    }

    pub fn load_recent(&self, count: usize) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let file = OpenOptions::new().read(true).open(&self.path)?;
        let reader = BufReader::new(file);
        let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();
        let len = lines.len();
        let start = len.saturating_sub(count);
        Ok(lines[start..].to_vec())
    }

    pub fn clear(&self) -> Result<(), Box<dyn std::error::Error>> {
        fs::write(&self.path, "")?;
        Ok(())
    }
}
