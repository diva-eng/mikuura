use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
};
use axum::{
    extract::{Extension, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{encode, EncodingKey, Header};
use rand::Rng;
use sha2::{Digest, Sha256};
use validator::Validate;

use crate::{
    auth::{
        models::{
            ApiKey, ApiKeyResponse, AuthUser, ChangePasswordRequest, Claims, CreateApiKeyRequest,
            CreateApiKeyResponse, CreateUserRequest, LoginRequest, MeResponse, UpdateUserRequest,
            User,
        },
        rate_limit::check_login_rate,
    },
    errors::{require_admin, require_write, AppError},
    state::AppState,
};

pub async fn login(
    State(AppState { pool, config }): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<LoginRequest>,
) -> Result<Response, AppError> {
    // Rate limiting: take the rightmost IP from X-Forwarded-For (added by Caddy, not spoofable
    // by the client). Fall back to X-Real-IP, then "unknown".
    let ip = headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next_back()) // rightmost = proxy-appended, not client-controlled
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    if !check_login_rate(&pool, &ip).await? {
        return Err(AppError::RateLimited);
    }

    body.validate().map_err(AppError::ValidationError)?;

    let user = sqlx::query!(
        r#"SELECT id as "id!", username as "username!", password_hash as "password_hash!", role as "role!" FROM users WHERE username = ?"#,
        body.username
    )
    .fetch_optional(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or(AppError::Unauthorized)?;

    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|e| AppError::InternalError(anyhow::anyhow!("password hash error: {}", e)))?;
    Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized)?;

    let now = chrono::Utc::now();
    let expiry = chrono::Duration::hours(config.jwt_expiry_hours as i64);
    let exp = (now + expiry).timestamp() as usize;
    let max_age = config.jwt_expiry_hours * 3600;
    let claims = Claims {
        sub: user.id.clone(),
        username: user.username.clone(),
        scope: "full".to_string(), // browser sessions always have full scope
        role: user.role.clone(),
        exp,
        iat: now.timestamp() as usize,
        nbf: now.timestamp() as usize,
    };

    let header = Header {
        alg: jsonwebtoken::Algorithm::HS256,
        ..Default::default()
    };
    let token = encode(
        &header,
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalError(e.into()))?;

    let secure_attr = if config.secure_cookie { "; Secure" } else { "" };
    let cookie = format!(
        "token={}; HttpOnly; SameSite=Strict; Path=/; Max-Age={}{}",
        token, max_age, secure_attr
    );
    Ok((
        StatusCode::OK,
        [(header::SET_COOKIE, cookie)],
        Json(serde_json::json!({ "message": "ok" })),
    )
        .into_response())
}

pub async fn logout(State(AppState { pool: _, config }): State<AppState>) -> impl IntoResponse {
    let secure_attr = if config.secure_cookie { "; Secure" } else { "" };
    let cookie = format!(
        "token=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{}",
        secure_attr
    );
    (
        StatusCode::OK,
        [(header::SET_COOKIE, cookie)],
        Json(serde_json::json!({ "message": "ok" })),
    )
}

