use serde::Serialize;
use sqlx::FromRow;
use web_push::{
    ContentEncoding, SubscriptionInfo, VapidSignatureBuilder, WebPushMessageBuilder,
};

use crate::{error::AppError, state::AppState};

#[derive(Debug, Clone, FromRow)]
pub struct PushSubscriptionRow {
    pub id: i32,
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WebPushPayload {
    pub title: String,
    pub body: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

pub enum PushSendError {
    NotConfigured,
    Gone,
    Failed(String),
}

pub async fn send_web_push(
    state: &AppState,
    sub: &PushSubscriptionRow,
    payload: &WebPushPayload,
) -> Result<(), PushSendError> {
    let private_key = state
        .config
        .vapid_private_key
        .as_deref()
        .ok_or(PushSendError::NotConfigured)?;
    let subject = state
        .config
        .vapid_subject
        .as_deref()
        .unwrap_or("mailto:admin@ladger.app");

    let sub_info = SubscriptionInfo::new(&sub.endpoint, &sub.p256dh, &sub.auth);

    let mut sig_builder = VapidSignatureBuilder::from_base64(private_key, &sub_info)
        .map_err(|e| PushSendError::Failed(format!("Invalid VAPID key: {e}")))?;
    sig_builder.add_claim("sub", subject);
    let sig = sig_builder
        .build()
        .map_err(|e| PushSendError::Failed(format!("VAPID signature error: {e}")))?;

    let payload_bytes = serde_json::to_vec(payload)
        .map_err(|e| PushSendError::Failed(format!("Payload serialize error: {e}")))?;

    let mut msg_builder = WebPushMessageBuilder::new(&sub_info);
    msg_builder.set_payload(ContentEncoding::Aes128Gcm, &payload_bytes);
    msg_builder.set_vapid_signature(sig);
    let msg = msg_builder
        .build()
        .map_err(|e| PushSendError::Failed(format!("WebPush build error: {e}")))?;

    let mut req = state
        .http
        .post(msg.endpoint.to_string())
        .header("TTL", msg.ttl.to_string())
        .header("Urgency", "high");

    if let Some(p) = msg.payload {
        req = req
            .header("Content-Encoding", p.content_encoding.to_str())
            .header("Content-Type", "application/octet-stream");
        for (k, v) in p.crypto_headers {
            req = req.header(k, v);
        }
        req = req.body(p.content);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| PushSendError::Failed(format!("HTTP error: {e}")))?;

    let status = resp.status();
    if status.is_success() {
        return Ok(());
    }
    if status.as_u16() == 404 || status.as_u16() == 410 {
        return Err(PushSendError::Gone);
    }
    let body = resp.text().await.unwrap_or_default();
    Err(PushSendError::Failed(format!("Push service {status}: {body}")))
}

/// Sends a Web Push notification to all active subscriptions of a user.
/// Automatically removes expired/unsubscribed endpoints (404 / 410 Gone).
/// Returns the number of devices successfully notified.
pub async fn send_push_to_user(
    state: &AppState,
    user_id: i32,
    payload: &WebPushPayload,
) -> Result<usize, AppError> {
    if state.config.vapid_private_key.is_none() || state.config.vapid_public_key.is_none() {
        return Err(AppError::BadRequest(
            "VAPID keys are not configured on the server".to_string(),
        ));
    }

    let subs: Vec<PushSubscriptionRow> = sqlx::query_as(
        "SELECT id, endpoint, p256dh, auth FROM push_subscriptions WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(anyhow::Error::from)?;

    let mut sent = 0usize;
    for sub in subs {
        match send_web_push(state, &sub, payload).await {
            Ok(()) => {
                sent += 1;
                let _ = sqlx::query(
                    "UPDATE push_subscriptions SET last_used_at = NOW(3) WHERE id = ?",
                )
                .bind(sub.id)
                .execute(&state.db)
                .await;
            }
            Err(PushSendError::Gone) => {
                let _ = sqlx::query("DELETE FROM push_subscriptions WHERE id = ?")
                    .bind(sub.id)
                    .execute(&state.db)
                    .await;
            }
            Err(PushSendError::NotConfigured) => {
                return Err(AppError::BadRequest(
                    "VAPID keys are not configured on the server".to_string(),
                ));
            }
            Err(PushSendError::Failed(err)) => {
                tracing::warn!("Web push failed for sub_id={}: {err}", sub.id);
            }
        }
    }

    Ok(sent)
}
