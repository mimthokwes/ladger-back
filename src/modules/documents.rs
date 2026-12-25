use std::path::Path;

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path as AxumPath, Query, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE},
    },
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::storage::{ALLOWED_MIME_TYPES, MAX_FILE_SIZE_BYTES},
    db::models::{Document, DocumentCategory},
    error::AppError,
    middlewares::auth::AuthUser,
    state::AppState,
    utils::{
        crypto::{encrypt_file_in_place, read_decrypted_file},
        storage::{
            build_relative_document_path, ensure_dir_exists, resolve_absolute_document_path,
        },
    },
};

#[derive(Debug, Deserialize)]
pub struct ListDocumentsQuery {
    pub category: Option<DocumentCategory>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(upload_document).get(list_documents))
        .route(
            "/{id}",
            get(get_document)
                .patch(update_document)
                .delete(delete_document),
        )
        .route("/{id}/download", get(download_document))
        .layer(DefaultBodyLimit::max(MAX_FILE_SIZE_BYTES + 1024 * 1024))
}

async fn upload_document(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut title: Option<String> = None;
    let mut description: Option<String> = None;
    let mut category: Option<DocumentCategory> = None;
    let mut file_data: Option<(String, String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart payload: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "title" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                title = Some(text);
            }
            "description" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                if !text.is_empty() {
                    description = Some(text);
                }
            }
            "category" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                let parsed: DocumentCategory = serde_json::from_value(json!(text))
                    .map_err(|_| AppError::BadRequest("Invalid document category".to_string()))?;
                category = Some(parsed);
            }
            "file" => {
                let orig_name = field
                    .file_name()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "file".to_string());
                let mime = field
                    .content_type()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "application/octet-stream".to_string());
                if !ALLOWED_MIME_TYPES.contains(&mime.as_str()) {
                    return Err(AppError::UnsupportedMediaType(
                        "Unsupported file type".to_string(),
                    ));
                }
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                if bytes.len() > MAX_FILE_SIZE_BYTES {
                    return Err(AppError::PayloadTooLarge(
                        "File too large (max 10MB)".to_string(),
                    ));
                }
                file_data = Some((orig_name, mime, bytes.to_vec()));
            }
            _ => {}
        }
    }

    let (orig_name, mime_type, bytes) =
        file_data.ok_or_else(|| AppError::BadRequest("No file uploaded".to_string()))?;

    let title = title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.len() <= 255)
        .ok_or_else(|| AppError::BadRequest("Title is required (1-255 chars)".to_string()))?;

    let category =
        category.ok_or_else(|| AppError::BadRequest("Category is required".to_string()))?;

    let ext = Path::new(&orig_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let stored_filename = format!("{}{}", Uuid::new_v4(), ext);
    let relative_path = build_relative_document_path(auth.user_id, &stored_filename);
    let relative_path_str = relative_path.to_string_lossy().to_string();
    let abs_path = resolve_absolute_document_path(&relative_path_str);

    if let Some(parent) = abs_path.parent() {
        ensure_dir_exists(parent)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
    }

    let file_size = bytes.len() as i32;
    tokio::fs::write(&abs_path, &bytes)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    encrypt_file_in_place(&abs_path, &state.master_key)
        .await
        .map_err(AppError::Internal)?;

    let res = sqlx::query(
        r#"
        INSERT INTO documents
            (user_id, title, description, category, original_filename, stored_filename, file_path, mime_type, size)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(auth.user_id)
    .bind(&title)
    .bind(&description)
    .bind(category)
    .bind(&orig_name)
    .bind(&stored_filename)
    .bind(&relative_path_str)
    .bind(&mime_type)
    .bind(file_size)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let doc: Document = sqlx::query_as("SELECT * FROM documents WHERE id = ?")
        .bind(res.last_insert_id() as i32)
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::CREATED, Json(json!({ "document": doc }))))
}

