//! EV-TRACKR Database Module

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions, SqliteConnectOptions};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;

pub struct EvDatabase {
    pub pool: SqlitePool,
}

lazy_static::lazy_static! {
    pub static ref EV_DB: Arc<Mutex<Option<EvDatabase>>> = Arc::new(Mutex::new(None));
}

pub fn get_ev_data_dir() -> PathBuf {
    let app_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("com.vortex.evtracker");

    fs::create_dir_all(&app_dir).ok();
    app_dir
}

pub fn get_ev_attachments_dir() -> PathBuf {
    let attachments_dir = get_ev_data_dir().join("attachments");
    fs::create_dir_all(&attachments_dir).ok();
    attachments_dir
}

pub async fn init_ev_database() -> Result<EvDatabase, Box<dyn std::error::Error + Send + Sync>> {
    let db_path = get_ev_data_dir().join("ev_tracker.db");

    // Use SqliteConnectOptions to avoid URL parsing issues on Windows
    let options = SqliteConnectOptions::new()
        .filename(&db_path)
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    // Run migrations
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS ev_tickets (
            id TEXT PRIMARY KEY,
            ticket_number TEXT NOT NULL,
            contact_name TEXT NOT NULL,
            contact_number TEXT DEFAULT '',
            title TEXT NOT NULL,
            description TEXT DEFAULT '',
            status TEXT NOT NULL DEFAULT 'open',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            closed_at TEXT
        )"
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS ev_ticket_updates (
            id TEXT PRIMARY KEY,
            ticket_id TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (ticket_id) REFERENCES ev_tickets(id) ON DELETE CASCADE
        )"
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS ev_attachments (
            id TEXT PRIMARY KEY,
            ticket_id TEXT NOT NULL,
            filename TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            file_path TEXT NOT NULL,
            size INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            FOREIGN KEY (ticket_id) REFERENCES ev_tickets(id) ON DELETE CASCADE
        )"
    )
    .execute(&pool)
    .await?;

    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_ev_tickets_status ON ev_tickets(status)")
        .execute(&pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_ev_tickets_created ON ev_tickets(created_at)")
        .execute(&pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_ev_ticket_updates_ticket ON ev_ticket_updates(ticket_id)")
        .execute(&pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_ev_attachments_ticket ON ev_attachments(ticket_id)")
        .execute(&pool)
        .await?;

    Ok(EvDatabase { pool })
}

pub async fn ensure_db() -> Result<(), String> {
    // Check without holding lock across await
    {
        let db = EV_DB.lock();
        if db.is_some() {
            return Ok(());
        }
    }

    // Initialize outside of lock
    let database = init_ev_database().await.map_err(|e| e.to_string())?;

    // Take lock again to set
    let mut db = EV_DB.lock();
    if db.is_none() {
        *db = Some(database);
    }
    Ok(())
}

pub fn get_pool() -> Result<SqlitePool, String> {
    let db = EV_DB.lock();
    db.as_ref()
        .map(|d| d.pool.clone())
        .ok_or_else(|| "Database not initialized".to_string())
}
