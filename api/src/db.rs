#[cfg(feature = "server")]
use dioxus::prelude::ServerFnError;
#[cfg(feature = "server")]
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};

#[cfg(feature = "server")]
static DB: tokio::sync::OnceCell<sqlx::SqlitePool> = tokio::sync::OnceCell::const_new();

#[cfg(feature = "server")]
pub async fn get_db() -> Result<&'static sqlx::SqlitePool, ServerFnError> {
    DB.get_or_try_init(|| async {
        let db_url =
            std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:database.db".to_string());
        tracing::info!("Connecting to database: {db_url}");
        let pool = init_pool(&db_url).await;
        match &pool {
            Ok(_) => tracing::info!("Database ready"),
            Err(e) => tracing::error!("Database initialisation failed: {e}"),
        }
        pool
    })
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

/// Eagerly initialise the database pool. Call this on startup to surface errors early.
#[cfg(feature = "server")]
pub async fn init_db() -> Result<(), ServerFnError> {
    get_db().await?;
    Ok(())
}

use std::str::FromStr;

#[cfg(feature = "server")]
pub async fn init_pool(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(db_url)?.create_if_missing(true);

    let pool = SqlitePoolOptions::new().connect_with(options).await?;

    tracing::info!("Running database migrations");
    sqlx::migrate!("src/migrations").run(&pool).await?;
    tracing::info!("Migrations complete");

    Ok(pool)
}
