use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, put},
};
use chrono::{Datelike, NaiveDate, Utc};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    db::models::{HealthLog, HealthObligation, HealthProfile},
    error::AppError,
    middlewares::auth::AuthUser,
    state::AppState,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BmiEvaluation {
    bmi: f64,
    category: &'static str,
    label: &'static str,
    is_warning: bool,
    warning_message: String,
    ideal_weight_min: f64,
    ideal_weight_max: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BirthdayDetails {
    age: Option<i32>,
    is_birthday_today: bool,
    days_until_next_birthday: Option<i64>,
    formatted_birth_date: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateHealthProfileRequest {
    birth_date: Option<String>,
    gender: Option<String>,
    blood_type: Option<String>,
    height_cm: f64,
    weight_kg: f64,
    target_weight_kg: Option<f64>,
    allergies: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateHealthLogRequest {
    logged_at: Option<String>,
    weight_kg: f64,
    height_cm: Option<f64>,
    blood_pressure: Option<String>,
    heart_rate: Option<i32>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateObligationRequest {
    title: String,
    category: Option<String>,
    frequency: Option<String>,
    target_count: Option<i32>,
    due_date: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateObligationRequest {
    title: Option<String>,
    category: Option<String>,
    frequency: Option<String>,
    target_count: Option<i32>,
    completed_count: Option<i32>,
    due_date: Option<String>,
    is_completed: Option<bool>,
    notes: Option<String>,
}

fn calculate_bmi(weight_kg: f64, height_cm: f64) -> BmiEvaluation {
    let height_m = height_cm / 100.0;
    let raw_bmi = if height_m > 0.0 {
        weight_kg / (height_m * height_m)
    } else {
        0.0
    };
    let bmi = (raw_bmi * 10.0).round() / 10.0;
    let ideal_weight_min = (18.5 * height_m * height_m * 10.0).round() / 10.0;
    let ideal_weight_max = (24.9 * height_m * height_m * 10.0).round() / 10.0;

    if bmi < 18.5 {
        BmiEvaluation {
            bmi,
            category: "underweight",
            label: "Kurus (Underweight)",
            is_warning: true,
            warning_message: format!(
                "Berat badan Anda di bawah batas ideal ({ideal_weight_min} - {ideal_weight_max} kg). Disarankan menambah asupan nutrisi dan massa otot."
            ),
            ideal_weight_min,
            ideal_weight_max,
        }
    } else if bmi <= 24.9 {
        BmiEvaluation {
            bmi,
            category: "normal",
            label: "Normal (Ideal)",
            is_warning: false,
            warning_message:
                "Berat badan Anda berada dalam rentang ideal dan sehat. Pertahankan pola hidup sehat!"
                    .to_string(),
            ideal_weight_min,
            ideal_weight_max,
        }
    } else if bmi <= 29.9 {
        BmiEvaluation {
            bmi,
            category: "overweight",
            label: "Kelebihan Berat (Overweight)",
            is_warning: true,
            warning_message: format!(
                "Berat badan Anda melebihi rentang ideal ({ideal_weight_min} - {ideal_weight_max} kg). Tingkatkan olahraga rutin dan jaga pola makan seimbang."
            ),
            ideal_weight_min,
            ideal_weight_max,
        }
    } else {
        BmiEvaluation {
            bmi,
            category: "obese",
            label: "Obesitas (Obese)",
            is_warning: true,
            warning_message: format!(
                "BMI Anda berada pada kategori obesitas. Disarankan konsultasi dengan ahli gizi dan targetkan penurunan berat ke kisaran {ideal_weight_min} - {ideal_weight_max} kg."
            ),
            ideal_weight_min,
            ideal_weight_max,
        }
    }
}

fn calculate_birthday_details(birth_date: Option<NaiveDate>) -> BirthdayDetails {
    let Some(birth) = birth_date else {
        return BirthdayDetails {
            age: None,
            is_birthday_today: false,
            days_until_next_birthday: None,
            formatted_birth_date: None,
        };
    };

    let today = Utc::now().date_naive();
    let mut age = today.year() - birth.year();
    if (today.month(), today.day()) < (birth.month(), birth.day()) {
        age -= 1;
    }

    let is_birthday_today = today.month() == birth.month() && today.day() == birth.day();
    let mut next_bday = NaiveDate::from_ymd_opt(today.year(), birth.month(), birth.day())
        .unwrap_or(today);
    if next_bday < today && !is_birthday_today {
        next_bday = NaiveDate::from_ymd_opt(today.year() + 1, birth.month(), birth.day())
            .unwrap_or(today);
    }

    let days_until = if is_birthday_today {
        0
    } else {
        (next_bday - today).num_days()
    };

    BirthdayDetails {
        age: Some(age.max(0)),
        is_birthday_today,
        days_until_next_birthday: Some(days_until),
        formatted_birth_date: Some(birth.format("%Y-%m-%d").to_string()),
    }
}

fn format_profile_response(profile: &HealthProfile) -> serde_json::Value {
    let height = profile.height_cm.to_f64().unwrap_or(170.0);
    let weight = profile.weight_kg.to_f64().unwrap_or(65.0);
    let target = profile.target_weight_kg.and_then(|d| d.to_f64());

    json!({
        "id": profile.id,
        "userId": profile.user_id,
        "birthDate": profile.birth_date,
        "gender": profile.gender,
        "bloodType": profile.blood_type,
        "heightCm": height,
        "weightKg": weight,
        "targetWeightKg": target,
        "allergies": profile.allergies,
        "notes": profile.notes,
        "updatedAt": profile.updated_at,
        "bmiEvaluation": calculate_bmi(weight, height),
        "birthdayDetails": calculate_birthday_details(profile.birth_date),
    })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/profile", get(get_profile).put(update_profile))
        .route("/logs", get(get_logs).post(create_log))
        .route("/logs/{id}", delete(delete_log))
        .route("/obligations", get(get_obligations).post(create_obligation))
        .route(
            "/obligations/{id}",
            put(update_obligation).delete(delete_obligation),
        )
        .route("/obligations/{id}/toggle", patch(toggle_obligation))
}

async fn get_profile(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let existing: Option<HealthProfile> =
        sqlx::query_as("SELECT * FROM health_profiles WHERE user_id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let profile = match existing {
        Some(p) => p,
        None => {
            let res = sqlx::query(
                "INSERT INTO health_profiles (user_id, height_cm, weight_kg) VALUES (?, 170.00, 65.00)",
            )
            .bind(auth.user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

            sqlx::query_as("SELECT * FROM health_profiles WHERE id = ?")
                .bind(res.last_insert_id() as i32)
                .fetch_one(&state.db)
                .await
                .map_err(|e| AppError::Internal(e.into()))?
        }
    };

    Ok((
        StatusCode::OK,
        Json(json!({ "profile": format_profile_response(&profile) })),
    ))
}

async fn update_profile(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<UpdateHealthProfileRequest>,
) -> Result<impl IntoResponse, AppError> {
    let birth_date = payload
        .birth_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| NaiveDate::parse_from_str(&s[..10.min(s.len())], "%Y-%m-%d").ok());

    let height_str = format!("{:.2}", payload.height_cm);
    let weight_str = format!("{:.2}", payload.weight_kg);
    let target_str = payload.target_weight_kg.map(|t| format!("{t:.2}"));

    let existing: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM health_profiles WHERE user_id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    if existing.is_some() {
        sqlx::query(
            r#"
            UPDATE health_profiles
            SET birth_date = ?, gender = ?, blood_type = ?, height_cm = ?, weight_kg = ?,
                target_weight_kg = ?, allergies = ?, notes = ?
            WHERE user_id = ?
            "#,
        )
        .bind(birth_date)
        .bind(&payload.gender)
        .bind(&payload.blood_type)
        .bind(&height_str)
        .bind(&weight_str)
        .bind(&target_str)
        .bind(&payload.allergies)
        .bind(&payload.notes)
        .bind(auth.user_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    } else {
        sqlx::query(
            r#"
            INSERT INTO health_profiles
                (user_id, birth_date, gender, blood_type, height_cm, weight_kg, target_weight_kg, allergies, notes)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(auth.user_id)
        .bind(birth_date)
        .bind(&payload.gender)
        .bind(&payload.blood_type)
        .bind(&height_str)
        .bind(&weight_str)
        .bind(&target_str)
        .bind(&payload.allergies)
        .bind(&payload.notes)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    }

    let bmi_eval = calculate_bmi(payload.weight_kg, payload.height_cm);
    let bmi_str = format!("{:.2}", bmi_eval.bmi);
    sqlx::query(
        "INSERT INTO health_logs (user_id, weight_kg, height_cm, bmi, notes) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(auth.user_id)
    .bind(&weight_str)
    .bind(&height_str)
    .bind(&bmi_str)
    .bind("Pembaruan profil berat badan")
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let profile: HealthProfile =
        sqlx::query_as("SELECT * FROM health_profiles WHERE user_id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_one(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Health profile updated successfully",
            "profile": format_profile_response(&profile)
        })),
    ))
}

async fn get_logs(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let logs: Vec<HealthLog> =
        sqlx::query_as("SELECT * FROM health_logs WHERE user_id = ? ORDER BY logged_at ASC")
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    let formatted: Vec<serde_json::Value> = logs
        .into_iter()
        .map(|l| {
            json!({
                "id": l.id,
                "userId": l.user_id,
                "loggedAt": l.logged_at,
                "weightKg": l.weight_kg.to_f64().unwrap_or(0.0),
                "heightCm": l.height_cm.to_f64().unwrap_or(0.0),
                "bmi": l.bmi.to_f64().unwrap_or(0.0),
                "bloodPressure": l.blood_pressure,
                "heartRate": l.heart_rate,
                "notes": l.notes,
            })
        })
        .collect();

    Ok((StatusCode::OK, Json(json!({ "logs": formatted }))))
}

async fn create_log(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateHealthLogRequest>,
) -> Result<impl IntoResponse, AppError> {
    let height = match payload.height_cm {
        Some(h) => h,
        None => {
            let p: Option<(Decimal,)> =
                sqlx::query_as("SELECT height_cm FROM health_profiles WHERE user_id = ? LIMIT 1")
                    .bind(auth.user_id)
                    .fetch_optional(&state.db)
                    .await
                    .map_err(|e| AppError::Internal(e.into()))?;
            p.and_then(|r| r.0.to_f64()).unwrap_or(170.0)
        }
    };

    let bmi_eval = calculate_bmi(payload.weight_kg, height);
    let logged_at = payload
        .logged_at
        .as_deref()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);

    let weight_str = format!("{:.2}", payload.weight_kg);
    let height_str = format!("{height:.2}");
    let bmi_str = format!("{:.2}", bmi_eval.bmi);

    let res = sqlx::query(
        r#"
        INSERT INTO health_logs (user_id, logged_at, weight_kg, height_cm, bmi, blood_pressure, heart_rate, notes)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(auth.user_id)
    .bind(logged_at)
    .bind(&weight_str)
    .bind(&height_str)
    .bind(&bmi_str)
    .bind(&payload.blood_pressure)
    .bind(payload.heart_rate)
    .bind(&payload.notes)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let log: HealthLog = sqlx::query_as("SELECT * FROM health_logs WHERE id = ?")
        .bind(res.last_insert_id() as i32)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    // Sync current weight/height to profile
    let existing_profile: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM health_profiles WHERE user_id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    if existing_profile.is_some() {
        sqlx::query("UPDATE health_profiles SET weight_kg = ?, height_cm = ? WHERE user_id = ?")
            .bind(&weight_str)
            .bind(&height_str)
            .bind(auth.user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    } else {
        sqlx::query("INSERT INTO health_profiles (user_id, height_cm, weight_kg) VALUES (?, ?, ?)")
            .bind(auth.user_id)
            .bind(&height_str)
            .bind(&weight_str)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Health log created successfully",
            "log": {
                "id": log.id,
                "userId": log.user_id,
                "loggedAt": log.logged_at,
                "weightKg": log.weight_kg.to_f64().unwrap_or(0.0),
                "heightCm": log.height_cm.to_f64().unwrap_or(0.0),
                "bmi": log.bmi.to_f64().unwrap_or(0.0),
                "bloodPressure": log.blood_pressure,
                "heartRate": log.heart_rate,
                "notes": log.notes,
            }
        })),
    ))
}

async fn delete_log(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let existing: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM health_logs WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    if existing.is_none() {
        return Err(AppError::NotFound(
            "Log kesehatan tidak ditemukan".to_string(),
        ));
    }

    sqlx::query("DELETE FROM health_logs WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({ "message": "Health log deleted successfully" })),
    ))
}

