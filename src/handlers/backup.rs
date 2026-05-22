use axum::{
    extract::{Extension, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    auth::models::AuthUser,
    db::DbPool,
    errors::{require_admin, AppError},
    state::AppState,
};

/// One entry from the backup operation log.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct BackupLogEntry {
    pub id: String,
    pub operation: String,
    pub filename: Option<String>,
    pub item_count: Option<i64>,
    pub notes: Option<String>,
    pub created_at: String,
}

/// Full collection snapshot — items, types, custom fields, field values, images metadata.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct BackupPayload {
    pub version: u32,
    pub exported_at: String,
    pub item_types: Vec<serde_json::Value>,
    pub type_fields: Vec<serde_json::Value>,
    pub items: Vec<serde_json::Value>,
    pub field_values: Vec<serde_json::Value>,
    pub images: Vec<serde_json::Value>,
    pub locations: Vec<serde_json::Value>,
}

pub async fn export(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let item_types =
        fetch_table_json(&pool, "SELECT * FROM item_types   ORDER BY sort_order").await?;
    let type_fields =
        fetch_table_json(&pool, "SELECT * FROM item_type_fields ORDER BY sort_order").await?;
    let items = fetch_table_json(&pool, "SELECT * FROM items        ORDER BY created_at").await?;
    let field_values = fetch_table_json(&pool, "SELECT * FROM item_field_values").await?;
    let images = fetch_table_json(
        &pool,
        "SELECT * FROM item_images  ORDER BY item_id, sort_order",
    )
    .await?;
    let locations =
        fetch_table_json(&pool, "SELECT * FROM locations    ORDER BY sort_order").await?;

    let item_count = items.len() as i64;
    let exported_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let filename = format!(
        "mikuura-backup-{}.json",
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    );

    let payload = BackupPayload {
        version: 1,
        exported_at: exported_at.clone(),
        item_types,
        type_fields,
        items,
        field_values,
        images,
        locations,
    };

    // Log the export
    let log_id = uuid::Uuid::new_v4().to_string();
    let _ = sqlx::query!(
        "INSERT INTO backup_log (id, operation, filename, item_count) VALUES (?,?,?,?)",
        log_id,
        "EXPORT",
        filename,
        item_count
    )
    .execute(&pool)
    .await;

    let body =
        serde_json::to_string_pretty(&payload).map_err(|e| AppError::InternalError(e.into()))?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", filename),
            ),
        ],
        body,
    ))
}

pub async fn import(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(payload): Json<BackupPayload>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&user)?;
    if payload.version != 1 {
        return Err(AppError::Conflict(format!(
            "Unsupported backup version {}. Only version 1 is supported.",
            payload.version
        )));
    }

    // Transactional import: restore types first (items depend on them)
    let mut tx = pool.begin().await.map_err(AppError::DatabaseError)?;

    // Clear existing data in dependency order
    sqlx::query!("DELETE FROM item_field_values")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;
    sqlx::query!("DELETE FROM item_images")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;
    sqlx::query!("DELETE FROM items")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;
    sqlx::query!("DELETE FROM item_type_fields")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;
    sqlx::query!("DELETE FROM item_types")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;
    sqlx::query!("DELETE FROM locations")
        .execute(&mut *tx)
        .await
        .map_err(AppError::DatabaseError)?;

    // Restore tables via raw insert — column order matches export SELECT *
    restore_table(&mut tx, "item_types", &payload.item_types).await?;
    restore_table(&mut tx, "item_type_fields", &payload.type_fields).await?;
    restore_table(&mut tx, "locations", &payload.locations).await?;
    restore_table(&mut tx, "items", &payload.items).await?;
    restore_table(&mut tx, "item_field_values", &payload.field_values).await?;
    restore_table(&mut tx, "item_images", &payload.images).await?;

    tx.commit().await.map_err(AppError::DatabaseError)?;

    let item_count = payload.items.len() as i64;
    let log_id = uuid::Uuid::new_v4().to_string();
    let _ = sqlx::query!(
        "INSERT INTO backup_log (id, operation, item_count, notes) VALUES (?,?,?,?)",
        log_id,
        "IMPORT",
        item_count,
        payload.exported_at
    )
    .execute(&pool)
    .await;

    Ok(Json(serde_json::json!({
        "message": "Import complete",
        "items_restored": item_count
    })))
}

