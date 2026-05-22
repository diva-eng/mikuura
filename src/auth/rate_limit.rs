use crate::{db::DbPool, errors::AppError};

const WINDOW_SECONDS: i64 = 60;
const MAX_ATTEMPTS: i64 = 10;

/// Returns false if the IP has exceeded MAX_ATTEMPTS in the last WINDOW_SECONDS.
/// Records the attempt in the DB so it persists across restarts.
/// Also prunes entries older than 10 minutes to keep the table small.
pub async fn check_login_rate(pool: &DbPool, ip: &str) -> Result<bool, AppError> {
    let window = format!("-{} seconds", WINDOW_SECONDS);

    // Check BEFORE recording so the Nth attempt is also blocked correctly.
    let count: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) as "c!" FROM login_attempts
           WHERE ip = ? AND attempted_at >= strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?)"#,
        ip,
        window
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    if count >= MAX_ATTEMPTS {
        return Ok(false);
    }

    // Record this attempt only if not already rate-limited
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query!("INSERT INTO login_attempts (id, ip) VALUES (?, ?)", id, ip)
        .execute(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    // Prune stale entries (best-effort, ignore errors)
    let _ = sqlx::query!(
        "DELETE FROM login_attempts WHERE attempted_at < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-10 minutes')"
    )
    .execute(pool)
    .await;

    Ok(true)
}
