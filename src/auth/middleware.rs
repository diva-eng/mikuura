use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use sha2::{Digest, Sha256};

use crate::{
    auth::models::{AuthUser, Claims},
    errors::AppError,
    state::AppState,
};

pub async fn auth_middleware(
    State(AppState { pool, config }): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Try JWT cookie — parse per RFC 6265: name=value pairs separated by "; "
    let cookie_token = req
        .headers()
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| {
            s.split(';').find_map(|part| {
                let part = part.trim();
                let (name, value) = part.split_once('=')?;
                if name.trim() == "token" {
                    Some(value.trim().to_string())
                } else {
                    None
                }
            })
        });

    if let Some(token) = cookie_token {
        let key = DecodingKey::from_secret(config.jwt_secret.as_bytes());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        validation.validate_nbf = true;
        if let Ok(data) = decode::<Claims>(&token, &key, &validation) {
            req.extensions_mut().insert(AuthUser {
                user_id: data.claims.sub,
                username: data.claims.username,
                scope: data.claims.scope,
                role: data.claims.role,
            });
            return Ok(next.run(req).await);
        }
    }

    // Try Bearer API key
    let bearer = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").map(|s| s.to_string()));

    if let Some(raw_key) = bearer {
        let hash = format!("{:x}", Sha256::digest(raw_key.as_bytes()));
        let row = sqlx::query!(
            r#"SELECT id as "id!", expires_at, scope as "scope!" FROM api_keys WHERE key_hash = ?"#,
            hash
        )
        .fetch_optional(&pool)
        .await
        .map_err(AppError::DatabaseError)?;

        if let Some(row) = row {
            // Check expiry — reject if expires_at is set and in the past
            if let Some(ref exp) = row.expires_at {
                let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
                if exp.as_str() < now.as_str() {
                    return Err(AppError::Unauthorized);
                }
            }

            let _ = sqlx::query!(
                "UPDATE api_keys SET last_used_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = ?",
                row.id
            )
            .execute(&pool)
            .await;

            req.extensions_mut().insert(AuthUser {
                user_id: row.id,
                username: "api_key".to_string(),
                scope: row.scope,
                // API keys are not tied to a user account role; treat as regular user.
                // Admin management endpoints require a browser JWT session.
                role: "user".to_string(),
            });
            return Ok(next.run(req).await);
        }
    }

    Err(AppError::Unauthorized)
}
