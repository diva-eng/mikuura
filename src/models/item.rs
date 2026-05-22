use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;
use validator::Validate;

use super::{FieldValueResponse, ImageResponse, ItemType};

/// Exhaustive list of valid item conditions. Used in handlers and validation.
pub const VALID_CONDITIONS: &[&str] = &["MINT", "GOOD", "FAIR", "JUNK"];

/// Exhaustive list of valid box statuses. Used in handlers and validation.
pub const VALID_BOX_STATUSES: &[&str] = &["UNKNOWN", "WITH_BOX", "NO_BOX", "DAMAGED_BOX"];

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct Item {
    pub id: String,
    pub type_id: String,
    pub name: String,
    pub series: Option<String>,
    pub condition: String,
    pub box_status: String,
    pub source: Option<String>,
    pub price_jpy: Option<i64>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub asset_tag: Option<String>,
    pub barcode: Option<String>,
    pub acquired_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ItemResponse {
    pub id: String,
    pub type_id: String,
    pub name: String,
    pub series: Option<String>,
    pub condition: String,
    pub box_status: String,
    pub source: Option<String>,
    pub price_jpy: Option<i64>,
    pub location: Option<String>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub asset_tag: Option<String>,
    pub barcode: Option<String>,
    pub acquired_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub item_type: ItemType,
    pub field_values: Vec<FieldValueResponse>,
    pub images: Vec<ImageResponse>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateItemRequest {
    #[validate(length(min = 1, max = 500))]
    pub name: String,
    pub type_id: String,
    pub series: Option<String>,
    pub condition: String,
    pub box_status: Option<String>,
    pub source: Option<String>,
    pub price_jpy: Option<i64>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub barcode: Option<String>,
    pub acquired_at: Option<String>,
    /// Optional custom asset tag. If omitted the server auto-generates a MIKU-XXXXXXXX tag.
    pub asset_tag: Option<String>,
    #[serde(default)]
    pub field_values: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateItemRequest {
    #[validate(length(min = 1, max = 500))]
    pub name: Option<String>,
    pub type_id: Option<String>,
    pub series: Option<String>,
    pub condition: Option<String>,
    pub box_status: Option<String>,
    pub source: Option<String>,
    pub price_jpy: Option<i64>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub barcode: Option<String>,
    pub acquired_at: Option<String>,
    pub field_values: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ItemListQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub search: Option<String>,
    pub type_id: Option<String>,
    pub condition: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
    // L6: date range filters
    pub acquired_after: Option<String>,
    pub acquired_before: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}
