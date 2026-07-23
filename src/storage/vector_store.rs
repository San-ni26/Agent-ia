//! Base vectorielle pour la mémoire longue (simplifiée)

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

#[derive(Clone)]
pub struct VectorStore {
    path: PathBuf,
}

impl VectorStore {
    pub fn new(path: &str) -> Self {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = OpenOptions::new().create(true).append(true).open(&path);
        Self { path }
    }
    
    pub fn add(&self, text: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        writeln!(file, "{}", text)?;
        Ok(())
    }

    pub fn search(&self, query: &str) -> Vec<String> {
        tracing::debug!("Recherche vectorielle: {}", query);
        let file = OpenOptions::new().read(true).open(&self.path);
        if let Ok(file) = file {
            let reader = BufReader::new(file);
            let lower_query = query.to_lowercase();
            let mut matches = vec![];
            for line in reader.lines().filter_map(Result::ok) {
                if line.to_lowercase().contains(&lower_query) {
                    matches.push(line);
                    if matches.len() >= 5 {
                        break;
                    }
                }
            }
            if !matches.is_empty() {
                return matches;
            }
        }
        vec![]
    }

    pub fn list(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let file = OpenOptions::new().read(true).open(&self.path)?;
        let reader = BufReader::new(file);
        Ok(reader.lines().filter_map(Result::ok).collect())
    }

    pub fn clear(&self) -> Result<(), Box<dyn std::error::Error>> {
        fs::write(&self.path, "")?;
        Ok(())
    }
}
