use axum::{
    extract::{Extension, Multipart, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::{
    auth::models::AuthUser,
    errors::{require_write, AppError},
    models::{ImageResponse, ItemImage},
    services::image as img_service,
    state::AppState,
};

pub async fn upload(
    State(AppState { pool, config }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(item_id): Path<String>,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let exists: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM items WHERE id = ?", item_id)
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("Item {} not found", item_id)));
    }

    let saved =
        img_service::save_image(&config.data_dir, &item_id, config.max_image_mb, multipart).await?;

    let id = uuid::Uuid::new_v4().to_string();
    let is_primary_count: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM item_images WHERE item_id = ?",
        item_id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;
    let is_primary = (is_primary_count == 0) as i64;

    // Auto-assign sort_order = MAX(sort_order) + 1 for this item
    let next_order: i64 = sqlx::query_scalar!(
        "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM item_images WHERE item_id = ?",
        item_id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    sqlx::query!(
        "INSERT INTO item_images (id, item_id, filename, thumb_filename, is_primary, sort_order) VALUES (?,?,?,?,?,?)",
        id, item_id, saved.filename, saved.thumb_filename, is_primary, next_order
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let img = sqlx::query_as!(
        ItemImage,
        r#"SELECT id as "id!", item_id as "item_id!", filename as "filename!", thumb_filename, is_primary as "is_primary!", sort_order as "sort_order!", uploaded_at as "uploaded_at!" FROM item_images WHERE id = ?"#,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok((
        StatusCode::CREATED,
        Json(ImageResponse {
            url: format!("/images/{}/{}", item_id, img.filename),
            thumb_url: img
                .thumb_filename
                .as_ref()
                .map(|t| format!("/images/{}/{}", item_id, t)),
            id: img.id,
            filename: img.filename,
            thumb_filename: img.thumb_filename,
            is_primary: img.is_primary != 0,
            sort_order: img.sort_order,
            uploaded_at: img.uploaded_at,
        }),
    ))
}

pub async fn delete(
    State(AppState { pool, config }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path((item_id, image_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let img = sqlx::query_as!(
        ItemImage,
        r#"SELECT id as "id!", item_id as "item_id!", filename as "filename!", thumb_filename, is_primary as "is_primary!", sort_order as "sort_order!", uploaded_at as "uploaded_at!" FROM item_images WHERE id = ? AND item_id = ?"#,
        image_id, item_id
    )
    .fetch_optional(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Image {} not found", image_id)))?;

    let was_primary = img.is_primary != 0;

    // Commit the DB changes first; file removal after. That way a failed unlink
    // leaves an orphaned file (recoverable) rather than a live DB row with no file.
    let mut tx = pool.begin().await.map_err(AppError::DatabaseError)?;

    sqlx::query!("DELETE FROM item_images WHERE id = ?", image_id)
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;

    // If the deleted image was primary, promote the next remaining image
    if was_primary {
        let next_id = sqlx::query_scalar!(
            r#"SELECT id as "id!" FROM item_images WHERE item_id = ? ORDER BY sort_order LIMIT 1"#,
            item_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;

        if let Some(next) = next_id {
            sqlx::query!("UPDATE item_images SET is_primary = 1 WHERE id = ?", next)
                .execute(&mut *tx)
                .await
                .map_err(AppError::DatabaseError)?;
        }
    }

    tx.commit().await.map_err(AppError::DatabaseError)?;

    // Remove files after the transaction is committed. Log failures but don't
    // surface them as errors — the record is already gone, a stale file is harmless.
    let base = config.data_dir.join("images").join(&item_id);
    if let Err(e) = tokio::fs::remove_file(base.join(&img.filename)).await {
        tracing::warn!("Failed to delete image file {}: {}", img.filename, e);
    }
    if let Some(thumb) = &img.thumb_filename {
        if let Err(e) = tokio::fs::remove_file(base.join(thumb)).await {
            tracing::warn!("Failed to delete thumbnail file {}: {}", thumb, e);
        }
    }

    // Remove the item's image directory if it is now empty.
    // `remove_dir` is a no-op when the dir still has files, and returns NotFound
    // if it was already gone — both cases are fine to ignore.
    if let Err(e) = tokio::fs::remove_dir(&base).await {
        if e.kind() != std::io::ErrorKind::NotFound
            && e.kind() != std::io::ErrorKind::DirectoryNotEmpty
        {
            tracing::warn!("Failed to remove image dir {:?}: {}", base, e);
        }
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_primary(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path((item_id, image_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let exists: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM item_images WHERE id = ? AND item_id = ?",
        image_id,
        item_id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    if exists == 0 {
        return Err(AppError::NotFound(format!("Image {} not found", image_id)));
    }

    // H3: single atomic UPDATE instead of two statements (no transient zero-primary state)
    let mut tx = pool.begin().await.map_err(AppError::DatabaseError)?;
    sqlx::query!(
        "UPDATE item_images SET is_primary = (id = ?) WHERE item_id = ?",
        image_id,
        item_id
    )
    .execute(&mut *tx)
    .await
    .map_err(AppError::DatabaseError)?;
    tx.commit().await.map_err(AppError::DatabaseError)?;

    Ok(StatusCode::NO_CONTENT)
}

// #47 — reorder images
#[derive(Debug, Deserialize)]
pub struct ReorderEntry {
    pub id: String,
    pub sort_order: i64,
}

pub async fn reorder(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(item_id): Path<String>,
    Json(body): Json<Vec<ReorderEntry>>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let exists: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM items WHERE id = ?", item_id)
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("Item {} not found", item_id)));
    }

    for entry in &body {
        sqlx::query!(
            "UPDATE item_images SET sort_order = ? WHERE id = ? AND item_id = ?",
            entry.sort_order,
            entry.id,
            item_id
        )
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    }

    Ok(StatusCode::NO_CONTENT)
}
