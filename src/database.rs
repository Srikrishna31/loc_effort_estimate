//! Shared SQLx connection setup and schema for report caching and the dashboard.
use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::Path;
use std::str::FromStr;

pub(crate) fn options(input: &str) -> Result<SqliteConnectOptions> {
    if input.starts_with("sqlite:") {
        SqliteConnectOptions::from_str(input)
            .with_context(|| format!("parsing SQLite database URL '{input}'"))
    } else {
        Ok(path_options(Path::new(input)))
    }
}

pub(crate) fn path_options(path: &Path) -> SqliteConnectOptions {
    SqliteConnectOptions::new().filename(path)
}

pub(crate) async fn connect(opts: SqliteConnectOptions) -> Result<SqlitePool> {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opts.create_if_missing(true))
        .await
        .context("connecting to SQLite database")
}

pub(crate) async fn migrate(pool: &SqlitePool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("running shared SQLite schema migrations")
}
