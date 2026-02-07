use anyhow::{Context, Result};
use sqlx::{migrate::MigrateDatabase, Sqlite, SqlitePool};
use std::path::PathBuf;
use std::sync::Arc;
use tracing::instrument;

use super::core::CoreDatabase;
use super::pa_cntrl::PaCntrlDatabase;
use super::cisco_cntrl::CiscoCntrlDatabase;
use super::mist_cntrl::MistCntrlDatabase;
use super::catalyst_cntrl::CatalystCntrlDatabase;
use super::omni::OmniDatabase;
use super::analysis::AnalysisDatabase;
use super::infrastructure::InfrastructureDatabase;
use super::automation::AutomationDatabase;
use super::monitoring::MonitoringDatabase;
use super::config::ConfigDatabase;

// Import DatabaseHealth from parent module  
use crate::database::DatabaseHealth;

/// Database manager that coordinates multiple database instances
#[derive(Debug, Clone)]
pub struct DatabaseManager {
    pub core: Arc<CoreDatabase>,
    pub pa_cntrl: Arc<PaCntrlDatabase>,
    pub cisco_cntrl: Arc<CiscoCntrlDatabase>,
    pub mist_cntrl: Arc<MistCntrlDatabase>,
    pub catalyst_cntrl: Arc<CatalystCntrlDatabase>,
    pub omni: Arc<OmniDatabase>,
    pub analysis: Arc<AnalysisDatabase>,
    pub infrastructure: Arc<InfrastructureDatabase>,
    pub automation: Arc<AutomationDatabase>,
    pub monitoring: Arc<MonitoringDatabase>,
    pub config: Arc<ConfigDatabase>,
}

impl DatabaseManager {
    /// Initialize all databases
    #[instrument(skip_all)]
    pub async fn new() -> Result<Self> {
        tracing::info!("[DatabaseManager] Starting initialization...");
        
        let databases_dir = Self::get_databases_dir()?;
        tracing::info!("[DatabaseManager] Databases directory resolved: {}", databases_dir.display());

        // Initialize databases sequentially to reduce stack pressure and improve error isolation
        // Core database first (most critical)
        tracing::info!("[DatabaseManager] Initializing core database...");
        let core = CoreDatabase::new(&databases_dir).await
            .context("Failed to initialize core database")?;
        tracing::info!("[DatabaseManager] Core database initialized successfully");
        
        // Then other critical databases
        tracing::info!("[DatabaseManager] Initializing PA-CNTRL database...");
        let pa_cntrl = PaCntrlDatabase::new(&databases_dir).await
            .context("Failed to initialize PA-CNTRL database")?;
        tracing::info!("[DatabaseManager] PA-CNTRL database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Cisco CNTRL database...");
        let cisco_cntrl = CiscoCntrlDatabase::new(&databases_dir).await
            .context("Failed to initialize Cisco CNTRL database")?;
        tracing::info!("[DatabaseManager] Cisco CNTRL database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Mist CNTRL database...");
        let mist_cntrl = MistCntrlDatabase::new(&databases_dir).await
            .context("Failed to initialize Mist CNTRL database")?;
        tracing::info!("[DatabaseManager] Mist CNTRL database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Catalyst CNTRL database...");
        let catalyst_cntrl = CatalystCntrlDatabase::new(&databases_dir).await
            .context("Failed to initialize Catalyst CNTRL database")?;
        tracing::info!("[DatabaseManager] Catalyst CNTRL database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing OMNI database...");
        let omni = OmniDatabase::new(&databases_dir).await
            .context("Failed to initialize OMNI database")?;
        tracing::info!("[DatabaseManager] OMNI database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Analysis database...");
        let analysis = AnalysisDatabase::new(&databases_dir).await
            .context("Failed to initialize Analysis database")?;
        tracing::info!("[DatabaseManager] Analysis database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Infrastructure database...");
        let infrastructure = InfrastructureDatabase::new(&databases_dir).await
            .context("Failed to initialize Infrastructure database")?;
        tracing::info!("[DatabaseManager] Infrastructure database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Automation database...");
        let automation = AutomationDatabase::new(&databases_dir).await
            .context("Failed to initialize Automation database")?;
        tracing::info!("[DatabaseManager] Automation database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Monitoring database...");
        let monitoring = MonitoringDatabase::new(&databases_dir).await
            .context("Failed to initialize Monitoring database")?;
        tracing::info!("[DatabaseManager] Monitoring database initialized successfully");
        
        tracing::info!("[DatabaseManager] Initializing Config database...");
        let config = ConfigDatabase::new(&databases_dir).await
            .context("Failed to initialize Config database")?;
        tracing::info!("[DatabaseManager] Config database initialized successfully");

        tracing::info!("[DatabaseManager] All databases initialized, creating DatabaseManager struct...");
        
        // Create the struct - this is where stack overflow might occur
        let manager = Self {
            core: Arc::new(core),
            pa_cntrl: Arc::new(pa_cntrl),
            cisco_cntrl: Arc::new(cisco_cntrl),
            mist_cntrl: Arc::new(mist_cntrl),
            catalyst_cntrl: Arc::new(catalyst_cntrl),
            omni: Arc::new(omni),
            analysis: Arc::new(analysis),
            infrastructure: Arc::new(infrastructure),
            automation: Arc::new(automation),
            monitoring: Arc::new(monitoring),
            config: Arc::new(config),
        };
        
        tracing::info!("[DatabaseManager] DatabaseManager struct created successfully");
        Ok(manager)
    }