/// H9: Return newest-first backup operation log (last 50 entries).
pub async fn log(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let entries = sqlx::query_as!(
        BackupLogEntry,
        r#"SELECT id as "id!", operation as "operation!", filename, item_count, notes, created_at as "created_at!"
           FROM backup_log ORDER BY created_at DESC LIMIT 50"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(entries))
}

async fn fetch_table_json(pool: &DbPool, sql: &str) -> Result<Vec<serde_json::Value>, AppError> {
    let rows: Vec<sqlx::sqlite::SqliteRow> = sqlx::query(sql)
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    use sqlx::{Column, Row, TypeInfo};
    let result = rows
        .iter()
        .map(|row| {
            let mut obj = serde_json::Map::new();
            for (i, col) in row.columns().iter().enumerate() {
                let type_name = col.type_info().name().to_uppercase();
                let val: serde_json::Value = if type_name.contains("INT") {
                    match row.try_get::<Option<i64>, _>(i) {
                        Ok(Some(n)) => serde_json::Value::Number(n.into()),
                        _ => serde_json::Value::Null,
                    }
                } else {
                    match row.try_get::<Option<String>, _>(i) {
                        Ok(Some(s)) => serde_json::Value::String(s),
                        _ => serde_json::Value::Null,
                    }
                };
                obj.insert(col.name().to_string(), val);
            }
            serde_json::Value::Object(obj)
        })
        .collect();

    Ok(result)
}

const ALLOWED_COLUMNS: &[(&str, &[&str])] = &[
    (
        "item_types",
        &[
            "id",
            "name",
            "slug",
            "icon",
            "color",
            "sort_order",
            "created_at",
        ],
    ),
    (
        "item_type_fields",
        &[
            "id",
            "type_id",
            "key",
            "label",
            "field_type",
            "options",
            "required",
            "sort_order",
            "created_at",
        ],
    ),
    (
        "items",
        &[
            "id",
            "type_id",
            "name",
            "series",
            "condition",
            "box_status",
            "source",
            "price_jpy",
            "location_id",
            "notes",
            "asset_tag",
            "barcode",
            "acquired_at",
            "created_at",
            "updated_at",
        ],
    ),
    ("item_field_values", &["id", "item_id", "field_id", "value"]),
    (
        "item_images",
        &[
            "id",
            "item_id",
            "filename",
            "thumb_filename",
            "is_primary",
            "sort_order",
            "uploaded_at",
        ],
    ),
    (
        "locations",
        &[
            "id",
            "parent_id",
            "name",
            "code",
            "notes",
            "sort_order",
            "created_at",
        ],
    ),
];

fn allowed_cols_for(table: &str) -> Option<&'static [&'static str]> {
    ALLOWED_COLUMNS
        .iter()
        .find(|(t, _)| *t == table)
        .map(|(_, cols)| *cols)
}

async fn restore_table(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    table: &str,
    rows: &[serde_json::Value],
) -> Result<(), AppError> {
    let allowed = allowed_cols_for(table)
        .ok_or_else(|| AppError::Conflict(format!("Unknown table '{}'", table)))?;

    for row in rows {
        let obj = match row.as_object() {
            Some(o) => o,
            None => continue,
        };
        if obj.is_empty() {
            continue;
        }

        // Only keep keys that are in the whitelist
        let cols: Vec<&str> = obj
            .keys()
            .map(|k| k.as_str())
            .filter(|k| allowed.contains(k))
            .collect();

        if cols.is_empty() {
            continue;
        }

        let placeholders: Vec<&str> = cols.iter().map(|_| "?").collect();
        let sql = format!(
            "INSERT OR REPLACE INTO {} ({}) VALUES ({})",
            table,
            cols.join(", "),
            placeholders.join(", ")
        );

        let mut q = sqlx::query(&sql);
        for key in &cols {
            match obj.get(*key).unwrap_or(&serde_json::Value::Null) {
                serde_json::Value::String(s) => q = q.bind(s.clone()),
                serde_json::Value::Number(n) => q = q.bind(n.as_i64()),
                serde_json::Value::Null => q = q.bind(Option::<String>::None),
                other => q = q.bind(other.to_string()),
            }
        }

        q.execute(&mut **tx)
            .await
            .map_err(AppError::DatabaseError)?;
    }
    Ok(())
}
