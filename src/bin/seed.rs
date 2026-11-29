use std::env;

use sqlx::mysql::MySqlPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")?;
    let admin_email = env::var("ADMIN_SEED_EMAIL").map_err(|_| {
        anyhow::anyhow!("ADMIN_SEED_EMAIL wajib di-set di environment sebelum menjalankan seeder.")
    })?;
    let admin_password = env::var("ADMIN_SEED_PASSWORD").map_err(|_| {
        anyhow::anyhow!("ADMIN_SEED_PASSWORD wajib di-set di environment sebelum menjalankan seeder.")
    })?;
    let admin_name = env::var("ADMIN_SEED_NAME").unwrap_or_else(|_| "Admin".to_string());

    if admin_password.len() < 8 {
        anyhow::bail!("ADMIN_SEED_PASSWORD minimal 8 karakter.");
    }

    let password_hash = bcrypt::hash(&admin_password, 12)?;
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    let existing: Option<(i32,)> = sqlx::query_as("SELECT id FROM users WHERE email = ? LIMIT 1")
        .bind(&admin_email)
        .fetch_optional(&pool)
        .await?;

    if let Some((id,)) = existing {
        sqlx::query("UPDATE users SET name = ?, password_hash = ?, role = 'admin' WHERE id = ?")
            .bind(&admin_name)
            .bind(&password_hash)
            .bind(id)
            .execute(&pool)
            .await?;
        println!("Admin user updated: {admin_email} (id={id})");
    } else {
        let res = sqlx::query(
            "INSERT INTO users (name, email, password_hash, role) VALUES (?, ?, ?, 'admin')",
        )
        .bind(&admin_name)
        .bind(&admin_email)
        .bind(&password_hash)
        .execute(&pool)
        .await?;
        println!(
            "Admin user seeded: {admin_email} (id={})",
            res.last_insert_id()
        );
    }

    Ok(())
}
