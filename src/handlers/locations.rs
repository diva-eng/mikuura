use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use std::collections::HashMap;

use crate::{
    auth::models::AuthUser,
    db::DbPool,
    errors::{require_write, AppError},
    state::AppState,
};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct Location {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub code: Option<String>,
    pub notes: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LocationTree {
    #[serde(flatten)]
    pub location: Location,
    pub children: Vec<LocationTree>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateLocationRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    pub parent_id: Option<String>,
    pub code: Option<String>,
    pub notes: Option<String>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateLocationRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: Option<String>,
    pub parent_id: Option<String>,
    pub code: Option<String>,
    pub notes: Option<String>,
    pub sort_order: Option<i64>,
}

pub async fn list(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let all = sqlx::query_as!(
        Location,
        r#"SELECT id as "id!", parent_id, name as "name!", code, notes, sort_order as "sort_order!", created_at as "created_at!", updated_at as "updated_at!" FROM locations ORDER BY sort_order, name"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(all))
}

pub async fn tree(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let all = sqlx::query_as!(
        Location,
        r#"SELECT id as "id!", parent_id, name as "name!", code, notes, sort_order as "sort_order!", created_at as "created_at!", updated_at as "updated_at!" FROM locations ORDER BY sort_order, name"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(build_tree(all)))
}

// L3: HashMap-based tree build — groups by parent_id once, then recurses without cloning the full vec
fn build_tree(all: Vec<Location>) -> Vec<LocationTree> {
    let mut by_parent: HashMap<Option<String>, Vec<Location>> = HashMap::new();
    for loc in all {
        by_parent
            .entry(loc.parent_id.clone())
            .or_default()
            .push(loc);
    }
    build_tree_from_map(&by_parent, None)
}

fn build_tree_from_map(
    map: &HashMap<Option<String>, Vec<Location>>,
    parent: Option<&str>,
) -> Vec<LocationTree> {
    let key = parent.map(String::from);
    match map.get(&key) {
        None => vec![],
        Some(children) => {
            let mut result: Vec<LocationTree> = children
                .iter()
                .map(|l| LocationTree {
                    children: build_tree_from_map(map, Some(&l.id)),
                    location: l.clone(),
                })
                .collect();
            result.sort_by_key(|t| t.location.sort_order);
            result
        }
    }
}

pub async fn create(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateLocationRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let id = uuid::Uuid::new_v4().to_string();
    let sort_order = body.sort_order.unwrap_or(0);

    sqlx::query!(
        "INSERT INTO locations (id, parent_id, name, code, notes, sort_order) VALUES (?,?,?,?,?,?)",
        id,
        body.parent_id,
        body.name,
        body.code,
        body.notes,
        sort_order
    )
    .execute(&pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.message().contains("UNIQUE") => {
            AppError::Conflict(format!(
                "Location code '{}' already exists",
                body.code.as_deref().unwrap_or("")
            ))
        }
        _ => AppError::DatabaseError(e),
    })?;

    let loc = fetch_location(&pool, &id).await?;
    Ok((StatusCode::CREATED, Json(loc)))
}

pub async fn update(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(body): Json<UpdateLocationRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let existing = fetch_location(&pool, &id).await?;
    let name = body.name.unwrap_or(existing.name);
    let parent_id = body.parent_id.or(existing.parent_id);
    let code = body.code.or(existing.code);
    let notes = body.notes.or(existing.notes);
    let sort_order = body.sort_order.unwrap_or(existing.sort_order);

    // Prevent circular parent references (A → B → A)
    if let Some(ref pid) = parent_id {
        if pid == &id {
            return Err(AppError::Conflict(
                "A location cannot be its own parent".to_string(),
            ));
        }
        if would_create_cycle(&pool, &id, pid).await? {
            return Err(AppError::Conflict(
                "Setting this parent would create a circular reference".to_string(),
            ));
        }
    }

    sqlx::query!(
        "UPDATE locations SET name=?, parent_id=?, code=?, notes=?, sort_order=? WHERE id=?",
        name,
        parent_id,
        code,
        notes,
        sort_order,
        id
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(fetch_location(&pool, &id).await?))
}

pub async fn delete(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let in_use: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM items WHERE location_id = ?", id)
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    if in_use > 0 {
        return Err(AppError::Conflict(format!(
            "Cannot delete: {} item(s) use this location",
            in_use
        )));
    }

    let result = sqlx::query!("DELETE FROM locations WHERE id = ?", id)
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Location {} not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn would_create_cycle(
    pool: &DbPool,
    location_id: &str,
    start_parent: &str,
) -> Result<bool, AppError> {
    let mut current = start_parent.to_string();
    for _ in 0..100 {
        let parent: Option<Option<String>> =
            sqlx::query_scalar!("SELECT parent_id FROM locations WHERE id = ?", current)
                .fetch_optional(pool)
                .await
                .map_err(AppError::DatabaseError)?;

        match parent {
            Some(Some(p)) => {
                if p == location_id {
                    return Ok(true);
                }
                current = p;
            }
            _ => break,
        }
    }
    Ok(false)
}

async fn fetch_location(pool: &DbPool, id: &str) -> Result<Location, AppError> {
    sqlx::query_as!(
        Location,
        r#"SELECT id as "id!", parent_id, name as "name!", code, notes, sort_order as "sort_order!", created_at as "created_at!", updated_at as "updated_at!" FROM locations WHERE id = ?"#,
        id
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Location {} not found", id)))
}
