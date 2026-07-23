use std::collections::VecDeque;
use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub timestamp: String,
    pub role: String,
    pub content: String,
    pub metadata: serde_json::Value,
}

impl MemoryEntry {
    pub fn new(role: &str, content: &str, metadata: serde_json::Value) -> Self {
        Self {
            timestamp: Utc::now().to_rfc3339(),
            role: role.to_string(),
            content: content.to_string(),
            metadata,
        }
    }
}

pub struct AgentMemory {
    short_term: VecDeque<MemoryEntry>,
    max_entries: usize,
}

impl AgentMemory {
    pub fn new() -> Self {
        Self {
            short_term: VecDeque::with_capacity(20),
            max_entries: 20,
        }
    }
    
    pub fn add(&mut self, role: &str, content: &str, metadata: serde_json::Value) {
        let entry = MemoryEntry {
            timestamp: Utc::now().to_rfc3339(),
            role: role.to_string(),
            content: content.to_string(),
            metadata,
        };
        
        if self.short_term.len() >= self.max_entries {
            self.short_term.pop_front();
        }
        self.short_term.push_back(entry);
    }
    
    pub fn get_history(&self) -> Vec<MemoryEntry> {
        self.short_term.iter().cloned().collect()
    }
    
    pub fn clear(&mut self) {
        self.short_term.clear();
    }
    
    pub fn len(&self) -> usize {
        self.short_term.len()
    }
}
