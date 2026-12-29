use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch, post},
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;

use crate::{
    error::AppError,
    middlewares::auth::AuthUser,
    modules::currency::get_live_price,
    state::AppState,
    utils::web_push::{WebPushPayload, send_push_to_user},
};

pub fn push_router() -> Router<AppState> {
    Router::new()
        .route("/vapid-public-key", get(get_vapid_public_key))
        .route("/subscribe", post(subscribe_push))
        .route("/unsubscribe", post(unsubscribe_push))
        .route("/test", post(send_test_push))
}

pub fn alerts_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_alerts).post(create_alert))
        .route("/{id}", patch(update_alert).delete(delete_alert))
}

fn hash_endpoint(endpoint: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(endpoint.as_bytes());
    format!("{:x}", hasher.finalize())
}

async fn get_vapid_public_key(State(state): State<AppState>) -> impl IntoResponse {
    let public_key = state.config.vapid_public_key.clone();
    let configured = public_key.is_some() && state.config.vapid_private_key.is_some();
    (
        StatusCode::OK,
        Json(json!({
            "configured": configured,
            "publicKey": public_key,
        })),
    )
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubscribeKeys {
    p256dh: String,
    auth: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubscribePayload {
    endpoint: String,
    keys: SubscribeKeys,
    user_agent: Option<String>,
}

async fn subscribe_push(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<SubscribePayload>,
) -> Result<impl IntoResponse, AppError> {
    let endpoint = payload.endpoint.trim();
    if endpoint.is_empty() || payload.keys.p256dh.trim().is_empty() || payload.keys.auth.trim().is_empty() {
        return Err(AppError::BadRequest("Invalid push subscription payload".to_string()));
    }
    let endpoint_hash = hash_endpoint(endpoint);
    let ua = payload
        .user_agent
        .as_deref()
        .map(|s| s.chars().take(250).collect::<String>());

    sqlx::query(
        "INSERT INTO push_subscriptions (user_id, endpoint, endpoint_hash, p256dh, auth, user_agent, last_used_at)
         VALUES (?, ?, ?, ?, ?, ?, NOW(3))
         ON DUPLICATE KEY UPDATE
           user_id = VALUES(user_id),
           endpoint = VALUES(endpoint),
           p256dh = VALUES(p256dh),
           auth = VALUES(auth),
           user_agent = COALESCE(VALUES(user_agent), user_agent),
           last_used_at = NOW(3)",
    )
    .bind(auth.user_id)
    .bind(endpoint)
    .bind(&endpoint_hash)
    .bind(payload.keys.p256dh.trim())
    .bind(payload.keys.auth.trim())
    .bind(ua)
    .execute(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    Ok((StatusCode::OK, Json(json!({ "subscribed": true }))))
}

#[derive(Debug, Deserialize)]
struct UnsubscribePayload {
    endpoint: String,
}

async fn unsubscribe_push(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UnsubscribePayload>,
) -> Result<impl IntoResponse, AppError> {
    let endpoint = payload.endpoint.trim();
    if endpoint.is_empty() {
        return Err(AppError::BadRequest("Endpoint is required".to_string()));
    }
    let endpoint_hash = hash_endpoint(endpoint);

    sqlx::query("DELETE FROM push_subscriptions WHERE user_id = ? AND endpoint_hash = ?")
        .bind(auth.user_id)
        .bind(&endpoint_hash)
        .execute(&state.db)
        .await
        .map_err(anyhow::Error::from)?;

    Ok((StatusCode::OK, Json(json!({ "unsubscribed": true }))))
}

async fn send_test_push(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let payload = WebPushPayload {
        title: "Ladger Push Notification".to_string(),
        body: "Notifikasi aktif! Alarm harga aset akan muncul di perangkat ini.".to_string(),
        url: "/investment".to_string(),
        tag: Some("ladger-test".to_string()),
    };

    let sent = send_push_to_user(&state, auth.user_id, &payload).await?;
    if sent == 0 {
        return Err(AppError::BadRequest(
            "No active push subscription found for this account".to_string(),
        ));
    }

    Ok((StatusCode::OK, Json(json!({ "sent": sent }))))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PriceAlertRow {
    pub id: i32,
    pub user_id: i32,
    pub asset_type: String,
    pub symbol: String,
    pub currency: String,
    pub condition_type: String,
    pub target_price: Decimal,
    pub last_checked_price: Option<Decimal>,
    pub repeat_mode: String,
    pub cooldown_minutes: i32,
    pub is_active: bool,
    pub triggered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn list_alerts(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let alerts: Vec<PriceAlertRow> = sqlx::query_as(
        "SELECT id, user_id, asset_type, symbol, currency, condition_type,
                target_price, last_checked_price, repeat_mode, cooldown_minutes,
                is_active, triggered_at, created_at, updated_at
         FROM price_alerts
         WHERE user_id = ?
         ORDER BY is_active DESC, created_at DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    Ok((StatusCode::OK, Json(json!({ "alerts": alerts }))))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateAlertPayload {
    asset_type: String,
    symbol: String,
    currency: String,
    condition_type: String,
    target_price: f64,
    repeat_mode: Option<String>,
    cooldown_minutes: Option<i32>,
}

fn normalize_asset_type(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_lowercase().as_str() {
        "crypto" => Ok("crypto".to_string()),
        "stock" => Ok("stock".to_string()),
        _ => Err(AppError::BadRequest(
            "assetType must be 'crypto' or 'stock'".to_string(),
        )),
    }
}

fn normalize_currency(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_uppercase().as_str() {
        "USD" => Ok("USD".to_string()),
        "IDR" => Ok("IDR".to_string()),
        _ => Err(AppError::BadRequest(
            "currency must be 'USD' or 'IDR'".to_string(),
        )),
    }
}

fn normalize_condition(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_lowercase().as_str() {
        "cross_above" | "above" => Ok("cross_above".to_string()),
        "cross_below" | "below" => Ok("cross_below".to_string()),
        "cross" => Ok("cross".to_string()),
        _ => Err(AppError::BadRequest(
            "conditionType must be 'cross_above', 'cross_below', or 'cross'".to_string(),
        )),
    }
}

fn normalize_repeat_mode(raw: Option<&str>) -> Result<String, AppError> {
    match raw.unwrap_or("once").trim().to_lowercase().as_str() {
        "once" => Ok("once".to_string()),
        "cooldown" => Ok("cooldown".to_string()),
        _ => Err(AppError::BadRequest(
            "repeatMode must be 'once' or 'cooldown'".to_string(),
        )),
    }
}

async fn create_alert(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAlertPayload>,
) -> Result<impl IntoResponse, AppError> {
    let asset_type = normalize_asset_type(&payload.asset_type)?;
    let symbol = payload.symbol.trim().to_uppercase();
    if symbol.is_empty() || symbol.len() > 30 {
        return Err(AppError::BadRequest("Invalid asset symbol".to_string()));
    }
    let currency = normalize_currency(&payload.currency)?;
    let condition_type = normalize_condition(&payload.condition_type)?;
    if !payload.target_price.is_finite() || payload.target_price <= 0.0 {
        return Err(AppError::BadRequest(
            "targetPrice must be greater than 0".to_string(),
        ));
    }
    let repeat_mode = normalize_repeat_mode(payload.repeat_mode.as_deref())?;
    let cooldown_minutes = payload.cooldown_minutes.unwrap_or(60).clamp(1, 10080);

    // Seed last_checked_price with current live price so crossing detection works immediately
    let live_price = get_live_price(&state, &symbol, &asset_type, &currency).await;
    let last_checked_str = live_price.map(|p| format!("{p:.8}"));
    let target_str = format!("{:.8}", payload.target_price);

    let res = sqlx::query(
        "INSERT INTO price_alerts
            (user_id, asset_type, symbol, currency, condition_type, target_price, last_checked_price, repeat_mode, cooldown_minutes)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auth.user_id)
    .bind(&asset_type)
    .bind(&symbol)
    .bind(&currency)
    .bind(&condition_type)
    .bind(&target_str)
    .bind(last_checked_str.as_deref())
    .bind(&repeat_mode)
    .bind(cooldown_minutes)
    .execute(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    let alert_id = res.last_insert_id() as i32;
    let alert: PriceAlertRow = sqlx::query_as(
        "SELECT id, user_id, asset_type, symbol, currency, condition_type,
                target_price, last_checked_price, repeat_mode, cooldown_minutes,
                is_active, triggered_at, created_at, updated_at
         FROM price_alerts
         WHERE id = ?",
    )
    .bind(alert_id)
    .fetch_one(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    Ok((StatusCode::CREATED, Json(json!({ "alert": alert }))))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateAlertPayload {
    is_active: Option<bool>,
    target_price: Option<f64>,
    condition_type: Option<String>,
    repeat_mode: Option<String>,
    cooldown_minutes: Option<i32>,
}

async fn update_alert(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateAlertPayload>,
) -> Result<impl IntoResponse, AppError> {
    let existing: Option<PriceAlertRow> = sqlx::query_as(
        "SELECT id, user_id, asset_type, symbol, currency, condition_type,
                target_price, last_checked_price, repeat_mode, cooldown_minutes,
                is_active, triggered_at, created_at, updated_at
         FROM price_alerts
         WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    let existing = existing.ok_or_else(|| AppError::NotFound("Price alert not found".to_string()))?;

    let is_active = payload.is_active.unwrap_or(existing.is_active);
    let target_str = match payload.target_price {
        Some(p) if p.is_finite() && p > 0.0 => format!("{p:.8}"),
        Some(_) => return Err(AppError::BadRequest("targetPrice must be greater than 0".to_string())),
        None => existing.target_price.to_string(),
    };
    let condition_type = match payload.condition_type.as_deref() {
        Some(c) => normalize_condition(c)?,
        None => existing.condition_type,
    };
    let repeat_mode = match payload.repeat_mode.as_deref() {
        Some(r) => normalize_repeat_mode(Some(r))?,
        None => existing.repeat_mode,
    };
    let cooldown_minutes = payload
        .cooldown_minutes
        .unwrap_or(existing.cooldown_minutes)
        .clamp(1, 10080);

    sqlx::query(
        "UPDATE price_alerts
         SET is_active = ?, target_price = ?, condition_type = ?, repeat_mode = ?, cooldown_minutes = ?
         WHERE id = ? AND user_id = ?",
    )
    .bind(is_active)
    .bind(&target_str)
    .bind(&condition_type)
    .bind(&repeat_mode)
    .bind(cooldown_minutes)
    .bind(id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    let updated: PriceAlertRow = sqlx::query_as(
        "SELECT id, user_id, asset_type, symbol, currency, condition_type,
                target_price, last_checked_price, repeat_mode, cooldown_minutes,
                is_active, triggered_at, created_at, updated_at
         FROM price_alerts
         WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    Ok((StatusCode::OK, Json(json!({ "alert": updated }))))
}

async fn delete_alert(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let res = sqlx::query("DELETE FROM price_alerts WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.user_id)
        .execute(&state.db)
        .await
        .map_err(anyhow::Error::from)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Price alert not found".to_string()));
    }

    Ok((StatusCode::OK, Json(json!({ "deleted": true }))))
}