async fn list_documents(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListDocumentsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * limit;

    let (items, total): (Vec<Document>, i64) = if let Some(cat) = query.category {
        let items = sqlx::query_as(
            "SELECT * FROM documents WHERE user_id = ? AND category = ? ORDER BY uploaded_at DESC LIMIT ? OFFSET ?",
        )
        .bind(auth.user_id)
        .bind(cat)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

        let (total,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM documents WHERE user_id = ? AND category = ?")
                .bind(auth.user_id)
                .bind(cat)
                .fetch_one(&state.db)
                .await
                .map_err(|e| AppError::Internal(e.into()))?;

        (items, total)
    } else {
        let items = sqlx::query_as(
            "SELECT * FROM documents WHERE user_id = ? ORDER BY uploaded_at DESC LIMIT ? OFFSET ?",
        )
        .bind(auth.user_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

        let (total,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM documents WHERE user_id = ?")
                .bind(auth.user_id)
                .fetch_one(&state.db)
                .await
                .map_err(|e| AppError::Internal(e.into()))?;

        (items, total)
    };

    Ok((
        StatusCode::OK,
        Json(json!({
            "items": items,
            "total": total,
            "page": page,
            "limit": limit
        })),
    ))
}

async fn get_document(
    State(state): State<AppState>,
    auth: AuthUser,
    AxumPath(id): AxumPath<i32>,
) -> Result<impl IntoResponse, AppError> {
    let doc: Document =
        sqlx::query_as("SELECT * FROM documents WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::NotFound("Document not found".to_string()))?;

    Ok((StatusCode::OK, Json(json!({ "document": doc }))))
}

async fn download_document(
    State(state): State<AppState>,
    auth: AuthUser,
    AxumPath(id): AxumPath<i32>,
) -> Result<impl IntoResponse, AppError> {
    let doc: Document =
        sqlx::query_as("SELECT * FROM documents WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::NotFound("Document not found".to_string()))?;

    let abs_path = resolve_absolute_document_path(&doc.file_path);
    let decrypted = read_decrypted_file(&abs_path, &state.master_key)
        .await
        .map_err(AppError::Internal)?;

    let mut headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&format!(
        "attachment; filename=\"{}\"",
        doc.original_filename.replace('"', "_")
    )) {
        headers.insert(CONTENT_DISPOSITION, val);
    }
    if let Ok(val) = HeaderValue::from_str(&doc.mime_type) {
        headers.insert(CONTENT_TYPE, val);
    }
    if let Ok(val) = HeaderValue::from_str(&decrypted.len().to_string()) {
        headers.insert(CONTENT_LENGTH, val);
    }

    Ok((StatusCode::OK, headers, Body::from(decrypted)))
}

#[derive(Debug, Deserialize)]
pub struct DeleteDocumentRequest {
    pub password: String,
}

async fn delete_document(
    State(state): State<AppState>,
    auth: AuthUser,
    AxumPath(id): AxumPath<i32>,
    Json(payload): Json<DeleteDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    if payload.password.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Password is required to delete a document".to_string(),
        ));
    }

    let (password_hash,): (String,) =
        sqlx::query_as("SELECT password_hash FROM users WHERE id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    let valid = bcrypt::verify(&payload.password, &password_hash)
        .map_err(|e| AppError::Internal(e.into()))?;
    if !valid {
        return Err(AppError::Unauthorized("Invalid password".to_string()));
    }

    let doc: Document =
        sqlx::query_as("SELECT * FROM documents WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::NotFound("Document not found".to_string()))?;

    let abs_path = resolve_absolute_document_path(&doc.file_path);
    let _ = tokio::fs::remove_file(abs_path).await;

    sqlx::query("DELETE FROM documents WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    Ok((
        StatusCode::OK,
        Json(json!({ "message": "Document deleted", "document": doc })),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDocumentRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub category: Option<DocumentCategory>,
}

async fn update_document(
    State(state): State<AppState>,
    auth: AuthUser,
    AxumPath(id): AxumPath<i32>,
    Json(payload): Json<UpdateDocumentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let doc: Document =
        sqlx::query_as("SELECT * FROM documents WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .ok_or_else(|| AppError::NotFound("Document not found".to_string()))?;

    let new_title = match payload.title {
        Some(t) => {
            let trimmed = t.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::BadRequest("Title is required".to_string()));
            }
            trimmed
        }
        None => doc.title,
    };

    let new_description = match payload.description {
        Some(d) => {
            let trimmed = d.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        None => doc.description,
    };

    let new_category = payload.category.unwrap_or(doc.category);

    sqlx::query(
        "UPDATE documents SET title = ?, description = ?, category = ? WHERE id = ? AND user_id = ?",
    )
    .bind(&new_title)
    .bind(&new_description)
    .bind(new_category)
    .bind(id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.into()))?;

    let updated: Document =
        sqlx::query_as("SELECT * FROM documents WHERE id = ? AND user_id = ? LIMIT 1")
            .bind(id)
            .bind(auth.user_id)
            .fetch_one(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    Ok((StatusCode::OK, Json(json!({ "document": updated }))))
}
