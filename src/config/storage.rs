use std::path::PathBuf;

pub const MAX_FILE_SIZE_BYTES: usize = 10 * 1024 * 1024; // 10MB

pub const ALLOWED_MIME_TYPES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "application/pdf",
    "application/msword",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.ms-excel",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
];

pub fn storage_base_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join("Data")
}

pub fn documents_dir() -> PathBuf {
    storage_base_dir().join("documents")
}
