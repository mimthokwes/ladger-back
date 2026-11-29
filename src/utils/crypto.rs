use std::path::Path;

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use anyhow::Context;
use rand::RngCore;
use sha2::{Digest, Sha256};
use tokio::fs;

const MAGIC_HEADER: &[u8] = b"LADGER_ENC_V1"; // 13 bytes
const IV_LENGTH: usize = 12;
const TAG_LENGTH: usize = 16;
const FALLBACK_SECRET: &str = "ladger_master_encryption_vault_key_2026";

pub fn derive_master_key(storage_encryption_key: Option<&str>, jwt_secret: Option<&str>) -> [u8; 32] {
    let secret = storage_encryption_key
        .filter(|s| !s.is_empty())
        .or_else(|| jwt_secret.filter(|s| !s.is_empty()))
        .unwrap_or(FALLBACK_SECRET);

    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.finalize().into()
}

pub async fn encrypt_file_in_place(file_path: &Path, master_key: &[u8; 32]) -> anyhow::Result<()> {
    let file_bytes = fs::read(file_path)
        .await
        .with_context(|| format!("Failed to read file for encryption: {}", file_path.display()))?;

    if file_bytes.len() > MAGIC_HEADER.len() && &file_bytes[..MAGIC_HEADER.len()] == MAGIC_HEADER {
        return Ok(());
    }

    let mut iv = [0u8; IV_LENGTH];
    rand::thread_rng().fill_bytes(&mut iv);

    let cipher = Aes256Gcm::new_from_slice(master_key).expect("32-byte AES-256 key");
    let nonce = Nonce::from_slice(&iv);

    // aes-gcm appends the 16-byte auth tag at the end of ciphertext
    let encrypted = cipher
        .encrypt(nonce, file_bytes.as_slice())
        .map_err(|e| anyhow::anyhow!("AES-256-GCM encryption failed: {e}"))?;

    let split_idx = encrypted.len() - TAG_LENGTH;
    let (ciphertext, auth_tag) = encrypted.split_at(split_idx);

    // Format must match Node.js crypto.util.ts:
    // [MAGIC_HEADER (13B)] + [IV (12B)] + [AUTH_TAG (16B)] + [CIPHERTEXT]
    let mut output = Vec::with_capacity(MAGIC_HEADER.len() + IV_LENGTH + TAG_LENGTH + ciphertext.len());
    output.extend_from_slice(MAGIC_HEADER);
    output.extend_from_slice(&iv);
    output.extend_from_slice(auth_tag);
    output.extend_from_slice(ciphertext);

    fs::write(file_path, output)
        .await
        .with_context(|| format!("Failed to write encrypted file: {}", file_path.display()))?;

    Ok(())
}

pub async fn read_decrypted_file(file_path: &Path, master_key: &[u8; 32]) -> anyhow::Result<Vec<u8>> {
    let file_bytes = fs::read(file_path)
        .await
        .with_context(|| format!("Failed to read file for decryption: {}", file_path.display()))?;

    let min_len = MAGIC_HEADER.len() + IV_LENGTH + TAG_LENGTH;
    if file_bytes.len() <= min_len || &file_bytes[..MAGIC_HEADER.len()] != MAGIC_HEADER {
        // Legacy unencrypted file
        return Ok(file_bytes);
    }

    let mut offset = MAGIC_HEADER.len();
    let iv = &file_bytes[offset..offset + IV_LENGTH];
    offset += IV_LENGTH;

    let auth_tag = &file_bytes[offset..offset + TAG_LENGTH];
    offset += TAG_LENGTH;

    let ciphertext = &file_bytes[offset..];

    let mut combined = Vec::with_capacity(ciphertext.len() + TAG_LENGTH);
    combined.extend_from_slice(ciphertext);
    combined.extend_from_slice(auth_tag);

    let cipher = Aes256Gcm::new_from_slice(master_key).expect("32-byte AES-256 key");
    let nonce = Nonce::from_slice(iv);

    let decrypted = cipher
        .decrypt(nonce, combined.as_slice())
        .map_err(|e| anyhow::anyhow!("AES-256-GCM decryption failed: {e}"))?;

    Ok(decrypted)
}
