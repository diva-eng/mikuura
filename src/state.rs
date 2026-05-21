use crate::{config::Config, db::DbPool};

/// Unified application state shared across all handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub config: Config,
}
