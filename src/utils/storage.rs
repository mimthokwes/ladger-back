use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::config::storage::documents_dir;

pub fn build_relative_document_path(user_id: i32, stored_filename: &str) -> PathBuf {
    let year_month = Utc::now().format("%Y-%m").to_string();
    PathBuf::from(user_id.to_string())
        .join(year_month)
        .join(stored_filename)
}

pub fn resolve_absolute_document_path(relative_path: &str) -> PathBuf {
    documents_dir().join(relative_path)
}

pub async fn ensure_dir_exists(dir_path: &Path) -> std::io::Result<()> {
    tokio::fs::create_dir_all(dir_path).await
}