    /// Get the databases directory path
    /// Uses project root - simplified to avoid stack overflow
    pub fn get_databases_dir() -> Result<PathBuf> {
        let current_dir = std::env::current_dir()
            .context("Failed to get current directory")?;
        
        // If we're in src-tauri, go up one level to project root
        let project_root = if current_dir.file_name()
            .and_then(|n| n.to_str()) == Some("src-tauri") {
            current_dir.parent()
                .ok_or_else(|| anyhow::anyhow!("Could not get parent directory of src-tauri"))?
                .to_path_buf()
        } else {
            // Walk up directory tree looking for project root (max 5 levels)
            let mut search_dir = current_dir.clone();
            let mut found_root = false;
            
            for _ in 0..5 {
                // Check if this directory has project markers
                if search_dir.join("package.json").exists() || search_dir.join("src-tauri").is_dir() {
                    found_root = true;
                    break;
                }
                if let Some(parent) = search_dir.parent() {
                    search_dir = parent.to_path_buf();
                } else {
                    break;
                }
            }
            
            if found_root {
                search_dir
            } else {
                // Fallback to current directory
                current_dir
            }
        };
        
        let databases_dir = project_root.join("databases");
        std::fs::create_dir_all(&databases_dir)
            .context("Failed to create databases directory")?;
        
        tracing::debug!("Using databases directory: {}", databases_dir.display());
        Ok(databases_dir)
    }

    /// Get public path to databases directory (for API endpoints)
    pub fn get_databases_dir_public() -> Result<PathBuf> {
        Self::get_databases_dir()
    }

    /// Health check for all databases
    pub async fn health_check_all(&self) -> Result<Vec<(String, bool)>> {
        let results: Vec<(String, bool)> = vec![
            ("core".to_string(), self.core.health_check().await.is_ok()),
            ("pa_cntrl".to_string(), self.pa_cntrl.health_check().await.is_ok()),
            ("cisco_cntrl".to_string(), self.cisco_cntrl.health_check().await.is_ok()),
            ("mist_cntrl".to_string(), self.mist_cntrl.health_check().await.is_ok()),
            ("catalyst_cntrl".to_string(), self.catalyst_cntrl.health_check().await.is_ok()),
            ("omni".to_string(), self.omni.health_check().await.is_ok()),
            ("analysis".to_string(), self.analysis.health_check().await.is_ok()),
            ("infrastructure".to_string(), self.infrastructure.health_check().await.is_ok()),
            ("automation".to_string(), self.automation.health_check().await.is_ok()),
            ("monitoring".to_string(), self.monitoring.health_check().await.is_ok()),
            ("config".to_string(), self.config.health_check().await.is_ok()),
        ];

        Ok(results)
    }
}

