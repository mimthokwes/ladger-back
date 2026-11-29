use redis::aio::ConnectionManager;
use sqlx::MySqlPool;

use crate::{config::AppConfig, utils::crypto::derive_master_key};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: MySqlPool,
    pub redis: ConnectionManager,
    pub master_key: [u8; 32],
    pub http: reqwest::Client,
    pub started_at: std::time::Instant,
}

impl AppState {
    pub fn new(config: AppConfig, db: MySqlPool, redis: ConnectionManager) -> Self {
        let master_key = derive_master_key(
            config.storage_encryption_key.as_deref(),
            Some(&config.jwt_secret),
        );
        let http = reqwest::Client::builder()
            .user_agent("backend-ledger-rs/0.1")
            .build()
            .expect("Failed to build HTTP client");

        Self {
            config,
            db,
            redis,
            master_key,
            http,
            started_at: std::time::Instant::now(),
        }
    }
}
