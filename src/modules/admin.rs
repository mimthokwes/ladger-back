use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::{CONTENT_DISPOSITION, CONTENT_TYPE}},
    response::IntoResponse,
    routing::{get, put},
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sysinfo::System;
use validator::Validate;

use crate::{
    db::models::{
        Document, HealthLog, HealthObligation, HealthProfile, Instrument, InstrumentTx,
        MonthlyCashflow, Role, SnapshotItem, User, WealthCategory, WealthSnapshot,
    },
    error::AppError,
    middlewares::auth::AdminUser,
    state::AppState,
};

const BCRYPT_COST: u32 = 10;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UserCountDto {
    wealth_categories: i64,
    instruments: i64,
    documents: i64,
    health_logs: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminUserListDto {
    id: i32,
    name: String,
    email: String,
    role: Role,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    #[serde(rename = "_count")]
    count: UserCountDto,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminUserSummaryDto {
    id: i32,
    name: String,
    email: String,
    role: Role,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserByAdminRequest {
    #[validate(length(min = 1))]
    pub name: Option<String>,
    #[validate(length(min = 6))]
    pub password: Option<String>,
    pub role: Option<Role>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupUserRow {
    id: i32,
    name: String,
    email: String,
    password_hash: String,
    role: Role,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<User> for BackupUserRow {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            name: u.name,
            email: u.email,
            password_hash: u.password_hash,
            role: u.role,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/stats", get(get_stats))
        .route("/backup", get(download_backup))
        .route("/users", get(list_users))
        .route("/users/{id}", put(update_user_by_id).delete(delete_user))
}

async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<impl IntoResponse, AppError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: i32,
        name: String,
        email: String,
        role: Role,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
        wealth_categories_count: i64,
        instruments_count: i64,
        documents_count: i64,
        health_logs_count: i64,
    }

    let rows = sqlx::query_as::<_, Row>(
        r#"
        SELECT
            u.id, u.name, u.email, u.role, u.created_at, u.updated_at,
            (SELECT COUNT(*) FROM wealth_categories wc WHERE wc.user_id = u.id) AS wealth_categories_count,
            (SELECT COUNT(*) FROM instruments i WHERE i.user_id = u.id) AS instruments_count,
            (SELECT COUNT(*) FROM documents d WHERE d.user_id = u.id) AS documents_count,
            (SELECT COUNT(*) FROM health_logs hl WHERE hl.user_id = u.id) AS health_logs_count
        FROM users u
        ORDER BY u.created_at DESC
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let users: Vec<AdminUserListDto> = rows
        .into_iter()
        .map(|r| AdminUserListDto {
            id: r.id,
            name: r.name,
            email: r.email,
            role: r.role,
            created_at: r.created_at,
            updated_at: r.updated_at,
            count: UserCountDto {
                wealth_categories: r.wealth_categories_count,
                instruments: r.instruments_count,
                documents: r.documents_count,
                health_logs: r.health_logs_count,
            },
        })
        .collect();

    Ok((StatusCode::OK, Json(json!({ "users": users }))))
}

async fn get_stats(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<impl IntoResponse, AppError> {
    let (total_users,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (admin_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE role = 'admin'")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_categories,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM wealth_categories")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_instruments,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM instruments")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_transactions,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM instrument_tx")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_documents,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM documents")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (doc_sizes_sum,): (Option<Decimal>,) = sqlx::query_as("SELECT SUM(size) FROM documents")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_health_profiles,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM health_profiles")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let (total_health_logs,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM health_logs")
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let mut sys = System::new_all();
    sys.refresh_memory();
    let total_memory_mb = sys.total_memory() / 1024 / 1024;
    let free_memory_mb = sys.available_memory() / 1024 / 1024;
    let pid = sysinfo::get_current_pid().ok();
    let proc_memory_mb = pid
        .and_then(|p| sys.process(p))
        .map(|p| p.memory() / 1024 / 1024)
        .unwrap_or(0);

    let total_storage_bytes = doc_sizes_sum
        .and_then(|d| d.to_string().parse::<i64>().ok())
        .unwrap_or(0);

    Ok((
        StatusCode::OK,
        Json(json!({
            "stats": {
                "users": {
                    "total": total_users,
                    "admins": admin_count,
                    "standard": total_users - admin_count,
                },
                "platform": {
                    "wealthCategories": total_categories,
                    "instruments": total_instruments,
                    "transactions": total_transactions,
                    "documents": total_documents,
                    "totalStorageBytes": total_storage_bytes,
                    "healthProfiles": total_health_profiles,
                    "healthLogs": total_health_logs,
                },
                "system": {
                    "uptimeSeconds": state.started_at.elapsed().as_secs(),
                    "runtime": "rust-axum",
                    "platform": format!("{} {}", System::name().unwrap_or_default(), System::os_version().unwrap_or_default()),
                    "memoryUsageMB": proc_memory_mb,
                    "totalMemoryMB": total_memory_mb,
                    "freeMemoryMB": free_memory_mb,
                }
            }
        })),
    ))
}

async fn download_backup(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<impl IntoResponse, AppError> {
    let all_users: Vec<BackupUserRow> = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .into_iter()
        .map(BackupUserRow::from)
        .collect();

    let all_wealth_categories: Vec<WealthCategory> =
        sqlx::query_as("SELECT * FROM wealth_categories")
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let all_wealth_snapshots: Vec<WealthSnapshot> =
        sqlx::query_as("SELECT * FROM wealth_snapshots")
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let all_snapshot_items: Vec<SnapshotItem> = sqlx::query_as("SELECT * FROM snapshot_items")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_monthly_cashflows: Vec<MonthlyCashflow> =
        sqlx::query_as("SELECT * FROM monthly_cashflows")
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let all_instruments: Vec<Instrument> = sqlx::query_as("SELECT * FROM instruments")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_transactions: Vec<InstrumentTx> = sqlx::query_as("SELECT * FROM instrument_tx")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_documents: Vec<Document> = sqlx::query_as("SELECT * FROM documents")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_health_profiles: Vec<HealthProfile> = sqlx::query_as("SELECT * FROM health_profiles")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_health_logs: Vec<HealthLog> = sqlx::query_as("SELECT * FROM health_logs")
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let all_health_obligations: Vec<HealthObligation> =
        sqlx::query_as("SELECT * FROM health_obligations")
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let backup = json!({
        "version": "1.0.0",
        "platform": "Ladger — Personal Assistant",
        "exportedAt": Utc::now().to_rfc3339(),
        "stats": {
            "usersCount": all_users.len(),
            "wealthCategoriesCount": all_wealth_categories.len(),
            "instrumentsCount": all_instruments.len(),
            "documentsCount": all_documents.len(),
            "healthProfilesCount": all_health_profiles.len(),
        },
        "data": {
            "users": all_users,
            "wealthCategories": all_wealth_categories,
            "wealthSnapshots": all_wealth_snapshots,
            "snapshotItems": all_snapshot_items,
            "monthlyCashflows": all_monthly_cashflows,
            "instruments": all_instruments,
            "transactions": all_transactions,
            "documents": all_documents,
            "healthProfiles": all_health_profiles,
            "healthLogs": all_health_logs,
            "healthObligations": all_health_obligations,
        }
    });

    let body = serde_json::to_string_pretty(&backup).map_err(|e| AppError::Internal(e.into()))?;
    let date_str = Utc::now().format("%Y-%m-%d").to_string();
    let disposition = format!("attachment; filename=\"ladger-backup-{date_str}.json\"");

    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    if let Ok(val) = HeaderValue::from_str(&disposition) {
        headers.insert(CONTENT_DISPOSITION, val);
    }

    Ok((StatusCode::OK, headers, body))
}

async fn update_user_by_id(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(user_id): Path<i32>,
    Json(payload): Json<UpdateUserByAdminRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload
        .validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let existing: Option<(i32,)> = sqlx::query_as("SELECT id FROM users WHERE id = ? LIMIT 1")
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    if existing.is_none() {
        return Err(AppError::NotFound("User not found".to_string()));
    }

    if let Some(ref name) = payload.name {
        sqlx::query("UPDATE users SET name = ? WHERE id = ?")
            .bind(name)
            .bind(user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    if let Some(role) = payload.role {
        sqlx::query("UPDATE users SET role = ? WHERE id = ?")
            .bind(role)
            .bind(user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    if let Some(ref password) = payload.password {
        let hash =
            bcrypt::hash(password, BCRYPT_COST).map_err(|e| AppError::Internal(e.into()))?;
        sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(&hash)
            .bind(user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    let updated = sqlx::query_as::<_, (i32, String, String, Role, DateTime<Utc>, DateTime<Utc>)>(
        "SELECT id, name, email, role, created_at, updated_at FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let user = AdminUserSummaryDto {
        id: updated.0,
        name: updated.1,
        email: updated.2,
        role: updated.3,
        created_at: updated.4,
        updated_at: updated.5,
    };

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "User updated successfully",
            "user": user
        })),
    ))
}

async fn delete_user(
    State(state): State<AppState>,
    admin: AdminUser,
    Path(user_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    if user_id == admin.0.user_id {
        return Err(AppError::BadRequest(
            "Tidak dapat menghapus akun admin yang sedang aktif".to_string(),
        ));
    }

    let existing: Option<(String,)> =
        sqlx::query_as("SELECT email FROM users WHERE id = ? LIMIT 1")
            .bind(user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let email = existing
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?
        .0;

    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "User deleted successfully",
            "result": {
                "id": user_id,
                "email": email
            }
        })),
    ))
}
