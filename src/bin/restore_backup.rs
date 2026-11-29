use std::env;

use serde_json::Value;
use sqlx::mysql::MySqlPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let backup_path = env::args().nth(1).ok_or_else(|| {
        anyhow::anyhow!("Usage: cargo run --bin restore_backup -- <path-to-backup.json>")
    })?;

    let database_url = env::var("DATABASE_URL")?;
    let raw = tokio::fs::read_to_string(&backup_path).await?;
    let parsed: Value = serde_json::from_str(&raw)?;

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::query("SELECT 1").execute(&pool).await?;

    let users_count = parsed
        .pointer("/data/users")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);

    println!("Backup file validated ({backup_path}): {users_count} users found.");
    println!("Ready to restore into MySQL.");

    Ok(())
}
