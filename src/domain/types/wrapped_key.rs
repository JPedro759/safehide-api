use crate::domain::models::encrypted_file::{NONCE_LEN, WRAPPED_DEK_LEN};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedKey {
    ciphertext: [u8; WRAPPED_DEK_LEN],
    nonce: [u8; NONCE_LEN],
    master_key_version: u32,
}

impl WrappedKey {
    pub fn new(ciphertext: [u8; WRAPPED_DEK_LEN], nonce: [u8; NONCE_LEN], master_key_version: u32) -> Self {
        Self { ciphertext, nonce, master_key_version }
    }
    pub fn ciphertext(&self) -> &[u8; WRAPPED_DEK_LEN] { &self.ciphertext }
    pub fn nonce(&self) -> &[u8; NONCE_LEN] { &self.nonce }
    pub fn master_key_version(&self) -> u32 { self.master_key_version }
}