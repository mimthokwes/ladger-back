use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use chrono::NaiveDate;
use redis::AsyncCommands;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    db::models::{Instrument, InstrumentTx, TxType},
    error::AppError,
    middlewares::auth::AuthUser,
    state::AppState,
    utils::cache::get_or_set_cache,
};

const CACHE_TTL_SECS: u64 = 43200; // 12 hours

#[derive(Debug, Deserialize)]
struct CreateInstrumentRequest {
    symbol: String,
    name: String,
    #[serde(rename = "type")]
    instrument_type: String,
}

#[derive(Debug, Deserialize)]
struct UpdateInstrumentRequest {
    symbol: Option<String>,
    name: Option<String>,
    #[serde(rename = "type")]
    instrument_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateTxRequest {
    #[serde(rename = "type")]
    tx_type: TxType,
    quantity: f64,
    price: f64,
    fee: Option<f64>,
    transaction_date: String,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateTxRequest {
    #[serde(rename = "type")]
    tx_type: Option<TxType>,
    quantity: Option<f64>,
    price: Option<f64>,
    fee: Option<f64>,
    transaction_date: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TxWithInstrumentDto {
    id: i32,
    instrument_id: i32,
    #[serde(rename = "type")]
    tx_type: TxType,
    quantity: Decimal,
    price: Decimal,
    fee: Decimal,
    transaction_date: NaiveDate,
    notes: Option<String>,
    instrument: Instrument,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/instruments", post(create_instrument).get(list_instruments))
        .route(
            "/instruments/{id}",
            get(get_instrument)
                .patch(update_instrument)
                .delete(delete_instrument),
        )
        .route("/transactions/recent", get(list_recent_transactions))
        .route(
            "/instruments/{instrument_id}/transactions",
            post(create_tx).get(list_txs),
        )
        .route(
            "/transactions/{tx_id}",
            get(get_tx).patch(update_tx).delete(delete_tx),
        )
}

async fn ensure_instrument_owner(
    state: &AppState,
    user_id: i32,
    instrument_id: i32,
) -> Result<Instrument, AppError> {
    let inst: Instrument = sqlx::query_as("SELECT * FROM instruments WHERE id = ? LIMIT 1")
        .bind(instrument_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .ok_or_else(|| AppError::NotFound("Instrument not found".to_string()))?;

    if inst.user_id != user_id {
        return Err(AppError::Forbidden(
            "You don't have access to this instrument".to_string(),
        ));
    }
    Ok(inst)
}

async fn del_cache(state: &AppState, key: &str) {
    let mut conn = state.redis.clone();
    let _: Result<(), _> = conn.del(key).await;
}

async fn create_instrument(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateInstrumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let res = sqlx::query(
        "INSERT INTO instruments (user_id, symbol, name, type) VALUES (?, ?, ?, ?)",
    )
    .bind(auth.user_id)
    .bind(payload.symbol.trim())
    .bind(payload.name.trim())
    .bind(payload.instrument_type.trim())
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let instrument: Instrument = sqlx::query_as("SELECT * FROM instruments WHERE id = ?")
        .bind(res.last_insert_id() as i32)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(&state, &format!("investment:instruments:{}", auth.user_id)).await;

    Ok((StatusCode::CREATED, Json(json!({ "instrument": instrument }))))
}

async fn list_instruments(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let cache_key = format!("investment:instruments:{}", auth.user_id);
    let mut redis = state.redis.clone();
    let db = state.db.clone();
    let user_id = auth.user_id;

    let instruments = get_or_set_cache(&mut redis, &cache_key, CACHE_TTL_SECS, || async move {
        let rows: Vec<Instrument> =
            sqlx::query_as("SELECT * FROM instruments WHERE user_id = ? ORDER BY id DESC")
                .bind(user_id)
                .fetch_all(&db)
                .await
                .map_err(|e| AppError::Internal(e.into()))?;
        Ok(rows)
    })
    .await?;

    Ok((StatusCode::OK, Json(json!({ "instruments": instruments }))))
}

async fn get_instrument(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let instrument = ensure_instrument_owner(&state, auth.user_id, id).await?;
    Ok((StatusCode::OK, Json(json!({ "instrument": instrument }))))
}

async fn update_instrument(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateInstrumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let existing = ensure_instrument_owner(&state, auth.user_id, id).await?;

    let symbol = payload.symbol.unwrap_or(existing.symbol);
    let name = payload.name.unwrap_or(existing.name);
    let inst_type = payload.instrument_type.unwrap_or(existing.instrument_type);

    sqlx::query("UPDATE instruments SET symbol = ?, name = ?, type = ? WHERE id = ?")
        .bind(&symbol)
        .bind(&name)
        .bind(&inst_type)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    let instrument: Instrument = sqlx::query_as("SELECT * FROM instruments WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(&state, &format!("investment:instruments:{}", auth.user_id)).await;

    Ok((StatusCode::OK, Json(json!({ "instrument": instrument }))))
}

async fn delete_instrument(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    ensure_instrument_owner(&state, auth.user_id, id).await?;

    sqlx::query("DELETE FROM instruments WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(&state, &format!("investment:instruments:{}", auth.user_id)).await;

    Ok(StatusCode::NO_CONTENT)
}

async fn create_tx(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(instrument_id): Path<i32>,
    Json(payload): Json<CreateTxRequest>,
) -> Result<impl IntoResponse, AppError> {
    ensure_instrument_owner(&state, auth.user_id, instrument_id).await?;

    let tx_date = NaiveDate::parse_from_str(
        &payload.transaction_date[..10.min(payload.transaction_date.len())],
        "%Y-%m-%d",
    )
    .map_err(|_| AppError::BadRequest("Invalid transactionDate (expected YYYY-MM-DD)".to_string()))?;

    let res = sqlx::query(
        r#"
        INSERT INTO instrument_tx (instrument_id, type, quantity, price, fee, transaction_date, notes)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(instrument_id)
    .bind(payload.tx_type)
    .bind(format!("{:.8}", payload.quantity))
    .bind(format!("{:.2}", payload.price))
    .bind(format!("{:.2}", payload.fee.unwrap_or(0.0)))
    .bind(tx_date)
    .bind(&payload.notes)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let transaction: InstrumentTx = sqlx::query_as("SELECT * FROM instrument_tx WHERE id = ?")
        .bind(res.last_insert_id() as i32)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(&state, &format!("investment:transactions:{instrument_id}")).await;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "transaction": transaction })),
    ))
}

async fn list_txs(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(instrument_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    ensure_instrument_owner(&state, auth.user_id, instrument_id).await?;

    let cache_key = format!("investment:transactions:{instrument_id}");
    let mut redis = state.redis.clone();
    let db = state.db.clone();

    let transactions = get_or_set_cache(&mut redis, &cache_key, CACHE_TTL_SECS, || async move {
        let rows: Vec<InstrumentTx> = sqlx::query_as(
            "SELECT * FROM instrument_tx WHERE instrument_id = ? ORDER BY transaction_date DESC",
        )
        .bind(instrument_id)
        .fetch_all(&db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
        Ok(rows)
    })
    .await?;

    Ok((
        StatusCode::OK,
        Json(json!({ "transactions": transactions })),
    ))
}

async fn ensure_tx_owner(
    state: &AppState,
    user_id: i32,
    tx_id: i32,
) -> Result<TxWithInstrumentDto, AppError> {
    #[derive(sqlx::FromRow)]
    struct JoinRow {
        id: i32,
        instrument_id: i32,
        tx_type: TxType,
        quantity: Decimal,
        price: Decimal,
        fee: Decimal,
        transaction_date: NaiveDate,
        notes: Option<String>,
        inst_id: i32,
        inst_user_id: i32,
        inst_symbol: String,
        inst_name: String,
        inst_type: String,
    }

    let row = sqlx::query_as::<_, JoinRow>(
        r#"
        SELECT
            t.id, t.instrument_id, t.type AS tx_type, t.quantity, t.price, t.fee, t.transaction_date, t.notes,
            i.id AS inst_id, i.user_id AS inst_user_id, i.symbol AS inst_symbol, i.name AS inst_name, i.type AS inst_type
        FROM instrument_tx t
        INNER JOIN instruments i ON t.instrument_id = i.id
        WHERE t.id = ?
        LIMIT 1
        "#,
    )
    .bind(tx_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?
    .ok_or_else(|| AppError::NotFound("Transaction not found".to_string()))?;

    if row.inst_user_id != user_id {
        return Err(AppError::Forbidden(
            "You don't have access to this transaction".to_string(),
        ));
    }

    Ok(TxWithInstrumentDto {
        id: row.id,
        instrument_id: row.instrument_id,
        tx_type: row.tx_type,
        quantity: row.quantity,
        price: row.price,
        fee: row.fee,
        transaction_date: row.transaction_date,
        notes: row.notes,
        instrument: Instrument {
            id: row.inst_id,
            user_id: row.inst_user_id,
            symbol: row.inst_symbol,
            name: row.inst_name,
            instrument_type: row.inst_type,
        },
    })
}

async fn get_tx(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(tx_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let transaction = ensure_tx_owner(&state, auth.user_id, tx_id).await?;
    Ok((StatusCode::OK, Json(json!({ "transaction": transaction }))))
}

async fn update_tx(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(tx_id): Path<i32>,
    Json(payload): Json<UpdateTxRequest>,
) -> Result<impl IntoResponse, AppError> {
    let existing = ensure_tx_owner(&state, auth.user_id, tx_id).await?;

    let tx_type = payload.tx_type.unwrap_or(existing.tx_type);
    let quantity = payload
        .quantity
        .map(|q| format!("{q:.8}"))
        .unwrap_or_else(|| existing.quantity.to_string());
    let price = payload
        .price
        .map(|p| format!("{p:.2}"))
        .unwrap_or_else(|| existing.price.to_string());
    let fee = payload
        .fee
        .map(|f| format!("{f:.2}"))
        .unwrap_or_else(|| existing.fee.to_string());
    let tx_date = match payload.transaction_date {
        Some(ref d) => NaiveDate::parse_from_str(&d[..10.min(d.len())], "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("Invalid transactionDate".to_string()))?,
        None => existing.transaction_date,
    };
    let notes = payload.notes.or(existing.notes);

    sqlx::query(
        "UPDATE instrument_tx SET type = ?, quantity = ?, price = ?, fee = ?, transaction_date = ?, notes = ? WHERE id = ?",
    )
    .bind(tx_type)
    .bind(&quantity)
    .bind(&price)
    .bind(&fee)
    .bind(tx_date)
    .bind(&notes)
    .bind(tx_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let updated: InstrumentTx = sqlx::query_as("SELECT * FROM instrument_tx WHERE id = ?")
        .bind(tx_id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(
        &state,
        &format!("investment:transactions:{}", existing.instrument_id),
    )
    .await;

    Ok((StatusCode::OK, Json(json!({ "transaction": updated }))))
}

async fn delete_tx(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(tx_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let existing = ensure_tx_owner(&state, auth.user_id, tx_id).await?;

    sqlx::query("DELETE FROM instrument_tx WHERE id = ?")
        .bind(tx_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    del_cache(
        &state,
        &format!("investment:transactions:{}", existing.instrument_id),
    )
    .await;

    Ok(StatusCode::NO_CONTENT)
}

async fn list_recent_transactions(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    #[derive(sqlx::FromRow)]
    struct JoinRow {
        id: i32,
        instrument_id: i32,
        tx_type: TxType,
        quantity: Decimal,
        price: Decimal,
        fee: Decimal,
        transaction_date: NaiveDate,
        notes: Option<String>,
        inst_id: i32,
        inst_user_id: i32,
        inst_symbol: String,
        inst_name: String,
        inst_type: String,
    }

    let rows = sqlx::query_as::<_, JoinRow>(
        r#"
        SELECT
            t.id, t.instrument_id, t.type AS tx_type, t.quantity, t.price, t.fee, t.transaction_date, t.notes,
            i.id AS inst_id, i.user_id AS inst_user_id, i.symbol AS inst_symbol, i.name AS inst_name, i.type AS inst_type
        FROM instrument_tx t
        INNER JOIN instruments i ON t.instrument_id = i.id
        WHERE i.user_id = ?
        ORDER BY t.transaction_date DESC, t.id DESC
        LIMIT 20
        "#,
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let transactions: Vec<TxWithInstrumentDto> = rows
        .into_iter()
        .map(|r| TxWithInstrumentDto {
            id: r.id,
            instrument_id: r.instrument_id,
            tx_type: r.tx_type,
            quantity: r.quantity,
            price: r.price,
            fee: r.fee,
            transaction_date: r.transaction_date,
            notes: r.notes,
            instrument: Instrument {
                id: r.inst_id,
                user_id: r.inst_user_id,
                symbol: r.inst_symbol,
                name: r.inst_name,
                instrument_type: r.inst_type,
            },
        })
        .collect();

    Ok((
        StatusCode::OK,
        Json(json!({ "transactions": transactions })),
    ))
}
