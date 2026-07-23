//! Chiffrement des clés API et secrets

pub struct Crypto;

impl Crypto {
    pub fn encrypt(data: &str) -> String {
        // TODO: Implémenter le chiffrement avec age
        data.to_string()
    }
    
    pub fn decrypt(data: &str) -> String {
        data.to_string()
    }
}