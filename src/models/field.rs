use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct ItemTypeField {
    pub id: String,
    pub type_id: String,
    pub key: String,
    pub label: String,
    pub field_type: String,
    pub options: Option<String>,
    pub required: i64,
    pub sort_order: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FieldValueResponse {
    pub field_id: String,
    pub key: String,
    pub label: String,
    pub field_type: String,
    pub value: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateFieldRequest {
    #[validate(length(min = 1, max = 100))]
    pub key: String,
    #[validate(length(min = 1, max = 200))]
    pub label: String,
    pub field_type: String,
    pub options: Option<Vec<String>>,
    pub required: Option<bool>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateFieldRequest {
    #[validate(length(min = 1, max = 200))]
    pub label: Option<String>,
    pub options: Option<Vec<String>>,
    pub required: Option<bool>,
    pub sort_order: Option<i64>,
}
