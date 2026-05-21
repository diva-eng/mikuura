use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: u64,
    pub data_dir: PathBuf,
    pub host: String,
    pub port: u16,
    pub log_level: String,
    pub admin_username: String,
    pub admin_password: String,
    pub cors_origins: Vec<String>,
    pub max_image_mb: usize,
    /// Append `Secure` attribute to the session cookie. Enable when TLS is terminated
    /// (e.g. by Caddy). Default: false so local HTTP dev still works.
    pub secure_cookie: bool,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let jwt_secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "change-me-to-a-random-32-char-string-minimum".to_string());
        if jwt_secret.len() < 32 {
            panic!("JWT_SECRET must be at least 32 characters");
        }
        let cors_origins = std::env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://localhost:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let admin_password =
            std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "changeme".to_string());
        #[cfg(not(debug_assertions))]
        if admin_password == "changeme" {
            panic!("ADMIN_PASSWORD must be changed from the default 'changeme' in release builds");
        }
        #[cfg(debug_assertions)]
        if admin_password == "changeme" {
            tracing::warn!(
                "ADMIN_PASSWORD is still the default 'changeme' — change it before deploying"
            );
        }
        Ok(Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:///data/collection.db".to_string()),
            jwt_secret,
            jwt_expiry_hours: std::env::var("JWT_EXPIRY_HOURS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(24),
            data_dir: PathBuf::from(
                std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".to_string()),
            ),
            host: std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or(3000),
            log_level: std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            admin_username: std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string()),
            admin_password,
            cors_origins,
            max_image_mb: std::env::var("MAX_IMAGE_MB")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(20),
            secure_cookie: std::env::var("SECURE_COOKIE")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        })
    }
}