async fn get_obligations(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let obligations: Vec<HealthObligation> = sqlx::query_as(
        "SELECT * FROM health_obligations WHERE user_id = ? ORDER BY is_completed ASC, due_date ASC, created_at DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::OK, Json(json!({ "obligations": obligations }))))
}

async fn create_obligation(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateObligationRequest>,
) -> Result<impl IntoResponse, AppError> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::BadRequest("Title is required".to_string()));
    }

    let due_date = payload
        .due_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| NaiveDate::parse_from_str(&s[..10.min(s.len())], "%Y-%m-%d").ok());

    let res = sqlx::query(
        r#"
        INSERT INTO health_obligations (user_id, title, category, frequency, target_count, completed_count, due_date, notes)
        VALUES (?, ?, ?, ?, ?, 0, ?, ?)
        "#,
    )
    .bind(auth.user_id)
    .bind(&title)
    .bind(payload.category.as_deref().unwrap_or("routine"))
    .bind(payload.frequency.as_deref().unwrap_or("once"))
    .bind(payload.target_count.unwrap_or(1))
    .bind(due_date)
    .bind(&payload.notes)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let obligation: HealthObligation =
        sqlx::query_as("SELECT * FROM health_obligations WHERE id = ?")
            .bind(res.last_insert_id() as i32)
            .fetch_one(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Health obligation created successfully",
            "obligation": obligation
        })),
    ))
}