/// Helper function to create and configure a SQLite database connection
pub async fn create_database_connection(db_path: &PathBuf, db_name: &str) -> Result<SqlitePool> {
    tracing::debug!("[create_database_connection] Starting connection for {} at {}", db_name, db_path.display());
    let db_url = format!("sqlite:{}", db_path.display());

    // Ensure database directory exists
    if let Some(parent) = db_path.parent() {
        tracing::debug!("[create_database_connection] Ensuring parent directory exists for {}...", db_name);
        std::fs::create_dir_all(parent)
            .context(format!("Failed to create database directory for {}", db_name))?;
    }

    // Create database if it doesn't exist
    tracing::debug!("[create_database_connection] Checking if {} database exists...", db_name);
    let db_exists = Sqlite::database_exists(&db_url).await.unwrap_or(false);
    
    if !db_exists {
        tracing::info!("[create_database_connection] Creating {} database at: {}", db_name, db_path.display());
        Sqlite::create_database(&db_url).await
            .context(format!("Failed to create {} database", db_name))?;
        tracing::debug!("[create_database_connection] {} database created successfully", db_name);
    } else {
        tracing::debug!("[create_database_connection] {} database already exists", db_name);
        // Database exists - check for stale WAL files and checkpoint if needed
        let wal_path = db_path.with_extension("db-wal");
        let shm_path = db_path.with_extension("db-shm");
        
        // Try to open a temporary connection to checkpoint WAL if it exists
        // This helps recover from crashes
        if wal_path.exists() || shm_path.exists() {
            tracing::debug!("[create_database_connection] Found WAL/SHM files for {}, will checkpoint after connecting...", db_name);
            // We'll checkpoint after connecting
        }
    }

    // Connect to database with WAL mode enabled
    tracing::debug!("[create_database_connection] Connecting to {} database pool...", db_name);
    // Retry connection up to 3 times with exponential backoff to handle transient lock issues
    let mut pool = None;
    let mut last_error = None;
    for attempt in 1..=3 {
        tracing::debug!("[create_database_connection] {} connection attempt {}/3...", db_name, attempt);
        match SqlitePool::connect(&format!("{}?mode=rwc", db_url)).await {
            Ok(p) => {
                tracing::debug!("[create_database_connection] {} database pool connected successfully", db_name);
                pool = Some(p);
                break;
            }
            Err(e) => {
                last_error = Some(e);
                if attempt < 3 {
                    let delay_ms = 100 * attempt; // 100ms, 200ms, 300ms
                    tracing::warn!(
                        "[create_database_connection] Failed to connect to {} database (attempt {}/3), retrying in {}ms: {}",
                        db_name, attempt, delay_ms, last_error.as_ref().unwrap()
                    );
                    tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms)).await;
                }
            }
        }
    }
    
    let pool = pool.ok_or_else(|| {
        anyhow::anyhow!(
            "Failed to connect to {} database after 3 attempts: {}",
            db_name,
            last_error.map(|e| e.to_string()).unwrap_or_else(|| "Unknown error".to_string())
        )
    })?;

    // Enable WAL mode for better concurrency and performance
    tracing::debug!("[create_database_connection] Enabling WAL mode for {}...", db_name);
    sqlx::query("PRAGMA journal_mode=WAL")
        .execute(&pool)
        .await
        .context(format!("Failed to enable WAL mode for {}", db_name))?;
    
    // Checkpoint WAL to ensure clean state (helps recover from crashes)
    tracing::debug!("[create_database_connection] Checkpointing WAL for {}...", db_name);
    let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await;

    // Set synchronous mode for better performance (still safe with WAL)
    tracing::debug!("[create_database_connection] Setting synchronous mode for {}...", db_name);
    sqlx::query("PRAGMA synchronous=NORMAL")
        .execute(&pool)
        .await
        .context(format!("Failed to set synchronous mode for {}", db_name))?;

    // Set foreign keys enforcement
    tracing::debug!("[create_database_connection] Enabling foreign keys for {}...", db_name);
    sqlx::query("PRAGMA foreign_keys=ON")
        .execute(&pool)
        .await
        .context(format!("Failed to enable foreign keys for {}", db_name))?;

    // Verify database integrity
    tracing::debug!("[create_database_connection] Running integrity check for {}...", db_name);
    let result: (String,) = sqlx::query_as("PRAGMA quick_check")
        .fetch_one(&pool)
        .await
        .context(format!("Failed to run integrity check for {}", db_name))?;

    if result.0 != "ok" {
        tracing::error!("[create_database_connection] Integrity check failed for {}: {}", db_name, result.0);
        return Err(anyhow::anyhow!("Database integrity check failed for {}: {}", db_name, result.0));
    }

    tracing::info!("[create_database_connection] {} database initialized successfully at: {}", db_name, db_path.display());
    Ok(pool)
}
