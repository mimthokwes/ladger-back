use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header::CACHE_CONTROL},
    response::IntoResponse,
    routing::{get, patch, post},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use serde_json::json;
use validator::Validate;

use crate::{
    db::models::Role,
    error::AppError,
    middlewares::auth::AuthUser,
    state::AppState,
    utils::jwt::{TOKEN_COOKIE_NAME, sign_token},
};

const BCRYPT_COST: u32 = 10;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUserDto {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub role: Role,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 255))]
    pub name: String,
    #[validate(email, length(max = 255))]
    pub email: String,
    #[validate(length(min = 8, max = 72))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 1))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 2, max = 255))]
    pub name: Option<String>,
    #[validate(length(min = 8, max = 72))]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleAuthRequest {
    pub credential: Option<String>,
    pub token: Option<String>,
    pub email: Option<String>,
    pub name: Option<String>,
}

fn build_auth_cookie(token: String) -> Cookie<'static> {
    let is_prod = std::env::var("NODE_ENV").as_deref() == Ok("production");
    Cookie::build((TOKEN_COOKIE_NAME, token))
        .http_only(true)
        .secure(is_prod)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::days(7))
        .build()
}

fn clear_auth_cookie() -> Cookie<'static> {
    let is_prod = std::env::var("NODE_ENV").as_deref() == Ok("production");
    Cookie::build((TOKEN_COOKIE_NAME, ""))
        .http_only(true)
        .secure(is_prod)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::seconds(0))
        .build()
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/google", post(google_auth))
        .route("/me", get(get_me))
        .route("/profile", patch(update_profile))
        .route("/logout", post(logout))
}

async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload
        .validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let existing: Option<(i32,)> = sqlx::query_as("SELECT id FROM users WHERE email = ? LIMIT 1")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    if existing.is_some() {
        return Err(AppError::Conflict("Email is already registered".to_string()));
    }

    let password_hash = bcrypt::hash(&payload.password, BCRYPT_COST)
        .map_err(|e| AppError::Internal(e.into()))?;

    let res = sqlx::query(
        "INSERT INTO users (name, email, password_hash, role) VALUES (?, ?, ?, 'user')",
    )
    .bind(&payload.name)
    .bind(&payload.email)
    .bind(&password_hash)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let user_id = res.last_insert_id() as i32;
    let user = sqlx::query_as::<_, (i32, String, String, Role)>(
        "SELECT id, name, email, role FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let dto = AuthUserDto {
        id: user.0,
        name: user.1,
        email: user.2,
        role: user.3,
    };

    let token = sign_token(dto.id, dto.role, &state.config.jwt_secret)
        .map_err(|e| AppError::Internal(e.into()))?;

    let jar = jar.add(build_auth_cookie(token));
    Ok((StatusCode::CREATED, jar, Json(json!({ "user": dto }))))
}

async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    payload
        .validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let row = sqlx::query_as::<_, (i32, String, String, String, Role)>(
        "SELECT id, name, email, password_hash, role FROM users WHERE email = ? LIMIT 1",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?
    .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

    let valid = bcrypt::verify(&payload.password, &row.3)
        .map_err(|e| AppError::Internal(e.into()))?;
    if !valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    let dto = AuthUserDto {
        id: row.0,
        name: row.1,
        email: row.2,
        role: row.4,
    };

    let token = sign_token(dto.id, dto.role, &state.config.jwt_secret)
        .map_err(|e| AppError::Internal(e.into()))?;

    let jar = jar.add(build_auth_cookie(token));
    Ok((StatusCode::OK, jar, Json(json!({ "user": dto }))))
}

#[derive(Debug, Deserialize)]
struct GooglePayload {
    email: Option<String>,
    name: Option<String>,
}

fn decode_jwt_payload_fallback(jwt: &str) -> Option<GooglePayload> {
    let parts: Vec<&str> = jwt.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let decoded = URL_SAFE_NO_PAD
        .decode(parts[1])
        .or_else(|_| base64::engine::general_purpose::STANDARD.decode(parts[1]))
        .ok()?;
    serde_json::from_slice(&decoded).ok()
}

