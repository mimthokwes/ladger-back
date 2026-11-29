use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch},
};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    db::models::WealthCategory,
    error::AppError,
    middlewares::auth::AuthUser,
    state::AppState,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateCategoryRequest {
    name: String,
    #[serde(rename = "type")]
    category_type: String,
    sort_order: Option<i32>,
    current_amount: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateCategoryRequest {
    name: Option<String>,
    #[serde(rename = "type")]
    category_type: Option<String>,
    sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
struct UpdateAmountRequest {
    amount: f64,
}

#[derive(Debug, Deserialize)]
struct SnapshotItemInput {
    #[serde(rename = "categoryId")]
    category_id: i32,
    amount: f64,
}

#[derive(Debug, Deserialize)]
struct CreateSnapshotRequest {
    period: String,
    items: Vec<SnapshotItemInput>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotItemDto {
    id: i32,
    snapshot_id: i32,
    category_id: i32,
    amount: Decimal,
    category: WealthCategory,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotWithItemsDto {
    id: i32,
    user_id: i32,
    period: NaiveDate,
    items: Vec<SnapshotItemDto>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", post_create_category().get(list_categories))
        .route("/categories/{id}", patch(update_category).delete(delete_category))
        .route("/categories/{id}/amount", patch(update_category_amount))
        .route("/snapshots", get(list_snapshots).post(create_snapshot))
        .route("/snapshots/{id}", get(get_snapshot).delete(delete_snapshot))
}

fn post_create_category() -> axum::routing::MethodRouter<AppState> {
    axum::routing::post(create_category)
}

async fn ensure_category_owner(
    state: &AppState,
    user_id: i32,
    category_id: i32,
) -> Result<WealthCategory, AppError> {
    let cat: WealthCategory =
        sqlx::query_as("SELECT * FROM wealth_categories WHERE id = ? LIMIT 1")
            .bind(category_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

    if cat.user_id != user_id {
        return Err(AppError::Forbidden(
            "You don't have access to this category".to_string(),
        ));
    }
    Ok(cat)
}

async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateCategoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    if payload.name.trim().is_empty() || payload.category_type.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Name and type are required".to_string(),
        ));
    }

    let sort_order = payload.sort_order.unwrap_or(0);
    let amount_str = format!("{:.2}", payload.current_amount.unwrap_or(0.0));

    let res = sqlx::query(
        "INSERT INTO wealth_categories (user_id, name, type, sort_order, current_amount) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(auth.user_id)
    .bind(payload.name.trim())
    .bind(payload.category_type.trim())
    .bind(sort_order)
    .bind(&amount_str)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let category: WealthCategory = sqlx::query_as("SELECT * FROM wealth_categories WHERE id = ?")
        .bind(res.last_insert_id() as i32)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::CREATED, Json(json!({ "category": category }))))
}

async fn list_categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let categories: Vec<WealthCategory> = sqlx::query_as(
        "SELECT * FROM wealth_categories WHERE user_id = ? ORDER BY sort_order ASC, id ASC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::OK, Json(json!({ "categories": categories }))))
}

async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateCategoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    let existing = ensure_category_owner(&state, auth.user_id, id).await?;

    let name = payload.name.unwrap_or(existing.name);
    let cat_type = payload.category_type.unwrap_or(existing.category_type);
    let sort_order = payload.sort_order.unwrap_or(existing.sort_order);

    sqlx::query("UPDATE wealth_categories SET name = ?, type = ?, sort_order = ? WHERE id = ?")
        .bind(&name)
        .bind(&cat_type)
        .bind(sort_order)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let category: WealthCategory = sqlx::query_as("SELECT * FROM wealth_categories WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::OK, Json(json!({ "category": category }))))
}

