use std::collections::HashMap;

use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use validator::Validate;

use crate::{
    auth::models::AuthUser,
    db::DbPool,
    errors::{require_write, AppError},
    models::{
        CreateItemRequest, FieldValueResponse, ImageResponse, Item, ItemListQuery, ItemResponse,
        ItemType, PaginatedResponse, UpdateItemRequest, VALID_BOX_STATUSES, VALID_CONDITIONS,
    },
    state::AppState,
};

// ── Single-item response builder (used by get / by_tag / by_barcode) ─────────

async fn fetch_item_response(pool: &DbPool, item: Item) -> Result<ItemResponse, AppError> {
    let item_type = sqlx::query_as!(
        ItemType,
        r#"SELECT id as "id!", name as "name!", slug as "slug!", icon, color, sort_order as "sort_order!", created_at as "created_at!" FROM item_types WHERE id = ?"#,
        item.type_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let rows = sqlx::query!(
        r#"
        SELECT f.id as "field_id!", f.key as "key!", f.label as "label!", f.field_type as "field_type!", v.value
        FROM item_type_fields f
        LEFT JOIN item_field_values v ON v.field_id = f.id AND v.item_id = ?
        WHERE f.type_id = ?
        ORDER BY f.sort_order
        "#,
        item.id,
        item.type_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let field_values: Vec<FieldValueResponse> = rows
        .into_iter()
        .map(|r| FieldValueResponse {
            field_id: r.field_id,
            key: r.key,
            label: r.label,
            field_type: r.field_type,
            value: r.value,
        })
        .collect();

    let img_rows = sqlx::query_as!(
        crate::models::ItemImage,
        r#"SELECT id as "id!", item_id as "item_id!", filename as "filename!", thumb_filename, is_primary as "is_primary!", sort_order as "sort_order!", uploaded_at as "uploaded_at!" FROM item_images WHERE item_id = ? ORDER BY sort_order"#,
        item.id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let images: Vec<ImageResponse> = img_rows
        .into_iter()
        .map(|img| ImageResponse {
            url: format!("/images/{}/{}", item.id, img.filename),
            thumb_url: img
                .thumb_filename
                .as_ref()
                .map(|t| format!("/images/{}/{}", item.id, t)),
            id: img.id,
            filename: img.filename,
            thumb_filename: img.thumb_filename,
            is_primary: img.is_primary != 0,
            sort_order: img.sort_order,
            uploaded_at: img.uploaded_at,
        })
        .collect();

    let location = if let Some(ref loc_id) = item.location_id {
        sqlx::query_scalar!("SELECT name FROM locations WHERE id = ?", loc_id)
            .fetch_optional(pool)
            .await
            .map_err(AppError::DatabaseError)?
    } else {
        None
    };

    Ok(build_response(
        item,
        item_type,
        field_values,
        images,
        location,
    ))
}

fn build_response(
    item: Item,
    item_type: ItemType,
    field_values: Vec<FieldValueResponse>,
    images: Vec<ImageResponse>,
    location: Option<String>,
) -> ItemResponse {
    ItemResponse {
        id: item.id,
        type_id: item.type_id,
        name: item.name,
        series: item.series,
        condition: item.condition,
        box_status: item.box_status,
        source: item.source,
        price_jpy: item.price_jpy,
        location,
        location_id: item.location_id,
        notes: item.notes,
        asset_tag: item.asset_tag,
        barcode: item.barcode,
        acquired_at: item.acquired_at,
        created_at: item.created_at,
        updated_at: item.updated_at,
        item_type,
        field_values,
        images,
    }
}

async fn fetch_item(pool: &DbPool, id: &str) -> Result<Item, AppError> {
    sqlx::query_as!(
        Item,
        r#"SELECT id as "id!", type_id as "type_id!", name as "name!", series, condition as "condition!", box_status as "box_status!", source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at, created_at as "created_at!", updated_at as "updated_at!" FROM items WHERE id = ?"#,
        id
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Item {} not found", id)))
}

// ── H1: Batch loader for list endpoint ───────────────────────────────────────

async fn fetch_items_batch(pool: &DbPool, items: Vec<Item>) -> Result<Vec<ItemResponse>, AppError> {
    if items.is_empty() {
        return Ok(vec![]);
    }

    let item_ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let type_ids: Vec<&str> = items.iter().map(|i| i.type_id.as_str()).collect();
    let loc_ids: Vec<&str> = items
        .iter()
        .filter_map(|i| i.location_id.as_deref())
        .collect();

    // Build a dynamic IN clause — sqlx doesn't support Vec binding in compile-time macros
    let in_list = |ids: &[&str]| {
        ids.iter()
            .map(|id| format!("'{}'", id.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(",")
    };

    // Batch-load types
    let type_sql = format!(
        "SELECT id, name, slug, icon, color, sort_order, created_at FROM item_types WHERE id IN ({})",
        in_list(&type_ids)
    );
    let types_vec: Vec<ItemType> = sqlx::query_as(&type_sql)
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;
    let types_map: HashMap<String, ItemType> =
        types_vec.into_iter().map(|t| (t.id.clone(), t)).collect();

    // Batch-load field values (all fields for the relevant types, joined with values for these items)
    let fv_sql = format!(
        r#"SELECT f.id as field_id, f.key, f.label, f.field_type, v.item_id, v.value
           FROM item_type_fields f
           LEFT JOIN item_field_values v ON v.field_id = f.id AND v.item_id IN ({item_in})
           WHERE f.type_id IN ({type_in})
           ORDER BY v.item_id, f.sort_order"#,
        item_in = in_list(&item_ids),
        type_in = in_list(&type_ids),
    );
    #[derive(sqlx::FromRow)]
    #[allow(dead_code)]
    struct FvRow {
        field_id: Option<String>,
        key: String,
        label: String,
        field_type: String,
        item_id: Option<String>,
        value: Option<String>,
    }
    let fv_rows: Vec<FvRow> = sqlx::query_as(&fv_sql)
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    // Group field definitions by type_id so we can render fields for items with no values
    let type_fields_sql = format!(
        r#"SELECT id, type_id, key, label, field_type, sort_order FROM item_type_fields WHERE type_id IN ({}) ORDER BY type_id, sort_order"#,
        in_list(&type_ids)
    );
    #[derive(sqlx::FromRow)]
    #[allow(dead_code)]
    struct FieldDef {
        id: String,
        type_id: String,
        key: String,
        label: String,
        field_type: String,
        sort_order: i64,
    }
    let field_defs: Vec<FieldDef> = sqlx::query_as(&type_fields_sql)
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    // Build map: type_id -> ordered list of field defs
    let mut type_field_map: HashMap<String, Vec<FieldDef>> = HashMap::new();
    for fd in field_defs {
        type_field_map
            .entry(fd.type_id.clone())
            .or_default()
            .push(fd);
    }

    // Build map: (item_id, field_id) -> value
    let mut value_map: HashMap<(String, String), Option<String>> = HashMap::new();
    for row in fv_rows {
        if let (Some(item_id), Some(field_id)) = (row.item_id, row.field_id) {
            value_map.insert((item_id, field_id), row.value);
        }
    }

    // Batch-load images
    let img_sql = format!(
        r#"SELECT id, item_id, filename, thumb_filename, is_primary, sort_order, uploaded_at FROM item_images WHERE item_id IN ({}) ORDER BY item_id, sort_order"#,
        in_list(&item_ids)
    );
    #[derive(sqlx::FromRow)]
    struct ImgRow {
        id: String,
        item_id: String,
        filename: String,
        thumb_filename: Option<String>,
        is_primary: i64,
        sort_order: i64,
        uploaded_at: String,
    }
    let img_rows: Vec<ImgRow> = sqlx::query_as(&img_sql)
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;
    let mut img_map: HashMap<String, Vec<ImgRow>> = HashMap::new();
    for img in img_rows {
        img_map.entry(img.item_id.clone()).or_default().push(img);
    }

    // Batch-load location names
    let mut loc_map: HashMap<String, String> = HashMap::new();
    if !loc_ids.is_empty() {
        let loc_sql = format!(
            "SELECT id, name FROM locations WHERE id IN ({})",
            in_list(&loc_ids)
        );
        #[derive(sqlx::FromRow)]
        struct LocRow {
            id: String,
            name: String,
        }
        let loc_rows: Vec<LocRow> = sqlx::query_as(&loc_sql)
            .fetch_all(pool)
            .await
            .map_err(AppError::DatabaseError)?;
        for l in loc_rows {
            loc_map.insert(l.id, l.name);
        }
    }

    // Assemble responses
    let mut responses = Vec::with_capacity(items.len());
    for item in items {
        let item_type = match types_map.get(&item.type_id) {
            Some(t) => t.clone(),
            None => continue,
        };
        let empty_defs: Vec<FieldDef> = vec![];
        let defs = type_field_map.get(&item.type_id).unwrap_or(&empty_defs);
        let field_values: Vec<FieldValueResponse> = defs
            .iter()
            .map(|fd| FieldValueResponse {
                field_id: fd.id.clone(),
                key: fd.key.clone(),
                label: fd.label.clone(),
                field_type: fd.field_type.clone(),
                value: value_map
                    .get(&(item.id.clone(), fd.id.clone()))
                    .cloned()
                    .flatten(),
            })
            .collect();
        let images: Vec<ImageResponse> = img_map
            .get(&item.id)
            .map(|imgs| {
                imgs.iter()
                    .map(|img| ImageResponse {
                        url: format!("/images/{}/{}", item.id, img.filename),
                        thumb_url: img
                            .thumb_filename
                            .as_ref()
                            .map(|t| format!("/images/{}/{}", item.id, t)),
                        id: img.id.clone(),
                        filename: img.filename.clone(),
                        thumb_filename: img.thumb_filename.clone(),
                        is_primary: img.is_primary != 0,
                        sort_order: img.sort_order,
                        uploaded_at: img.uploaded_at.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let location = item
            .location_id
            .as_ref()
            .and_then(|id| loc_map.get(id))
            .cloned();
        responses.push(build_response(
            item,
            item_type,
            field_values,
            images,
            location,
        ));
    }
    Ok(responses)
}

// ── Public handlers ───────────────────────────────────────────────────────────

pub async fn list(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(q): Query<ItemListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(50).clamp(1, 200);
    let offset = (page - 1) * per_page;
    let search = q.search.as_deref().map(|s| format!("%{}%", s));

    let sort_col = match q.sort.as_deref() {
        Some("name") => "name",
        Some("price_jpy") => "price_jpy",
        Some("condition") => "condition",
        Some("updated_at") => "updated_at",
        Some("acquired_at") => "acquired_at",
        _ => "created_at",
    };
    let sort_dir = match q.order.as_deref() {
        Some("asc") | Some("ASC") => "ASC",
        _ => "DESC",
    };

    // M3: search notes too; L6: acquired date range
    let total: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) FROM items
           WHERE (? IS NULL OR name LIKE ? OR series LIKE ? OR notes LIKE ?)
             AND (? IS NULL OR type_id = ?)
             AND (? IS NULL OR condition = ?)
             AND (? IS NULL OR acquired_at >= ?)
             AND (? IS NULL OR acquired_at <= ?)"#,
        search,
        search,
        search,
        search,
        q.type_id,
        q.type_id,
        q.condition,
        q.condition,
        q.acquired_after,
        q.acquired_after,
        q.acquired_before,
        q.acquired_before
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let sql = format!(
        r#"SELECT id, type_id, name, series, condition, box_status, source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at, created_at, updated_at FROM items
           WHERE (? IS NULL OR name LIKE ? OR series LIKE ? OR notes LIKE ?)
             AND (? IS NULL OR type_id = ?)
             AND (? IS NULL OR condition = ?)
             AND (? IS NULL OR acquired_at >= ?)
             AND (? IS NULL OR acquired_at <= ?)
           ORDER BY {sort_col} {sort_dir} LIMIT ? OFFSET ?"#
    );
    let items: Vec<Item> = sqlx::query_as(&sql)
        .bind(&search)
        .bind(&search)
        .bind(&search)
        .bind(&search)
        .bind(&q.type_id)
        .bind(&q.type_id)
        .bind(&q.condition)
        .bind(&q.condition)
        .bind(&q.acquired_after)
        .bind(&q.acquired_after)
        .bind(&q.acquired_before)
        .bind(&q.acquired_before)
        .bind(per_page)
        .bind(offset)
        .fetch_all(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    // H1: batch load instead of N+1
    let data = fetch_items_batch(&pool, items).await?;

    Ok(Json(PaginatedResponse {
        total_pages: (total + per_page - 1) / per_page,
        data,
        total,
        page,
        per_page,
    }))
}

pub async fn get(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = fetch_item(&pool, &id).await?;
    Ok(Json(fetch_item_response(&pool, item).await?))
}

pub async fn by_asset_tag(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(tag): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = sqlx::query_as!(
        Item,
        r#"SELECT id as "id!", type_id as "type_id!", name as "name!", series, condition as "condition!", box_status as "box_status!", source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at, created_at as "created_at!", updated_at as "updated_at!" FROM items WHERE asset_tag = ?"#,
        tag
    )
    .fetch_optional(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound(format!("Item with tag {} not found", tag)))?;

    Ok(Json(fetch_item_response(&pool, item).await?))
}

// H5: returns Vec to handle legitimate duplicate barcodes (e.g. two copies of the same CD)
pub async fn by_barcode(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(bc): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let items = sqlx::query_as!(
        Item,
        r#"SELECT id as "id!", type_id as "type_id!", name as "name!", series, condition as "condition!", box_status as "box_status!", source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at, created_at as "created_at!", updated_at as "updated_at!" FROM items WHERE barcode = ? ORDER BY created_at"#,
        bc
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(fetch_items_batch(&pool, items).await?))
}

// ASSET TAG alphabet: uppercase alphanumeric (base-36). 36^8 ≈ 2.8 trillion — negligible collision risk.
const ASSET_ALPHABET: [char; 36] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I',
    'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

pub async fn create(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateItemRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    if !VALID_CONDITIONS.contains(&body.condition.as_str()) {
        return Err(AppError::Conflict(format!(
            "Invalid condition '{}'. Must be one of: {:?}",
            body.condition, VALID_CONDITIONS
        )));
    }

    if let Some(ref bs) = body.box_status {
        if !VALID_BOX_STATUSES.contains(&bs.as_str()) {
            return Err(AppError::Conflict(format!(
                "Invalid box_status '{}'. Must be one of: {:?}",
                bs, VALID_BOX_STATUSES
            )));
        }
    }

    // H7: validate type_id and location_id exist before insert
    let type_exists: i64 =
        sqlx::query_scalar!("SELECT COUNT(*) FROM item_types WHERE id = ?", body.type_id)
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;
    if type_exists == 0 {
        return Err(AppError::NotFound(format!(
            "Item type '{}' not found",
            body.type_id
        )));
    }
    if let Some(ref loc_id) = body.location_id {
        let loc_exists: i64 =
            sqlx::query_scalar!("SELECT COUNT(*) FROM locations WHERE id = ?", loc_id)
                .fetch_one(&pool)
                .await
                .map_err(AppError::DatabaseError)?;
        if loc_exists == 0 {
            return Err(AppError::NotFound(format!(
                "Location '{}' not found",
                loc_id
            )));
        }
    }

    let id = uuid::Uuid::new_v4().to_string();
    let box_status = body.box_status.unwrap_or_else(|| "UNKNOWN".to_string());
    // Use caller-supplied asset tag (scanner override) or auto-generate one
    let asset_tag = match body.asset_tag.filter(|t| !t.trim().is_empty()) {
        Some(tag) => {
            let exists: i64 = sqlx::query_scalar!(
                "SELECT COUNT(*) FROM items WHERE asset_tag = ?",
                tag
            )
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;
            if exists > 0 {
                return Err(AppError::Conflict(format!(
                    "Asset tag '{}' is already in use",
                    tag
                )));
            }
            tag
        }
        None => format!("MIKU-{}", nanoid::nanoid!(8, &ASSET_ALPHABET)),
    };
    let location_id = body.location_id.as_deref();

    let mut tx = pool.begin().await.map_err(AppError::DatabaseError)?;

    sqlx::query!(
        r#"INSERT INTO items (id, type_id, name, series, condition, box_status, source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)"#,
        id, body.type_id, body.name, body.series, body.condition, box_status,
        body.source, body.price_jpy, location_id, body.notes, asset_tag,
        body.barcode, body.acquired_at
    )
    .execute(&mut *tx)
    .await
    .map_err(AppError::DatabaseError)?;

    upsert_field_values_tx(&mut tx, &id, &body.type_id, &body.field_values).await?;

    tx.commit().await.map_err(AppError::DatabaseError)?;

    let item = fetch_item(&pool, &id).await?;
    Ok((
        StatusCode::CREATED,
        Json(fetch_item_response(&pool, item).await?),
    ))
}

pub async fn update(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(body): Json<UpdateItemRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    if let Some(ref c) = body.condition {
        if !VALID_CONDITIONS.contains(&c.as_str()) {
            return Err(AppError::Conflict(format!(
                "Invalid condition '{}'. Must be one of: {:?}",
                c, VALID_CONDITIONS
            )));
        }
    }
    if let Some(ref bs) = body.box_status {
        if !VALID_BOX_STATUSES.contains(&bs.as_str()) {
            return Err(AppError::Conflict(format!(
                "Invalid box_status '{}'. Must be one of: {:?}",
                bs, VALID_BOX_STATUSES
            )));
        }
    }

    let existing = fetch_item(&pool, &id).await?;

    // Snapshot old values for history before we move/merge them
    let old_name = existing.name.clone();
    let old_series = existing.series.clone();
    let old_condition = existing.condition.clone();
    let old_box_status = existing.box_status.clone();
    let old_source = existing.source.clone();
    let old_price = existing.price_jpy.map(|p| p.to_string());
    let old_location_id = existing.location_id.clone();
    let old_barcode = existing.barcode.clone();
    let old_acquired = existing.acquired_at.clone();

    let name = body.name.unwrap_or(existing.name);
    let series = body.series.or(existing.series);
    let condition = body.condition.unwrap_or(existing.condition);
    let box_status = body.box_status.unwrap_or(existing.box_status);
    let source = body.source.or(existing.source);
    let price_jpy = body.price_jpy.or(existing.price_jpy);
    let notes = body.notes.or(existing.notes);
    let barcode = body.barcode.or(existing.barcode);
    let acquired_at = body.acquired_at.or(existing.acquired_at);
    let type_id = body.type_id.unwrap_or(existing.type_id);
    let location_id = if body.location_id.is_some() {
        body.location_id.as_deref()
    } else {
        existing.location_id.as_deref()
    };

    // H7: validate new type_id if it changed; reload from DB for the comparison
    let existing2 = sqlx::query_scalar!(
        r#"SELECT type_id as "type_id!" FROM items WHERE id = ?"#,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    if type_id != existing2 {
        let type_exists: i64 =
            sqlx::query_scalar!("SELECT COUNT(*) FROM item_types WHERE id = ?", type_id)
                .fetch_one(&pool)
                .await
                .map_err(AppError::DatabaseError)?;
        if type_exists == 0 {
            return Err(AppError::NotFound(format!(
                "Item type '{}' not found",
                type_id
            )));
        }
    }
    if let Some(loc_id) = location_id {
        let loc_exists: i64 =
            sqlx::query_scalar!("SELECT COUNT(*) FROM locations WHERE id = ?", loc_id)
                .fetch_one(&pool)
                .await
                .map_err(AppError::DatabaseError)?;
        if loc_exists == 0 {
            return Err(AppError::NotFound(format!(
                "Location '{}' not found",
                loc_id
            )));
        }
    }

    // H8: load old EAV values for history before changes
    let old_ext_values: HashMap<String, String> = sqlx::query!(
        "SELECT f.key, v.value FROM item_field_values v JOIN item_type_fields f ON f.id = v.field_id WHERE v.item_id = ?",
        id
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .into_iter()
    .filter_map(|r| r.value.map(|v| (r.key, v)))
    .collect();

    let mut tx = pool.begin().await.map_err(AppError::DatabaseError)?;

    // H8: record history for all changed scalar fields
    let new_price = price_jpy.map(|p| p.to_string());
    record_history_tx(&mut tx, &id, "name", &old_name, &name).await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "series",
        old_series.as_deref(),
        series.as_deref(),
    )
    .await?;
    record_history_tx(&mut tx, &id, "condition", &old_condition, &condition).await?;
    record_history_tx(&mut tx, &id, "box_status", &old_box_status, &box_status).await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "source",
        old_source.as_deref(),
        source.as_deref(),
    )
    .await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "price_jpy",
        old_price.as_deref(),
        new_price.as_deref(),
    )
    .await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "location_id",
        old_location_id.as_deref(),
        location_id,
    )
    .await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "barcode",
        old_barcode.as_deref(),
        barcode.as_deref(),
    )
    .await?;
    record_history_opt_tx(
        &mut tx,
        &id,
        "acquired_at",
        old_acquired.as_deref(),
        acquired_at.as_deref(),
    )
    .await?;

    sqlx::query!(
        r#"UPDATE items SET type_id=?, name=?, series=?, condition=?, box_status=?, source=?, price_jpy=?, location_id=?, notes=?, barcode=?, acquired_at=?, updated_at=strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id=?"#,
        type_id, name, series, condition, box_status, source,
        price_jpy, location_id, notes, barcode, acquired_at, id
    )
    .execute(&mut *tx)
    .await
    .map_err(AppError::DatabaseError)?;

    if let Some(fv) = &body.field_values {
        // H2: clear orphaned EAV values when type changes
        if type_id != existing2 {
            sqlx::query!("DELETE FROM item_field_values WHERE item_id = ?", id)
                .execute(&mut *tx)
                .await
                .map_err(AppError::DatabaseError)?;
        }
        // H8: record EAV field history
        for (key, new_val) in fv {
            let new_str = match new_val {
                serde_json::Value::String(s) => Some(s.as_str()),
                serde_json::Value::Null => None,
                other => Some(other.as_str().unwrap_or("")),
            };
            let old_str = old_ext_values.get(key).map(|s| s.as_str());
            if old_str != new_str {
                let hist_field = format!("ext:{}", key);
                sqlx::query!(
                    "INSERT INTO item_history (item_id, field, old_value, new_value) VALUES (?,?,?,?)",
                    id, hist_field, old_str, new_str
                )
                .execute(&mut *tx)
                .await
                .map_err(AppError::DatabaseError)?;
            }
        }
        upsert_field_values_tx(&mut tx, &id, &type_id, fv).await?;
    }

    tx.commit().await.map_err(AppError::DatabaseError)?;

    let item = fetch_item(&pool, &id).await?;
    Ok(Json(fetch_item_response(&pool, item).await?))
}

/// Record a history entry only when the value actually changes.
async fn record_history_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    item_id: &str,
    field: &str,
    old_value: &str,
    new_value: &str,
) -> Result<(), AppError> {
    if old_value == new_value {
        return Ok(());
    }
    sqlx::query!(
        "INSERT INTO item_history (item_id, field, old_value, new_value) VALUES (?,?,?,?)",
        item_id,
        field,
        old_value,
        new_value
    )
    .execute(&mut **tx)
    .await
    .map_err(AppError::DatabaseError)?;
    Ok(())
}

async fn record_history_opt_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    item_id: &str,
    field: &str,
    old_value: Option<&str>,
    new_value: Option<&str>,
) -> Result<(), AppError> {
    if old_value == new_value {
        return Ok(());
    }
    sqlx::query!(
        "INSERT INTO item_history (item_id, field, old_value, new_value) VALUES (?,?,?,?)",
        item_id,
        field,
        old_value,
        new_value
    )
    .execute(&mut **tx)
    .await
    .map_err(AppError::DatabaseError)?;
    Ok(())
}

async fn upsert_field_values_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    item_id: &str,
    type_id: &str,
    field_values: &HashMap<String, serde_json::Value>,
) -> Result<(), AppError> {
    for (key, val) in field_values {
        let field = sqlx::query!(
            "SELECT id FROM item_type_fields WHERE type_id = ? AND key = ?",
            type_id,
            key
        )
        .fetch_optional(&mut **tx)
        .await
        .map_err(AppError::DatabaseError)?;

        if let Some(field) = field {
            let val_str = match val {
                serde_json::Value::String(s) => Some(s.clone()),
                serde_json::Value::Null => None,
                other => Some(other.to_string()),
            };
            let vid = uuid::Uuid::new_v4().to_string();
            sqlx::query!(
                "INSERT OR REPLACE INTO item_field_values (id, item_id, field_id, value) VALUES (?,?,?,?)",
                vid, item_id, field.id, val_str
            )
            .execute(&mut **tx)
            .await
            .map_err(AppError::DatabaseError)?;
        }
    }
    Ok(())
}

pub async fn delete(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let result = sqlx::query!("DELETE FROM items WHERE id = ?", id)
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Item {} not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── Item history ──────────────────────────────────────────────────────────────

#[derive(Debug, serde::Serialize)]
pub struct HistoryEntry {
    pub id: String,
    pub item_id: String,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub changed_at: String,
}

// H4: paginated history
pub async fn history(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(id): Path<String>,
    Query(q): Query<ItemListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let _item = fetch_item(&pool, &id).await?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(50).clamp(1, 200);
    let offset = (page - 1) * per_page;

    let total: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM item_history WHERE item_id = ?", id)
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    let rows = sqlx::query!(
        r#"SELECT id as "id!", item_id as "item_id!", field as "field!", old_value, new_value, changed_at as "changed_at!" FROM item_history WHERE item_id = ? ORDER BY changed_at DESC LIMIT ? OFFSET ?"#,
        id, per_page, offset
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let entries: Vec<HistoryEntry> = rows
        .into_iter()
        .map(|r| HistoryEntry {
            id: r.id,
            item_id: r.item_id,
            field: r.field,
            old_value: r.old_value,
            new_value: r.new_value,
            changed_at: r.changed_at,
        })
        .collect();

    Ok(Json(crate::models::PaginatedResponse {
        data: entries,
        total,
        page,
        per_page,
        total_pages: (total + per_page - 1) / per_page,
    }))
}

// H4: paginated by_location
pub async fn by_location(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(location_id): Path<String>,
    Query(q): Query<ItemListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let exists: i64 =
        sqlx::query_scalar!("SELECT COUNT(*) FROM locations WHERE id = ?", location_id)
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;
    if exists == 0 {
        return Err(AppError::NotFound(format!(
            "Location {} not found",
            location_id
        )));
    }

    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(50).clamp(1, 200);
    let offset = (page - 1) * per_page;

    let total: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM items WHERE location_id = ?",
        location_id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let items_rows = sqlx::query_as!(
        Item,
        r#"SELECT id as "id!", type_id as "type_id!", name as "name!", series, condition as "condition!", box_status as "box_status!", source, price_jpy, location_id, notes, asset_tag, barcode, acquired_at, created_at as "created_at!", updated_at as "updated_at!" FROM items WHERE location_id = ? ORDER BY name LIMIT ? OFFSET ?"#,
        location_id, per_page, offset
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let data = fetch_items_batch(&pool, items_rows).await?;

    Ok(Json(PaginatedResponse {
        data,
        total,
        page,
        per_page,
        total_pages: (total + per_page - 1) / per_page,
    }))
}
