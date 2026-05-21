use axum::{
    extract::{Extension, Path, State},
    response::IntoResponse,
    Json,
};

use crate::{
    auth::models::AuthUser, errors::AppError, services::lookup as lookup_service, state::AppState,
};

pub async fn by_barcode(
    State(AppState { pool: _pool, .. }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let info = lookup_service::lookup_barcode(&code).await?;
    Ok(Json(info))
}

pub async fn by_jan(
    State(AppState { pool: _pool, .. }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(jan): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let info = lookup_service::lookup_barcode(&jan).await?;
    Ok(Json(info))
}
