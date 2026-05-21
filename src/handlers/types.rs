use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use validator::Validate;

use crate::{
    auth::models::AuthUser,
    db::DbPool,
    errors::{require_write, AppError},
    models::{CreateItemTypeRequest, ItemType, UpdateItemTypeRequest},
    state::AppState,
};

async fn fetch_type(pool: &DbPool, id: &str) -> Result<ItemType, AppError> {
    sqlx::query_as!(
        ItemType,
        r#"SELECT id as "id!", name as "name!", slug as "slug!", icon, color, sort_order as "sort_order!", created_at as "created_at!" FROM item_types WHERE id = ?"#,
        id
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Type {} not found", id)))
}

pub async fn list(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let types = sqlx::query_as!(
        ItemType,
        r#"SELECT id as "id!", name as "name!", slug as "slug!", icon, color, sort_order as "sort_order!", created_at as "created_at!" FROM item_types ORDER BY sort_order, name"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(types))
}

pub async fn get(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(fetch_type(&pool, &id).await?))
}

pub async fn create(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateItemTypeRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let id = uuid::Uuid::new_v4().to_string();
    let sort_order = body.sort_order.unwrap_or(0);

    sqlx::query!(
        "INSERT INTO item_types (id, name, slug, icon, color, sort_order) VALUES (?, ?, ?, ?, ?, ?)",
        id, body.name, body.slug, body.icon, body.color, sort_order
    )
    .execute(&pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.message().contains("UNIQUE") => {
            AppError::Conflict("Type name or slug already exists".to_string())
        }
        _ => AppError::DatabaseError(e),
    })?;

    Ok((StatusCode::CREATED, Json(fetch_type(&pool, &id).await?)))
}

pub async fn update(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(body): Json<UpdateItemTypeRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let existing = fetch_type(&pool, &id).await?;
    let name = body.name.unwrap_or(existing.name);
    let icon = body.icon.or(existing.icon);
    let color = body.color.or(existing.color);
    let sort_order = body.sort_order.unwrap_or(existing.sort_order);

    sqlx::query!(
        "UPDATE item_types SET name=?, icon=?, color=?, sort_order=? WHERE id=?",
        name,
        icon,
        color,
        sort_order,
        id
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(fetch_type(&pool, &id).await?))
}

pub async fn delete(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let result = sqlx::query!("DELETE FROM item_types WHERE id = ?", id)
        .execute(&pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db) if db.message().contains("FOREIGN KEY") => {
                AppError::Conflict("Cannot delete type with existing items".to_string())
            }
            _ => AppError::DatabaseError(e),
        })?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Type {} not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}
