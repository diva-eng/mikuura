mod auth;
mod config;
mod db;
mod errors;
mod handlers;
mod models;
mod router;
mod services;
mod state;

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let cfg = config::Config::from_env()?;

    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&cfg.log_level));

    #[cfg(debug_assertions)]
    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().pretty())
        .init();

    #[cfg(not(debug_assertions))]
    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().json())
        .init();

    tokio::fs::create_dir_all(cfg.data_dir.join("images")).await?;

    let pool = db::init_pool(&cfg.database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    seed_admin(&pool, &cfg).await?;

    let addr = format!("{}:{}", cfg.host, cfg.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Mikuura listening on http://{}", addr);

    let app = router::build(pool, cfg);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn seed_admin(pool: &db::DbPool, cfg: &config::Config) -> anyhow::Result<()> {
    let count: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if count == 0 {
        use argon2::{
            password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
            Argon2,
        };
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(cfg.admin_password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("password hash error: {}", e))?
            .to_string();
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query!(
            "INSERT INTO users (id, username, password_hash, role) VALUES (?, ?, ?, 'admin')",
            id,
            cfg.admin_username,
            hash
        )
        .execute(pool)
        .await?;
        tracing::info!("Created admin user '{}'", cfg.admin_username);
    }

    Ok(())
}