async fn update_obligation(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateObligationRequest>,
) -> Result<impl IntoResponse, AppError> {
    let existing: HealthObligation =
        sqlx::query_as("SELECT * FROM health_obligations WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| {
                AppError::NotFound("Kewajiban kesehatan tidak ditemukan".to_string())
            })?;

    let title = payload
        .title
        .map(|t| t.trim().to_string())
        .unwrap_or(existing.title);
    let category = payload.category.unwrap_or(existing.category);
    let frequency = payload.frequency.unwrap_or(existing.frequency);
    let target_count = payload.target_count.unwrap_or(existing.target_count);
    let completed_count = payload.completed_count.unwrap_or(existing.completed_count);
    let due_date = match payload.due_date {
        Some(ref s) if !s.is_empty() => {
            NaiveDate::parse_from_str(&s[..10.min(s.len())], "%Y-%m-%d").ok()
        }
        Some(_) => None,
        None => existing.due_date,
    };
    let is_completed = payload.is_completed.unwrap_or(existing.is_completed);
    let completed_at = match payload.is_completed {
        Some(true) => Some(Utc::now()),
        Some(false) => None,
        None => existing.completed_at,
    };
    let notes = payload.notes.or(existing.notes);

    sqlx::query(
        r#"
        UPDATE health_obligations
        SET title = ?, category = ?, frequency = ?, target_count = ?, completed_count = ?,
            due_date = ?, is_completed = ?, completed_at = ?, notes = ?
        WHERE id = ?
        "#,
    )
    .bind(title)
    .bind(category)
    .bind(frequency)
    .bind(target_count)
    .bind(completed_count)
    .bind(due_date)
    .bind(is_completed)
    .bind(completed_at)
    .bind(notes)
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let updated: HealthObligation = sqlx::query_as("SELECT * FROM health_obligations WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Health obligation updated successfully",
            "obligation": updated
        })),
    ))
}

async fn toggle_obligation(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let existing: HealthObligation =
        sqlx::query_as("SELECT * FROM health_obligations WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| {
                AppError::NotFound("Kewajiban kesehatan tidak ditemukan".to_string())
            })?;

    let new_completed = !existing.is_completed;
    let completed_at = if new_completed { Some(Utc::now()) } else { None };
    let completed_count = if new_completed {
        existing.target_count
    } else {
        0
    };

    sqlx::query(
        "UPDATE health_obligations SET is_completed = ?, completed_at = ?, completed_count = ? WHERE id = ?",
    )
    .bind(new_completed)
    .bind(completed_at)
    .bind(completed_count)
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let updated: HealthObligation = sqlx::query_as("SELECT * FROM health_obligations WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Health obligation status toggled",
            "obligation": updated
        })),
    ))
}

async fn delete_obligation(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let existing: Option<(i32,)> =
        sqlx::query_as("SELECT id FROM health_obligations WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    if existing.is_none() {
        return Err(AppError::NotFound(
            "Kewajiban kesehatan tidak ditemukan".to_string(),
        ));
    }

    sqlx::query("DELETE FROM health_obligations WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({ "message": "Health obligation deleted successfully" })),
    ))
}
