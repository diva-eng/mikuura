use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ProductInfo {
    pub name: Option<String>,
    pub series: Option<String>,
    pub manufacturer: Option<String>,
    pub image_url: Option<String>,
    pub source: String,
}

/// Stub lookup — no external calls currently.
/// Wire up a real provider (GS1, JAN lookup, Barcode Lookup API, etc.) here
/// when ready. The handler interface is stable.
pub async fn lookup_barcode(_barcode: &str) -> anyhow::Result<ProductInfo> {
    Ok(ProductInfo {
        name: None,
        series: None,
        manufacturer: None,
        image_url: None,
        source: "not_configured".to_string(),
    })
}
