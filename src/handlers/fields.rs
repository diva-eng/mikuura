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
    models::{CreateFieldRequest, ItemTypeField, UpdateFieldRequest},
    state::AppState,
};

async fn fetch_field(
    pool: &DbPool,
    field_id: &str,
    type_id: &str,
) -> Result<ItemTypeField, AppError> {
    sqlx::query_as!(
        ItemTypeField,
        r#"SELECT id as "id!", type_id as "type_id!", key as "key!", label as "label!", field_type as "field_type!", options, required as "required!", sort_order as "sort_order!" FROM item_type_fields WHERE id = ? AND type_id = ?"#,
        field_id, type_id
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Field {} not found", field_id)))
}

pub async fn list(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(type_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let fields = sqlx::query_as!(
        ItemTypeField,
        r#"SELECT id as "id!", type_id as "type_id!", key as "key!", label as "label!", field_type as "field_type!", options, required as "required!", sort_order as "sort_order!" FROM item_type_fields WHERE type_id = ? ORDER BY sort_order"#,
        type_id
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(fields))
}

pub async fn create(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(type_id): Path<String>,
    Json(body): Json<CreateFieldRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    // C6: must match the frontend fieldTypes list exactly
    let valid_types = [
        "text",
        "number",
        "select",
        "multi-select",
        "date",
        "bool",
        "textarea",
        "url",
        "color",
    ];
    if !valid_types.contains(&body.field_type.as_str()) {
        return Err(AppError::Conflict(format!(
            "Invalid field_type '{}'. Must be one of: {:?}",
            body.field_type, valid_types
        )));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let required = body.required.unwrap_or(false) as i64;
    let sort_order = body.sort_order.unwrap_or(0);
    let options = body
        .options
        .map(|o| serde_json::to_string(&o).unwrap_or_default());

    sqlx::query!(
        "INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES (?,?,?,?,?,?,?,?)",
        id, type_id, body.key, body.label, body.field_type, options, required, sort_order
    )
    .execute(&pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.message().contains("UNIQUE") => {
            AppError::Conflict(format!("Field key '{}' already exists on this type", body.key))
        }
        _ => AppError::DatabaseError(e),
    })?;

    Ok((
        StatusCode::CREATED,
        Json(fetch_field(&pool, &id, &type_id).await?),
    ))
}

pub async fn update(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path((type_id, field_id)): Path<(String, String)>,
    Json(body): Json<UpdateFieldRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let existing = fetch_field(&pool, &field_id, &type_id).await?;
    let label = body.label.unwrap_or(existing.label);
    let required = body.required.map(|r| r as i64).unwrap_or(existing.required);
    let sort_order = body.sort_order.unwrap_or(existing.sort_order);
    let options = body
        .options
        .map(|o| serde_json::to_string(&o).unwrap_or_default())
        .or(existing.options);

    sqlx::query!(
        "UPDATE item_type_fields SET label=?, options=?, required=?, sort_order=? WHERE id=?",
        label,
        options,
        required,
        sort_order,
        field_id
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(fetch_field(&pool, &field_id, &type_id).await?))
}

pub async fn delete(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path((type_id, field_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let result = sqlx::query!(
        "DELETE FROM item_type_fields WHERE id = ? AND type_id = ?",
        field_id,
        type_id
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Field {} not found", field_id)));
    }
    Ok(StatusCode::NO_CONTENT)
}
