use redis::aio::ConnectionManager;

pub async fn connect_redis(redis_url: &str) -> anyhow::Result<ConnectionManager> {
    let client = redis::Client::open(redis_url)?;
    let mut manager = ConnectionManager::new(client).await?;
    let pong: String = redis::cmd("PING").query_async(&mut manager).await?;
    tracing::info!("Redis connected (PING -> {pong})");
    Ok(manager)
}
