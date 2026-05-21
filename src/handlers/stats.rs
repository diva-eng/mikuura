use axum::{
    extract::{Extension, State},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{auth::models::AuthUser, errors::AppError, state::AppState};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CollectionStats {
    pub total_items: i64,
    pub total_value_jpy: i64,
    pub items_by_type: Vec<TypeStat>,
    pub items_by_condition: Vec<ConditionStat>,
    pub items_by_location: Vec<LocationStat>,
    pub acquisitions_by_month: Vec<MonthStat>,
    pub items_no_location: i64,
    pub items_no_photo: i64,
}

/// L7: per-location item count and value
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LocationStat {
    pub location_name: String,
    pub count: i64,
    pub value_jpy: i64,
}

/// L8: monthly acquisition counts (last 24 months with data)
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MonthStat {
    pub month: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TypeStat {
    pub type_name: String,
    pub slug: String,
    pub count: i64,
    pub value_jpy: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ConditionStat {
    pub condition: String,
    pub count: i64,
}

pub async fn summary(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let total_items: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM items")
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    let total_value_jpy: i64 =
        sqlx::query_scalar!(r#"SELECT COALESCE(SUM(price_jpy), 0) as "v!" FROM items"#)
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;

    let items_by_type = sqlx::query!(
        r#"SELECT t.name as "type_name!", t.slug as "slug!", COUNT(i.id) as "count!", COALESCE(SUM(i.price_jpy),0) as "value_jpy!"
           FROM item_types t
           LEFT JOIN items i ON i.type_id = t.id
           GROUP BY t.id ORDER BY t.sort_order"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .into_iter()
    .map(|r| TypeStat {
        type_name: r.type_name,
        slug:      r.slug,
        count:     r.count,
        value_jpy: r.value_jpy,
    })
    .collect();

    let items_by_condition = sqlx::query!(
        r#"SELECT condition as "condition!", COUNT(*) as "count!" FROM items GROUP BY condition ORDER BY condition"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .into_iter()
    .map(|r| ConditionStat {
        condition: r.condition,
        count:     r.count,
    })
    .collect();

    let items_no_location: i64 =
        sqlx::query_scalar!("SELECT COUNT(*) FROM items WHERE location_id IS NULL")
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;

    let items_no_photo: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM items WHERE id NOT IN (SELECT DISTINCT item_id FROM item_images)"
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    // L7: per-location stats (include "Unassigned" for unlocated items)
    let items_by_location = sqlx::query!(
        r#"SELECT COALESCE(l.name, 'UNASSIGNED') as "location_name!",
                  COUNT(i.id) as "count!",
                  COALESCE(SUM(i.price_jpy), 0) as "value_jpy!"
           FROM items i
           LEFT JOIN locations l ON l.id = i.location_id
           GROUP BY i.location_id ORDER BY 3 DESC"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .into_iter()
    .map(|r| LocationStat {
        location_name: r.location_name,
        count: r.count,
        value_jpy: r.value_jpy,
    })
    .collect();

    // L8: acquisitions by month (last 24 months with data)
    let acquisitions_by_month = sqlx::query!(
        r#"SELECT strftime('%Y-%m', acquired_at) as "month!", COUNT(*) as "count!"
           FROM items WHERE acquired_at IS NOT NULL
           GROUP BY 1 ORDER BY 1 DESC LIMIT 24"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .into_iter()
    .map(|r| MonthStat {
        month: r.month,
        count: r.count,
    })
    .collect();

    Ok(Json(CollectionStats {
        total_items,
        total_value_jpy,
        items_by_type,
        items_by_condition,
        items_by_location,
        acquisitions_by_month,
        items_no_location,
        items_no_photo,
    }))
}
