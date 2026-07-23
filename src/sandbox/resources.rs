//! Gestion des ressources CPU/RAM pour le sandbox

pub struct ResourceLimits {
    pub memory_mb: u64,
    pub cpu_quota: f32,
    pub timeout_secs: u64,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            memory_mb: 512,
            cpu_quota: 0.5,
            timeout_secs: 5,
        }
    }
}
