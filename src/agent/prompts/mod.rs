//! Templates de prompts pour l'agent
//! Chargés depuis le dossier prompts/

pub fn load_prompt(name: &str) -> String {
    let path = format!("src/agent/prompts/{}.txt", name);
    std::fs::read_to_string(&path).unwrap_or_else(|_| {
        format!("Prompt '{}' non trouvé", name)
    })
}