async fn google_auth(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<GoogleAuthRequest>,
) -> Result<impl IntoResponse, AppError> {
    let mut email = payload.email;
    let mut name = payload.name;

    if let Some(ref cred) = payload.credential {
        let url = format!("https://oauth2.googleapis.com/tokeninfo?id_token={cred}");
        if let Ok(resp) = state.http.get(&url).send().await
            && resp.status().is_success()
            && let Ok(info) = resp.json::<GooglePayload>().await
        {
            if info.email.is_some() {
                email = info.email;
                if info.name.is_some() {
                    name = info.name;
                }
            }
        } else if let Some(info) = decode_jwt_payload_fallback(cred)
            && info.email.is_some()
        {
            email = info.email;
            if info.name.is_some() {
                name = info.name;
            }
        }
    } else if let Some(ref access_token) = payload.token
        && let Ok(resp) = state
            .http
            .get("https://www.googleapis.com/oauth2/v3/userinfo")
            .bearer_auth(access_token)
            .send()
            .await
        && resp.status().is_success()
        && let Ok(info) = resp.json::<GooglePayload>().await
        && info.email.is_some()
    {
        email = info.email;
        if info.name.is_some() {
            name = info.name;
        }
    }

    let email = email.ok_or_else(|| {
        AppError::BadRequest("Gagal memverifikasi akun Google.".to_string())
    })?;

    let existing = sqlx::query_as::<_, (i32, String, String, Role)>(
        "SELECT id, name, email, role FROM users WHERE email = ? LIMIT 1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let dto = if let Some(u) = existing {
        AuthUserDto {
            id: u.0,
            name: u.1,
            email: u.2,
            role: u.3,
        }
    } else {
        let fallback_name = name
            .unwrap_or_else(|| email.split('@').next().unwrap_or("Pengguna Google").to_string());
        let random_pw = format!("G_{}_Secure!", uuid::Uuid::new_v4());
        let password_hash = bcrypt::hash(&random_pw, BCRYPT_COST)
            .map_err(|e| AppError::Internal(e.into()))?;

        let res = sqlx::query(
            "INSERT INTO users (name, email, password_hash, role) VALUES (?, ?, ?, 'user')",
        )
        .bind(&fallback_name)
        .bind(&email)
        .bind(&password_hash)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

        let user_id = res.last_insert_id() as i32;
        AuthUserDto {
            id: user_id,
            name: fallback_name,
            email,
            role: Role::User,
        }
    };

    let token = sign_token(dto.id, dto.role, &state.config.jwt_secret)
        .map_err(|e| AppError::Internal(e.into()))?;

    let jar = jar.add(build_auth_cookie(token));
    Ok((StatusCode::OK, jar, Json(json!({ "user": dto }))))
}

async fn get_me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = sqlx::query_as::<_, (i32, String, String, Role)>(
        "SELECT id, name, email, role FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let dto = AuthUserDto {
        id: user.0,
        name: user.1,
        email: user.2,
        role: user.3,
    };

    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));

    Ok((StatusCode::OK, headers, Json(json!({ "user": dto }))))
}

async fn update_profile(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<impl IntoResponse, AppError> {
    if payload.name.is_none() && payload.password.is_none() {
        return Err(AppError::BadRequest(
            "At least one of name or password must be provided".to_string(),
        ));
    }
    payload
        .validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let existing = sqlx::query_as::<_, (i32, String, String, Role)>(
        "SELECT id, name, email, role FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if let Some(ref name) = payload.name {
        sqlx::query("UPDATE users SET name = ? WHERE id = ?")
            .bind(name)
            .bind(auth.user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    if let Some(ref password) = payload.password {
        let hash =
            bcrypt::hash(password, BCRYPT_COST).map_err(|e| AppError::Internal(e.into()))?;
        sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(&hash)
            .bind(auth.user_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    let dto = AuthUserDto {
        id: existing.0,
        name: payload.name.unwrap_or(existing.1),
        email: existing.2,
        role: existing.3,
    };

    Ok((StatusCode::OK, Json(json!({ "user": { "user": dto } }))))
}

async fn logout(_auth: AuthUser, jar: CookieJar) -> impl IntoResponse {
    let jar = jar.add(clear_auth_cookie());
    (StatusCode::OK, jar, Json(json!({ "message": "Logged out" })))
}
