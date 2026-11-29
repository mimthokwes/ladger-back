use sqlx::{MySqlPool, mysql::MySqlPoolOptions};

pub async fn connect_db(database_url: &str) -> anyhow::Result<MySqlPool> {
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    let (ok,): (i32,) = sqlx::query_as("SELECT 1").fetch_one(&pool).await?;
    tracing::info!("Database connected (MySQL ping OK: {ok})");
    Ok(pool)
}
