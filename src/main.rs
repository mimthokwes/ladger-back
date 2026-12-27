mod config;
mod db;
mod error;
mod jobs;
mod middlewares;
mod modules;
mod state;
mod utils;

use axum::{Json, Router, middleware, routing::get};
use chrono::Local;
use http::{
    HeaderValue, Method,
    header::{AUTHORIZATION, CONTENT_TYPE, COOKIE},
};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{
    EnvFilter,
    fmt::{format::Writer, time::FormatTime},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::{
    config::{AppConfig, db::connect_db, redis::connect_redis},
    state::AppState,
};

struct LocalClock;

impl FormatTime for LocalClock {
    fn format_time(&self, w: &mut Writer<'_>) -> std::fmt::Result {
        write!(w, "{}", Local::now().format("%H:%M:%S"))
    }
}

async fn root_health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "backend-ledger-rs"
    }))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "backend_ledger_rs=info,tokio_cron_scheduler=warn,sqlx=warn".into());

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .compact()
                .with_target(false)
                .with_timer(LocalClock),
        )
        .init();

    let config = AppConfig::from_env()?;
    let port = config.port;

    let db_pool = connect_db(&config.database_url).await?;
    sqlx::migrate!("./migrations").run(&db_pool).await?;
    tracing::info!("Database migrations applied");
    let redis_conn = connect_redis(&config.redis_url).await?;
    tracing::info!("All dependencies ready: MySQL + Redis");

    let origin = HeaderValue::from_str(&config.client_url)
        .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:3000"));

    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION, COOKIE]);

    let state = AppState::new(config, db_pool.clone(), redis_conn);

    if let Err(err) = jobs::wealth_snapshot::schedule_wealth_snapshot_job(db_pool).await {
        tracing::warn!("Failed to start wealth snapshot cron scheduler: {err:?}");
    }
    jobs::price_alert_watcher::spawn_price_alert_watcher(state.clone());

    let app = Router::new()
        .route("/api/ping", get(root_health))
        .nest("/api/auth", modules::auth::router())
        .nest("/api/admin", modules::admin::router())
        .nest("/api/wealth", modules::wealth::router())
        .nest("/api/investment", modules::investment::router())
        .nest("/api/currency", modules::currency::router())
        .nest("/api/documents", modules::documents::router())
        .nest("/api/health", modules::health::router())
        .nest("/api/push", modules::notifications::push_router())
        .nest("/api/alerts", modules::notifications::alerts_router())
        .with_state(state)
        .layer(cors)
        .layer(middleware::from_fn(middlewares::logger::http_logger));

    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("Server running on port {port}");

    axum::serve(listener, app).await?;

    Ok(())
}
