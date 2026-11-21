use uuid::Uuid;
use crate::domain::models::encrypted_file::NONCE_LEN;

pub struct Thumbnail {
    id: Uuid,
    file_id: Uuid,
    blob_ref: String,
    nonce: [u8; NONCE_LEN],
    width: u32,
    height: u32,
    ciphertext_size: Option<u64>,
}