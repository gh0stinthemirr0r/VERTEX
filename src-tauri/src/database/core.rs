use anyhow::{Context, Result};
use sqlx::{SqlitePool, Row};
use std::path::PathBuf;
use super::base::BaseDatabase;
use super::manager::DatabaseManager;
use crate::database::DatabaseHealth;

/// Core database containing authentication, connections, and settings
#[derive(Debug, Clone)]
pub struct CoreDatabase {
    base: BaseDatabase,
}

impl CoreDatabase {
    pub async fn new(databases_dir: &PathBuf) -> Result<Self> {
        let base = BaseDatabase::new(databases_dir, "core").await?;
        let db = Self { base };
        
        // Run migrations
        db.run_migrations().await?;
        
        // Seed initial admin user if no users exist
        db.seed_admin_user().await?;
        
        Ok(db)
    }

    pub fn pool(&self) -> &SqlitePool {
        self.base.pool()
    }

    pub fn get_db_path(&self) -> Result<PathBuf> {
        self.base.get_db_path()
    }

    pub async fn health_check(&self) -> Result<DatabaseHealth> {
        self.base.health_check().await
    }

    async fn run_migrations(&self) -> Result<()> {
        let pool = self.pool();
        
        // Create users table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                email TEXT NOT NULL UNIQUE,
                username TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                first_name TEXT,
                last_name TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_login TEXT,
                is_active BOOLEAN NOT NULL DEFAULT 1,
                is_admin BOOLEAN NOT NULL DEFAULT 0,
                password_change_required BOOLEAN NOT NULL DEFAULT 0,
                password_changed_at TEXT,
                is_elevated BOOLEAN NOT NULL DEFAULT 0,
                platform_access TEXT NOT NULL DEFAULT '{"pa_cntrl":false,"ise_cntrl":false,"catalyst_cntrl":false,"mist_cntrl":false,"cntrl_omni":false,"aaron_cntrl":false}',
                auth_type TEXT NOT NULL DEFAULT 'local',
                ad_config_id TEXT,
                ad_user_dn TEXT
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create sessions table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                token_hash TEXT NOT NULL,
                created_at TEXT NOT NULL,
                last_activity TEXT NOT NULL,
                expires_at TEXT NOT NULL,
                ip_address TEXT,
                user_agent TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create connections table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS connections (
                id TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                kind TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                username TEXT NOT NULL,
                tls_mode TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                is_active BOOLEAN NOT NULL DEFAULT 1,
                user_id TEXT,
                is_global BOOLEAN NOT NULL DEFAULT 1,
                a_account_credential_id TEXT,
                tested BOOLEAN NOT NULL DEFAULT 0,
                tested_at TEXT,
                auth_token TEXT,
                token_expires_at TEXT,
                org_id TEXT,
                region TEXT,
                failure_count INTEGER NOT NULL DEFAULT 0,
                last_failure_at TEXT,
                last_success_at TEXT,
                ssh_username TEXT,
                ssh_password TEXT,
                last_tested_at TEXT
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create connection_passwords table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS connection_passwords (
                connection_id TEXT PRIMARY KEY,
                password TEXT NOT NULL,
                FOREIGN KEY (connection_id) REFERENCES connections(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create app_settings table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create a_account_credentials table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS a_account_credentials (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                username TEXT NOT NULL,
                password TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                expires_at TEXT NOT NULL,
                last_validated TEXT,
                validation_status TEXT NOT NULL DEFAULT 'valid',
                UNIQUE(user_id, username),
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create ssh_credentials table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS ssh_credentials (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                username TEXT NOT NULL,
                password TEXT NOT NULL,
                a_account_credential_id TEXT,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (a_account_credential_id) REFERENCES a_account_credentials(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create active_directory_configs table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS active_directory_configs (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                server TEXT NOT NULL,
                port INTEGER NOT NULL DEFAULT 389,
                base_dn TEXT NOT NULL,
                bind_dn TEXT,
                bind_password TEXT,
                use_tls BOOLEAN NOT NULL DEFAULT 0,
                use_ssl BOOLEAN NOT NULL DEFAULT 0,
                use_starttls BOOLEAN DEFAULT 0,
                search_filter TEXT,
                user_search_base TEXT,
                group_search_base TEXT,
                enabled BOOLEAN NOT NULL DEFAULT 1,
                sync_enabled BOOLEAN NOT NULL DEFAULT 0,
                sync_interval_minutes INTEGER NOT NULL DEFAULT 60,
                last_sync TEXT,
                ad_type TEXT DEFAULT 'on_prem',
                tenant_id TEXT,
                client_id TEXT,
                client_secret TEXT,
                authority TEXT,
                sync_status TEXT,
                sync_error TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create login_attempts table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS login_attempts (
                id TEXT PRIMARY KEY,
                username TEXT NOT NULL,
                ip_address TEXT,
                success BOOLEAN NOT NULL,
                failure_reason TEXT,
                timestamp TEXT NOT NULL
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create account_locks table (matching schema expected by auth.rs)
        // Check if table exists and has correct schema
        let table_exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='account_locks'"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);
        
        if table_exists > 0 {
            // Check if locked_until column exists
            let column_exists: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pragma_table_info('account_locks') WHERE name='locked_until'"
            )
            .fetch_one(pool)
            .await
            .unwrap_or(0);
            
            if column_exists == 0 {
                // Table exists but has wrong schema - drop and recreate
                tracing::warn!("account_locks table has wrong schema, recreating...");
                sqlx::query("DROP TABLE IF EXISTS account_locks")
                    .execute(pool)
                    .await?;
            }
        }
        
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS account_locks (
                username TEXT PRIMARY KEY,
                locked_until TEXT NOT NULL,
                lock_reason TEXT,
                failed_attempts INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            )
            "#,
        )
        .execute(pool)
        .await?;

        // Create indexes for common query patterns
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_users_email ON users(email)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_users_username ON users(username)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_sessions_created_at ON sessions(created_at)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_ssh_credentials_a_account ON ssh_credentials(a_account_credential_id)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_connections_platform ON connections(platform)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_connections_host ON connections(host)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_connections_created_at ON connections(created_at)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_login_attempts_user_id ON login_attempts(user_id)")
            .execute(pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_login_attempts_timestamp ON login_attempts(timestamp)")
            .execute(pool)
            .await?;

        // Migrate data from app.db/core.db if it exists
        if let Err(e) = self.migrate_core_data().await {
            tracing::warn!("Migration from app.db failed (this is OK if app.db doesn't exist): {}", e);
        }

        // Always seed admin user if no users exist (regardless of migration success)
        self.seed_admin_user().await?;

        tracing::info!("Core database migrations completed");
        Ok(())
    }

    /// Migrate core data (users, connections, settings) from app.db/core.db
    async fn migrate_core_data(&self) -> Result<()> {
        use std::path::PathBuf;
        use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase};
        
        // Use the database's own path to determine the databases directory
        let db_path = self.base.get_db_path()?;
        let databases_dir = db_path.parent()
            .ok_or_else(|| anyhow::anyhow!("Could not get parent directory of database"))?
            .to_path_buf();
        
        // Check multiple possible locations for app.db (old database)
        let mut possible_locations: Vec<PathBuf> = vec![
            databases_dir.join("app.db"),  // New location
        ];
        
        // Add optional locations if parent exists
        if let Some(parent) = databases_dir.parent() {
            possible_locations.push(parent.join("appdata").join("app.db"));  // Old appdata location
            possible_locations.push(parent.join("src-tauri").join("app.db"));  // src-tauri location
        }
        
        let source_db_path: Option<PathBuf> = possible_locations
            .into_iter()
            .find(|path: &PathBuf| path.exists());
        
        let source_db_path = match source_db_path {
            Some(path) => {
                tracing::info!("Found source database at: {}", path.display());
                path
            }
            None => {
                tracing::info!("No source database (app.db) found in any expected location, skipping migration");
                return Ok(());
            }
        };

        // Check if source database exists
        let source_url = format!("sqlite:{}", source_db_path.display());
        if !Sqlite::database_exists(&source_url).await.unwrap_or(false) {
            return Ok(());
        }

        let source_pool = SqlitePool::connect(&format!("{}?mode=ro", source_url)).await?;
        
        // Check if we already have data in core.db
        let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(self.pool())
            .await
            .unwrap_or(0);

        tracing::info!("[Migration] Current user count in core.db: {}", user_count);
        
        if user_count > 0 {
            tracing::info!("[Migration] Core data already exists in core.db ({} users), skipping migration", user_count);
            return Ok(());
        }

        tracing::info!("[Migration] Migrating core data from {} to core.db...", source_db_path.display());
        
        // Migrate users
        if let Ok(users) = sqlx::query("SELECT * FROM users").fetch_all(&source_pool).await {
            let user_count = users.len();
            if user_count > 0 {
                for row in users {
                    sqlx::query(
                        r#"
                        INSERT OR IGNORE INTO users (
                            id, email, username, password_hash, first_name, last_name,
                            created_at, updated_at, last_login, is_active, is_admin,
                            password_change_required, password_changed_at, is_elevated,
                            platform_access, auth_type, ad_config_id, ad_user_dn
                        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                        "#
                    )
                    .bind(row.try_get::<String, _>("id").ok())
                    .bind(row.try_get::<String, _>("email").ok())
                    .bind(row.try_get::<String, _>("username").ok())
                    .bind(row.try_get::<String, _>("password_hash").ok())
                    .bind(row.try_get::<Option<String>, _>("first_name").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("last_name").ok().flatten())
                    .bind(row.try_get::<String, _>("created_at").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .bind(row.try_get::<Option<String>, _>("last_login").ok().flatten())
                    .bind(row.try_get::<bool, _>("is_active").ok().unwrap_or(true))
                    .bind(row.try_get::<bool, _>("is_admin").ok().unwrap_or(false))
                    .bind(row.try_get::<bool, _>("password_change_required").ok().unwrap_or(false))
                    .bind(row.try_get::<Option<String>, _>("password_changed_at").ok().flatten())
                    .bind(row.try_get::<bool, _>("is_elevated").ok().unwrap_or(false))
                    .bind(row.try_get::<String, _>("platform_access").ok())
                    .bind(row.try_get::<Option<String>, _>("auth_type").ok().flatten().unwrap_or_else(|| "local".to_string()))
                    .bind(row.try_get::<Option<String>, _>("ad_config_id").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("ad_user_dn").ok().flatten())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} users to core.db", user_count);
            }
        }

        // Migrate connections
        if let Ok(connections) = sqlx::query("SELECT * FROM connections").fetch_all(&source_pool).await {
            let connection_count = connections.len();
            if connection_count > 0 {
                for row in connections {
                    sqlx::query(
                        r#"
                        INSERT OR IGNORE INTO connections (
                            id, platform, kind, host, port, username, tls_mode,
                            created_at, updated_at, is_active, user_id, is_global,
                            a_account_credential_id, tested, tested_at, auth_token,
                            token_expires_at, org_id, region, failure_count,
                            last_failure_at, last_success_at, ssh_username, ssh_password,
                            last_tested_at
                        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                        "#
                    )
                    .bind(row.try_get::<String, _>("id").ok())
                    .bind(row.try_get::<String, _>("platform").ok())
                    .bind(row.try_get::<String, _>("kind").ok())
                    .bind(row.try_get::<String, _>("host").ok())
                    .bind(row.try_get::<i64, _>("port").ok())
                    .bind(row.try_get::<String, _>("username").ok())
                    .bind(row.try_get::<String, _>("tls_mode").ok())
                    .bind(row.try_get::<String, _>("created_at").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .bind(row.try_get::<bool, _>("is_active").ok().unwrap_or(true))
                    .bind(row.try_get::<Option<String>, _>("user_id").ok().flatten())
                    .bind(row.try_get::<bool, _>("is_global").ok().unwrap_or(true))
                    .bind(row.try_get::<Option<String>, _>("a_account_credential_id").ok().flatten())
                    .bind(row.try_get::<bool, _>("tested").ok().unwrap_or(false))
                    .bind(row.try_get::<Option<String>, _>("tested_at").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("auth_token").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("token_expires_at").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("org_id").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("region").ok().flatten())
                    .bind(row.try_get::<i64, _>("failure_count").ok().unwrap_or(0))
                    .bind(row.try_get::<Option<String>, _>("last_failure_at").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("last_success_at").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("ssh_username").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("ssh_password").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("last_tested_at").ok().flatten())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} connections to core.db", connection_count);
            }
        }

        // Migrate connection_passwords
        if let Ok(passwords) = sqlx::query("SELECT * FROM connection_passwords").fetch_all(&source_pool).await {
            let password_count = passwords.len();
            if password_count > 0 {
                for row in passwords {
                    sqlx::query(
                        "INSERT OR IGNORE INTO connection_passwords (connection_id, password) VALUES (?, ?)"
                    )
                    .bind(row.try_get::<String, _>("connection_id").ok())
                    .bind(row.try_get::<String, _>("password").ok())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} connection passwords to core.db", password_count);
            }
        }

        // Migrate app_settings
        if let Ok(settings) = sqlx::query("SELECT * FROM app_settings").fetch_all(&source_pool).await {
            let setting_count = settings.len();
            if setting_count > 0 {
                for row in settings {
                    sqlx::query(
                        "INSERT OR IGNORE INTO app_settings (key, value, updated_at) VALUES (?, ?, ?)"
                    )
                    .bind(row.try_get::<String, _>("key").ok())
                    .bind(row.try_get::<String, _>("value").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} settings to core.db", setting_count);
            }
        }

        // Migrate a_account_credentials
        if let Ok(creds) = sqlx::query("SELECT * FROM a_account_credentials").fetch_all(&source_pool).await {
            let cred_count = creds.len();
            if cred_count > 0 {
                for row in creds {
                    sqlx::query(
                        r#"
                        INSERT OR IGNORE INTO a_account_credentials (
                            id, user_id, username, password, created_at, updated_at,
                            expires_at, last_validated, validation_status
                        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                        "#
                    )
                    .bind(row.try_get::<String, _>("id").ok())
                    .bind(row.try_get::<String, _>("user_id").ok())
                    .bind(row.try_get::<String, _>("username").ok())
                    .bind(row.try_get::<String, _>("password").ok())
                    .bind(row.try_get::<String, _>("created_at").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .bind(row.try_get::<String, _>("expires_at").ok())
                    .bind(row.try_get::<Option<String>, _>("last_validated").ok().flatten())
                    .bind(row.try_get::<String, _>("validation_status").ok().unwrap_or_else(|| "valid".to_string()))
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} A-Account credentials to core.db", cred_count);
            }
        }

        // Migrate ssh_credentials
        if let Ok(ssh_creds) = sqlx::query("SELECT * FROM ssh_credentials").fetch_all(&source_pool).await {
            let ssh_cred_count = ssh_creds.len();
            if ssh_cred_count > 0 {
                for row in ssh_creds {
                    sqlx::query(
                        r#"
                        INSERT OR IGNORE INTO ssh_credentials (
                            id, user_id, username, password, a_account_credential_id,
                            created_at, updated_at
                        ) VALUES (?, ?, ?, ?, ?, ?, ?)
                        "#
                    )
                    .bind(row.try_get::<String, _>("id").ok())
                    .bind(row.try_get::<String, _>("user_id").ok())
                    .bind(row.try_get::<String, _>("username").ok())
                    .bind(row.try_get::<String, _>("password").ok())
                    .bind(row.try_get::<Option<String>, _>("a_account_credential_id").ok().flatten())
                    .bind(row.try_get::<String, _>("created_at").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} SSH credentials to core.db", ssh_cred_count);
            }
        }

        // Migrate active_directory_configs
        if let Ok(ad_configs) = sqlx::query("SELECT * FROM active_directory_configs").fetch_all(&source_pool).await {
            let ad_config_count = ad_configs.len();
            if ad_config_count > 0 {
                for row in ad_configs {
                    sqlx::query(
                        r#"
                        INSERT OR IGNORE INTO active_directory_configs (
                            id, name, server, port, base_dn, bind_dn, bind_password,
                            use_tls, use_ssl, use_starttls, search_filter, user_search_base,
                            group_search_base, enabled, sync_enabled, sync_interval_minutes,
                            last_sync, ad_type, tenant_id, client_id, client_secret,
                            authority, sync_status, sync_error, created_at, updated_at
                        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                        "#
                    )
                    .bind(row.try_get::<String, _>("id").ok())
                    .bind(row.try_get::<String, _>("name").ok())
                    .bind(row.try_get::<String, _>("server").ok())
                    .bind(row.try_get::<i64, _>("port").ok().unwrap_or(389))
                    .bind(row.try_get::<String, _>("base_dn").ok())
                    .bind(row.try_get::<Option<String>, _>("bind_dn").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("bind_password").ok().flatten())
                    .bind(row.try_get::<bool, _>("use_tls").ok().unwrap_or(false))
                    .bind(row.try_get::<bool, _>("use_ssl").ok().unwrap_or(false))
                    .bind(row.try_get::<bool, _>("use_starttls").ok().unwrap_or(false))
                    .bind(row.try_get::<Option<String>, _>("search_filter").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("user_search_base").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("group_search_base").ok().flatten())
                    .bind(row.try_get::<bool, _>("enabled").ok().unwrap_or(true))
                    .bind(row.try_get::<bool, _>("sync_enabled").ok().unwrap_or(false))
                    .bind(row.try_get::<i64, _>("sync_interval_minutes").ok().unwrap_or(60))
                    .bind(row.try_get::<Option<String>, _>("last_sync").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("ad_type").ok().flatten().unwrap_or_else(|| "on_prem".to_string()))
                    .bind(row.try_get::<Option<String>, _>("tenant_id").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("client_id").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("client_secret").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("authority").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("sync_status").ok().flatten())
                    .bind(row.try_get::<Option<String>, _>("sync_error").ok().flatten())
                    .bind(row.try_get::<String, _>("created_at").ok())
                    .bind(row.try_get::<String, _>("updated_at").ok())
                    .execute(self.pool())
                    .await?;
                }
                tracing::info!("Migrated {} Active Directory configs to core.db", ad_config_count);
            }
        }

        tracing::info!("Core data migration completed");
        Ok(())
    }

    async fn seed_admin_user(&self) -> Result<()> {
        let pool = self.pool();
        
        // Check if any users exist
        let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(pool)
            .await
            .unwrap_or(0);

        if user_count == 0 {
            use argon2::password_hash::{rand_core::OsRng, PasswordHasher, SaltString};
            use argon2::Argon2;
            use rand::Rng;

            // Generate a secure random password (16 characters, alphanumeric + special)
            let charset: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*";
            let mut rng = rand::thread_rng();
            let initial_password: String = (0..16)
                .map(|_| {
                    let idx = rng.gen_range(0..charset.len());
                    charset[idx] as char
                })
                .collect();

            let salt = SaltString::generate(&mut OsRng);
            let argon2 = Argon2::default();
            let password_hash = argon2
                .hash_password(initial_password.as_bytes(), &salt)
                .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?
                .to_string();

            let now = chrono::Utc::now().to_rfc3339();
            let user_id = uuid::Uuid::new_v4().to_string();

            sqlx::query(
                r#"
                INSERT INTO users (id, email, username, password_hash, created_at, updated_at, is_admin, is_active, platform_access, password_change_required)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(&user_id)
            .bind("admin@localhost")
            .bind("admin")
            .bind(&password_hash)
            .bind(&now)
            .bind(&now)
            .bind(true)
            .bind(true)
            .bind(r#"{"pa_cntrl":true,"ise_cntrl":true,"catalyst_cntrl":true,"mist_cntrl":true,"cntrl_omni":true,"aaron_cntrl":true}"#)
            .bind(true) // Require password change on first login
            .execute(pool)
            .await
            .context("Failed to seed admin user")?;

            // Store initial password in a secure location for first-time setup
            // This should be displayed once and never logged in production
            tracing::warn!("[SETUP] Initial admin credentials created. Username: admin");
            tracing::warn!("[SETUP] Initial password (change immediately): {}", initial_password);
            tracing::warn!("[SETUP] Password change will be required on first login");
        } else {
            tracing::info!("[Seed] Users already exist ({}), skipping seed", user_count);
        }

        Ok(())
    }
}