pub async fn me(
    State(AppState { pool: _, config }): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> impl IntoResponse {
    // Warn admins when the ADMIN_PASSWORD env var is still the factory default.
    let warn_default_password = user.is_admin() && config.admin_password == "changeme";
    Json(MeResponse {
        user_id: user.user_id,
        username: user.username,
        role: user.role,
        warn_default_password,
    })
}

// ── User management (admin only) ─────────────────────────────────────────────

pub async fn list_users(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&user)?;
    let users = sqlx::query_as!(
        User,
        r#"SELECT id as "id!", username as "username!", role as "role!", created_at as "created_at!", updated_at as "updated_at!" FROM users ORDER BY created_at ASC"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;
    Ok(Json(users))
}

pub async fn create_user(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    // Validate role
    let role = body.role.as_deref().unwrap_or("user");
    if role != "admin" && role != "user" {
        return Err(AppError::Conflict("Role must be 'admin' or 'user'".to_string()));
    }

    // Check username uniqueness
    let exists: i64 =
        sqlx::query_scalar!("SELECT COUNT(*) FROM users WHERE username = ?", body.username)
            .fetch_one(&pool)
            .await
            .map_err(AppError::DatabaseError)?;
    if exists > 0 {
        return Err(AppError::Conflict(format!(
            "Username '{}' is already taken",
            body.username
        )));
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| AppError::InternalError(anyhow::anyhow!("hash error: {}", e)))?
        .to_string();
    let id = uuid::Uuid::new_v4().to_string();

    sqlx::query!(
        "INSERT INTO users (id, username, password_hash, role) VALUES (?, ?, ?, ?)",
        id,
        body.username,
        hash,
        role
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let created = sqlx::query_as!(
        User,
        r#"SELECT id as "id!", username as "username!", role as "role!", created_at as "created_at!", updated_at as "updated_at!" FROM users WHERE id = ?"#,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn update_user(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(caller): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&caller)?;
    body.validate().map_err(AppError::ValidationError)?;

    // Validate role if provided
    if let Some(ref r) = body.role {
        if r != "admin" && r != "user" {
            return Err(AppError::Conflict("Role must be 'admin' or 'user'".to_string()));
        }
    }

    // Ensure target user exists
    let exists: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM users WHERE id = ?", id)
        .fetch_one(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("User {} not found", id)));
    }

    // Check new username uniqueness if changing
    if let Some(ref uname) = body.username {
        let taken: i64 =
            sqlx::query_scalar!("SELECT COUNT(*) FROM users WHERE username = ? AND id != ?", uname, id)
                .fetch_one(&pool)
                .await
                .map_err(AppError::DatabaseError)?;
        if taken > 0 {
            return Err(AppError::Conflict(format!(
                "Username '{}' is already taken",
                uname
            )));
        }
    }

    // Update fields that were provided
    if let Some(ref uname) = body.username {
        sqlx::query!(
            "UPDATE users SET username = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = ?",
            uname, id
        )
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    }

    if let Some(ref pw) = body.password {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(pw.as_bytes(), &salt)
            .map_err(|e| AppError::InternalError(anyhow::anyhow!("hash error: {}", e)))?
            .to_string();
        sqlx::query!(
            "UPDATE users SET password_hash = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = ?",
            hash, id
        )
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    }

    if let Some(ref role) = body.role {
        sqlx::query!(
            "UPDATE users SET role = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = ?",
            role, id
        )
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;
    }

    let updated = sqlx::query_as!(
        User,
        r#"SELECT id as "id!", username as "username!", role as "role!", created_at as "created_at!", updated_at as "updated_at!" FROM users WHERE id = ?"#,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(updated))
}

pub async fn delete_user(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(caller): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_admin(&caller)?;

    // Cannot delete yourself
    if caller.user_id == id {
        return Err(AppError::Conflict(
            "You cannot delete your own account".to_string(),
        ));
    }

    // Ensure at least one admin remains after deletion
    let target_role: Option<String> =
        sqlx::query_scalar!("SELECT role FROM users WHERE id = ?", id)
            .fetch_optional(&pool)
            .await
            .map_err(AppError::DatabaseError)?;

    let Some(role) = target_role else {
        return Err(AppError::NotFound(format!("User {} not found", id)));
    };

    if role == "admin" {
        let admin_count: i64 =
            sqlx::query_scalar!("SELECT COUNT(*) FROM users WHERE role = 'admin'")
                .fetch_one(&pool)
                .await
                .map_err(AppError::DatabaseError)?;
        if admin_count <= 1 {
            return Err(AppError::Conflict(
                "Cannot delete the last admin account".to_string(),
            ));
        }
    }

    sqlx::query!("DELETE FROM users WHERE id = ?", id)
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    Ok(StatusCode::NO_CONTENT)
}

// ── API keys ─────────────────────────────────────────────────────────────────

pub async fn list_keys(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<impl IntoResponse, AppError> {
    let keys = sqlx::query_as!(
        ApiKey,
        r#"SELECT id as "id!", label as "label!", key_hash as "key_hash!", key_prefix as "key_prefix!", last_used_at, created_at as "created_at!", expires_at, scope as "scope!" FROM api_keys ORDER BY created_at DESC"#
    )
    .fetch_all(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let resp: Vec<ApiKeyResponse> = keys
        .into_iter()
        .map(|k| ApiKeyResponse {
            id: k.id,
            label: k.label,
            key_prefix: k.key_prefix,
            last_used_at: k.last_used_at,
            created_at: k.created_at,
            expires_at: k.expires_at,
            scope: k.scope,
        })
        .collect();

    Ok(Json(resp))
}

pub async fn create_key(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<CreateApiKeyRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let random_bytes: Vec<u8> = rand::thread_rng()
        .sample_iter(rand::distributions::Standard)
        .take(16)
        .collect();
    let raw_key = format!("miku_{}", hex::encode(&random_bytes));
    let key_prefix = raw_key.chars().take(9).collect::<String>();
    let key_hash = format!("{:x}", Sha256::digest(raw_key.as_bytes()));
    let id = uuid::Uuid::new_v4().to_string();
    let scope = body.scope.unwrap_or_else(|| "full".to_string());
    let expires_at = body.expires_at.as_deref();

    sqlx::query!(
        "INSERT INTO api_keys (id, label, key_hash, key_prefix, expires_at, scope) VALUES (?, ?, ?, ?, ?, ?)",
        id, body.label, key_hash, key_prefix, expires_at, scope
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    let created_at = sqlx::query_scalar!(
        r#"SELECT created_at as "created_at!" FROM api_keys WHERE id = ?"#,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateApiKeyResponse {
            id,
            label: body.label,
            key_prefix,
            key: raw_key,
            created_at,
            expires_at: body.expires_at,
            scope,
        }),
    ))
}

pub async fn delete_key(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    let result = sqlx::query!("DELETE FROM api_keys WHERE id = ?", id)
        .execute(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("API key {} not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_password(
    State(AppState { pool, config: _ }): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(body): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    require_write(&user)?;
    body.validate().map_err(AppError::ValidationError)?;

    let row = sqlx::query!(
        r#"SELECT password_hash as "password_hash!" FROM users WHERE id = ?"#,
        user.user_id
    )
    .fetch_optional(&pool)
    .await
    .map_err(AppError::DatabaseError)?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let parsed = PasswordHash::new(&row.password_hash)
        .map_err(|e| AppError::InternalError(anyhow::anyhow!("hash parse: {}", e)))?;
    Argon2::default()
        .verify_password(body.current_password.as_bytes(), &parsed)
        .map_err(|_| AppError::Conflict("Current password is incorrect".to_string()))?;

    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(body.new_password.as_bytes(), &salt)
        .map_err(|e| AppError::InternalError(anyhow::anyhow!("hash: {}", e)))?
        .to_string();

    sqlx::query!(
        "UPDATE users SET password_hash = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = ?",
        new_hash,
        user.user_id
    )
    .execute(&pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(Json(serde_json::json!({ "message": "password changed" })))
}
