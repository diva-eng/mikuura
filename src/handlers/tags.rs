use axum::{
    extract::{Extension, Path, State},
    http::header,
    response::IntoResponse,
};
use qrcode::{render::svg, QrCode};

use crate::{auth::models::AuthUser, errors::AppError, state::AppState};

pub async fn qr_svg(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = sqlx::query!("SELECT asset_tag FROM items WHERE id = ?", id)
        .fetch_optional(&pool)
        .await
        .map_err(AppError::DatabaseError)?
        .ok_or_else(|| AppError::NotFound(format!("Item {} not found", id)))?;

    let tag = item.asset_tag.unwrap_or_else(|| id.clone());
    let code = QrCode::new(tag.as_bytes()).map_err(|e| AppError::InternalError(e.into()))?;

    let svg_str = code.render::<svg::Color>().min_dimensions(200, 200).build();

    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg_str))
}

pub async fn barcode_svg(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let item = sqlx::query!("SELECT asset_tag FROM items WHERE id = ?", id)
        .fetch_optional(&pool)
        .await
        .map_err(AppError::DatabaseError)?
        .ok_or_else(|| AppError::NotFound(format!("Item {} not found", id)))?;

    let tag = item.asset_tag.unwrap_or_else(|| id.clone());

    // Simple Code128-style SVG barcode representation
    let svg_str = generate_simple_barcode_svg(&tag);

    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg_str))
}

fn generate_simple_barcode_svg(text: &str) -> String {
    // Generate a simple visual barcode SVG using the QR code library
    // as a placeholder — replace with a dedicated barcode crate if needed
    let code = qrcode::QrCode::new(text.as_bytes())
        .unwrap_or_else(|_| qrcode::QrCode::new(b"ERROR").expect("fallback qr"));
    code.render::<qrcode::render::svg::Color>()
        .min_dimensions(300, 100)
        .build()
}