async fn update_category_amount(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateAmountRequest>,
) -> Result<impl IntoResponse, AppError> {
    ensure_category_owner(&state, auth.user_id, id).await?;

    let amount_str = format!("{:.2}", payload.amount);
    sqlx::query("UPDATE wealth_categories SET current_amount = ? WHERE id = ?")
        .bind(&amount_str)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let category: WealthCategory = sqlx::query_as("SELECT * FROM wealth_categories WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::OK, Json(json!({ "category": category }))))
}

async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    ensure_category_owner(&state, auth.user_id, id).await?;

    sqlx::query("DELETE FROM wealth_categories WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok(StatusCode::NO_CONTENT)
}

async fn fetch_snapshot_with_items(
    state: &AppState,
    snapshot_id: i32,
) -> Result<Option<SnapshotWithItemsDto>, AppError> {
    let snap: Option<(i32, i32, NaiveDate)> =
        sqlx::query_as("SELECT id, user_id, period FROM wealth_snapshots WHERE id = ? LIMIT 1")
            .bind(snapshot_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let Some((id, user_id, period)) = snap else {
        return Ok(None);
    };

    #[derive(sqlx::FromRow)]
    struct ItemJoinRow {
        id: i32,
        snapshot_id: i32,
        category_id: i32,
        amount: Decimal,
        cat_id: i32,
        cat_user_id: i32,
        cat_name: String,
        cat_type: String,
        cat_sort_order: i32,
        cat_current_amount: Decimal,
    }

    let rows = sqlx::query_as::<_, ItemJoinRow>(
        r#"
        SELECT
            si.id, si.snapshot_id, si.category_id, si.amount,
            wc.id AS cat_id, wc.user_id AS cat_user_id, wc.name AS cat_name,
            wc.type AS cat_type, wc.sort_order AS cat_sort_order, wc.current_amount AS cat_current_amount
        FROM snapshot_items si
        INNER JOIN wealth_categories wc ON si.category_id = wc.id
        WHERE si.snapshot_id = ?
        "#,
    )
    .bind(snapshot_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let items = rows
        .into_iter()
        .map(|r| SnapshotItemDto {
            id: r.id,
            snapshot_id: r.snapshot_id,
            category_id: r.category_id,
            amount: r.amount,
            category: WealthCategory {
                id: r.cat_id,
                user_id: r.cat_user_id,
                name: r.cat_name,
                category_type: r.cat_type,
                sort_order: r.cat_sort_order,
                current_amount: r.cat_current_amount,
            },
        })
        .collect();

    Ok(Some(SnapshotWithItemsDto {
        id,
        user_id,
        period,
        items,
    }))
}

async fn create_snapshot(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateSnapshotRequest>,
) -> Result<impl IntoResponse, AppError> {
    let period = NaiveDate::parse_from_str(
        &payload.period[..10.min(payload.period.len())],
        "%Y-%m-%d",
    )
    .map_err(|_| AppError::BadRequest("Invalid period date (expected YYYY-MM-DD)".to_string()))?;

    let user_cats: Vec<WealthCategory> =
        sqlx::query_as("SELECT * FROM wealth_categories WHERE user_id = ?")
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let owned_ids: std::collections::HashSet<i32> = user_cats.iter().map(|c| c.id).collect();
    for item in &payload.items {
        if !owned_ids.contains(&item.category_id) {
            return Err(AppError::BadRequest(
                "One or more categories are invalid".to_string(),
            ));
        }
    }

    let mut tx = state
        .db
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let res = sqlx::query("INSERT INTO wealth_snapshots (user_id, period) VALUES (?, ?)")
        .bind(auth.user_id)
        .bind(period)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let snapshot_id = res.last_insert_id() as i32;

    for item in &payload.items {
        let amount_str = format!("{:.2}", item.amount);
        sqlx::query(
            "INSERT INTO snapshot_items (snapshot_id, category_id, amount) VALUES (?, ?, ?)",
        )
        .bind(snapshot_id)
        .bind(item.category_id)
        .bind(&amount_str)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    }

    tx.commit().await.map_err(|e| AppError::Internal(e.into()))?;

    let snapshot = fetch_snapshot_with_items(&state, snapshot_id).await?;
    Ok((StatusCode::CREATED, Json(json!({ "snapshot": snapshot }))))
}

async fn list_snapshots(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let snapshots: Vec<(i32, i32, NaiveDate)> = sqlx::query_as(
        "SELECT id, user_id, period FROM wealth_snapshots WHERE user_id = ? ORDER BY period DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    if snapshots.is_empty() {
        return Ok((StatusCode::OK, Json(json!({ "snapshots": [] }))));
    }

    #[derive(sqlx::FromRow)]
    struct ItemJoinRow {
        id: i32,
        snapshot_id: i32,
        category_id: i32,
        amount: Decimal,
        cat_id: i32,
        cat_user_id: i32,
        cat_name: String,
        cat_type: String,
        cat_sort_order: i32,
        cat_current_amount: Decimal,
    }

    let rows = sqlx::query_as::<_, ItemJoinRow>(
        r#"
        SELECT
            si.id, si.snapshot_id, si.category_id, si.amount,
            wc.id AS cat_id, wc.user_id AS cat_user_id, wc.name AS cat_name,
            wc.type AS cat_type, wc.sort_order AS cat_sort_order, wc.current_amount AS cat_current_amount
        FROM snapshot_items si
        INNER JOIN wealth_categories wc ON si.category_id = wc.id
        INNER JOIN wealth_snapshots ws ON si.snapshot_id = ws.id
        WHERE ws.user_id = ?
        "#,
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let mut items_map: HashMap<i32, Vec<SnapshotItemDto>> = HashMap::new();
    for r in rows {
        items_map.entry(r.snapshot_id).or_default().push(SnapshotItemDto {
            id: r.id,
            snapshot_id: r.snapshot_id,
            category_id: r.category_id,
            amount: r.amount,
            category: WealthCategory {
                id: r.cat_id,
                user_id: r.cat_user_id,
                name: r.cat_name,
                category_type: r.cat_type,
                sort_order: r.cat_sort_order,
                current_amount: r.cat_current_amount,
            },
        });
    }

    let result: Vec<SnapshotWithItemsDto> = snapshots
        .into_iter()
        .map(|(id, user_id, period)| SnapshotWithItemsDto {
            id,
            user_id,
            period,
            items: items_map.remove(&id).unwrap_or_default(),
        })
        .collect();

    Ok((StatusCode::OK, Json(json!({ "snapshots": result }))))
}

async fn get_snapshot(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let snap = fetch_snapshot_with_items(&state, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Snapshot not found".to_string()))?;

    if snap.user_id != auth.user_id {
        return Err(AppError::Forbidden(
            "You don't have access to this snapshot".to_string(),
        ));
    }

    Ok((StatusCode::OK, Json(json!({ "snapshot": snap }))))
}

async fn delete_snapshot(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let existing: Option<(i32,)> =
        sqlx::query_as("SELECT user_id FROM wealth_snapshots WHERE id = ? LIMIT 1")
            .bind(id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let owner_id = existing
        .ok_or_else(|| AppError::NotFound("Snapshot not found".to_string()))?
        .0;

    if owner_id != auth.user_id {
        return Err(AppError::Forbidden(
            "You don't have access to this snapshot".to_string(),
        ));
    }

    sqlx::query("DELETE FROM wealth_snapshots WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok(StatusCode::NO_CONTENT)
}
