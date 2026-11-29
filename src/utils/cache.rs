use std::future::Future;

use redis::{AsyncCommands, aio::ConnectionManager};
use serde::{Serialize, de::DeserializeOwned};

use crate::error::AppError;

pub async fn get_or_set_cache<T, F, Fut>(
    redis: &mut ConnectionManager,
    key: &str,
    ttl_seconds: u64,
    fetcher: F,
) -> Result<T, AppError>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, AppError>>,
{
    if let Ok(Some(cached)) = redis.get::<_, Option<String>>(key).await
        && let Ok(parsed) = serde_json::from_str::<T>(&cached)
    {
        return Ok(parsed);
    }

    let fresh = fetcher().await?;

    if let Ok(serialized) = serde_json::to_string(&fresh) {
        let _: Result<(), _> = redis.set_ex(key, serialized, ttl_seconds).await;
    }

    Ok(fresh)
}
