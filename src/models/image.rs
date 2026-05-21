use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct ItemImage {
    pub id: String,
    pub item_id: String,
    pub filename: String,
    pub thumb_filename: Option<String>,
    pub is_primary: i64,
    pub sort_order: i64,
    pub uploaded_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ImageResponse {
    pub id: String,
    pub filename: String,
    pub thumb_filename: Option<String>,
    pub is_primary: bool,
    pub sort_order: i64,
    pub uploaded_at: String,
    pub url: String,
    pub thumb_url: Option<String>,
}
