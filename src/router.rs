use axum::http::{header, HeaderValue, Method};
use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{
    compression::CompressionLayer, cors::CorsLayer, limit::RequestBodyLimitLayer,
    services::ServeDir, set_header::SetResponseHeaderLayer, trace::TraceLayer,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    auth::{handlers as auth_handlers, middleware::auth_middleware},
    config::Config,
    db::DbPool,
    handlers::{backup, fields, images, items, locations, lookup, stats, tags, types},
    state::AppState,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "Mikuura API", version = "0.1.0"),
    components(schemas(
        crate::auth::models::LoginRequest,
        crate::auth::models::MeResponse,
        crate::auth::models::ApiKeyResponse,
        crate::auth::models::CreateApiKeyRequest,
        crate::auth::models::CreateApiKeyResponse,
        crate::models::ItemType,
        crate::models::CreateItemTypeRequest,
        crate::models::UpdateItemTypeRequest,
        crate::models::ItemTypeField,
        crate::models::CreateFieldRequest,
        crate::models::UpdateFieldRequest,
        crate::models::ItemResponse,
        crate::models::CreateItemRequest,
        crate::models::UpdateItemRequest,
        crate::models::ImageResponse,
        crate::models::FieldValueResponse,
        crate::services::lookup::ProductInfo,
        crate::handlers::locations::Location,
        crate::handlers::locations::LocationTree,
        crate::handlers::locations::CreateLocationRequest,
        crate::handlers::locations::UpdateLocationRequest,
        crate::handlers::stats::CollectionStats,
        crate::handlers::stats::TypeStat,
        crate::handlers::stats::ConditionStat,
        crate::handlers::backup::BackupPayload,
    ))
)]
pub struct ApiDoc;

pub fn build(pool: DbPool, config: Config) -> Router {
    let data_dir = config.data_dir.clone();
    let max_body = config.max_image_mb * 1024 * 1024 + 1024 * 1024;

    let cors = {
        let origins: Vec<_> = config
            .cors_origins
            .iter()
            .filter_map(|o| o.parse::<HeaderValue>().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::COOKIE])
            .allow_credentials(true)
    };

    let state = AppState {
        pool: pool.clone(),
        config: config.clone(),
    };

    // All protected API routes — single state, single middleware registration (L1)
    let api_v1 = Router::new()
        .route("/types", get(types::list).post(types::create))
        .route(
            "/types/:id",
            get(types::get).put(types::update).delete(types::delete),
        )
        .route("/types/:id/fields", get(fields::list).post(fields::create))
        .route(
            "/types/:id/fields/:fid",
            put(fields::update).delete(fields::delete),
        )
        .route("/items/by-tag/:tag", get(items::by_asset_tag))
        .route("/items/by-barcode/:bc", get(items::by_barcode))
        .route("/items", get(items::list).post(items::create))
        .route(
            "/items/:id",
            get(items::get).put(items::update).delete(items::delete),
        )
        .route("/items/:id/images", post(images::upload))
        .route("/items/:id/images/:iid", delete(images::delete))
        .route("/items/:id/images/:iid/primary", put(images::set_primary))
        .route("/items/:id/images/reorder", put(images::reorder))
        .route("/items/:id/history", get(items::history))
        .route("/lookup/barcode/:code", get(lookup::by_barcode))
        .route("/lookup/jan/:jan", get(lookup::by_jan))
        .route("/tags/:id/qr", get(tags::qr_svg))
        .route("/tags/:id/barcode", get(tags::barcode_svg))
        .route("/locations", get(locations::list).post(locations::create))
        .route("/locations/tree", get(locations::tree))
        .route(
            "/locations/:id",
            put(locations::update).delete(locations::delete),
        )
        .route("/locations/:id/items", get(items::by_location))
        .route("/stats", get(stats::summary))
        .route("/backup/export", get(backup::export))
        .route("/backup/import", post(backup::import))
        .route("/backup/log", get(backup::log))
        .route(
            "/keys",
            get(auth_handlers::list_keys).post(auth_handlers::create_key),
        )
        .route("/keys/:id", delete(auth_handlers::delete_key))
        // User management — admin only (enforced inside each handler via require_admin)
        .route(
            "/users",
            get(auth_handlers::list_users).post(auth_handlers::create_user),
        )
        .route(
            "/users/:id",
            put(auth_handlers::update_user).delete(auth_handlers::delete_user),
        )
        .with_state(state.clone())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let auth_routes = Router::new()
        .route("/auth/login", post(auth_handlers::login))
        .route("/auth/logout", post(auth_handlers::logout))
        .route(
            "/auth/me",
            get(auth_handlers::me).route_layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/auth/password",
            put(auth_handlers::change_password).route_layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .with_state(state.clone());

    // L9: Only serve Swagger UI in debug builds
    #[cfg(debug_assertions)]
    let swagger = Router::new()
        .merge(SwaggerUi::new("/api/docs").url("/api/openapi.json", ApiDoc::openapi()));
    #[cfg(not(debug_assertions))]
    let swagger = Router::<()>::new();

    Router::new()
        .merge(swagger)
        .route("/health", get(health))
        .nest("/api/v1", api_v1)
        .nest("/api", auth_routes)
        .nest_service("/images", ServeDir::new(data_dir.join("images")))
        .fallback_service(ServeDir::new("frontend/dist").append_index_html_on_directories(true))
        // Security headers
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; \
                 script-src 'self' 'unsafe-inline'; \
                 style-src 'self' 'unsafe-inline'; \
                 img-src 'self' data: blob:; \
                 font-src 'self'; \
                 connect-src 'self'; \
                 frame-ancestors 'none'; \
                 base-uri 'self'",
            ),
        ))
        .layer(RequestBodyLimitLayer::new(max_body))
        .layer(cors)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({ "status": "ok", "service": "mikuura" }))
}
