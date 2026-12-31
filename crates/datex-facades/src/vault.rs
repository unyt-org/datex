use alloc::string::String;
use alloc::vec::Vec;

/// This trait represents a persistent data storage which can be used to store
/// raw bytes with an associated key for a specific endpoint. It is used to
/// store small data that needs to be persisted across multiple executions, like
/// endpoint keys.
pub trait Vault {
    /// Create a new instance of the vault with a location.
    /// The location string can be interpreted by the implementation as needed,
    /// e.g., as a file path or a web storage type.
    fn new(location: &str) -> Self;

    /// Store raw bytes in the vault for a specific endpoint and key.
    fn store(&self, endpoint: &str, key: &str, data: &str);
    /// Retrieve raw bytes from the vault for a specific endpoint and key.
    fn get(&self, endpoint: &str, key: &str) -> Option<String>;
    /// Delete raw bytes from the vault for a specific endpoint and key.
    fn delete(&self, endpoint: &str, key: &str);
}

// Some structure to hold seeds for ML-KEM and ML-DSA
#[derive(Debug, Clone, PartialEq)]
pub struct PqcVault {
    pub dsa_seed: Vec<u8>,
    pub kem_seed: Vec<u8>,
}

impl PqcVault {
    pub fn new_empty() -> Self {
        PqcVault {
            dsa_seed: Vec::from([0u8; 32]),
            kem_seed: Vec::from([0u8; 64]),
        }
    }

    pub fn is_empty(&self) -> bool {
        let y = self.dsa_seed.eq(&Vec::from([0u8; 32]));
        let z = self.kem_seed.eq(&Vec::from([0u8; 64]));
        y && z
    }

    pub fn set_pqc_seeds(&mut self, dsa_seed: Vec<u8>, kem_seed: Vec<u8>) {
        self.dsa_seed = dsa_seed;
        self.kem_seed = kem_seed;
    }
}
