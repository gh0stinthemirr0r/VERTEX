// Unified connection state management for CNTRL
use crate::database::Database;
use crate::shared::models::ConnectionProfile;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use sqlx::Row;

#[derive(Debug, Clone)]
pub struct ConnectionState {
    db: Arc<Database>,
    // Active connections per platform
    active_pa_connection: Arc<RwLock<Option<String>>>,
    active_ise_connection: Arc<RwLock<Option<String>>>, // ISE connections
    active_catalyst_connection: Arc<RwLock<Option<String>>>, // Catalyst Center connections
    active_mist_connection: Arc<RwLock<Option<String>>>,
    active_omni_connection: Arc<RwLock<Option<String>>>, // OMNI uses connections from other platforms
    // Primary and Secondary Panorama connections (for PA-CNTRL)
    primary_panorama_connection: Arc<RwLock<Option<String>>>,
    secondary_panorama_connection: Arc<RwLock<Option<String>>>,
    // Primary Mist connection (for Mist-CNTRL)
    primary_mist_connection: Arc<RwLock<Option<String>>>,
    // Primary ISE connection (for ISE-CNTRL)
    primary_ise_connection: Arc<RwLock<Option<String>>>,
    // Primary Catalyst Center connection (for Catalyst-CNTRL)
    primary_catalyst_connection: Arc<RwLock<Option<String>>>,
    // Connection cache
    connections: Arc<RwLock<Vec<ConnectionProfile>>>,
}

impl ConnectionState {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            active_pa_connection: Arc::new(RwLock::new(None)),
            active_ise_connection: Arc::new(RwLock::new(None)),
            active_catalyst_connection: Arc::new(RwLock::new(None)),
            active_mist_connection: Arc::new(RwLock::new(None)),
            active_omni_connection: Arc::new(RwLock::new(None)),
            primary_panorama_connection: Arc::new(RwLock::new(None)),
            secondary_panorama_connection: Arc::new(RwLock::new(None)),
            primary_mist_connection: Arc::new(RwLock::new(None)),
            primary_ise_connection: Arc::new(RwLock::new(None)),
            primary_catalyst_connection: Arc::new(RwLock::new(None)),
            connections: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn init(&self) -> Result<()> {
        // Load primary and secondary Panorama connections
        let primary_panorama = self.db.get_primary_panorama_connection_id().await?;
        let secondary_panorama = self.db.get_secondary_panorama_connection_id().await?;
        // Load primary Mist connection
        let primary_mist = self.db.get_primary_mist_connection_id().await?;
        // Load primary ISE connection
        let primary_ise = self.db.get_primary_ise_connection_id().await?;
        // Load primary Catalyst Center connection
        let primary_catalyst = self.db.get_primary_catalyst_connection_id().await?;

        *self.primary_panorama_connection.write().await = primary_panorama.clone();
        *self.secondary_panorama_connection.write().await = secondary_panorama;
        *self.primary_mist_connection.write().await = primary_mist.clone();
        *self.primary_ise_connection.write().await = primary_ise.clone();
        *self.primary_catalyst_connection.write().await = primary_catalyst.clone();

        // Load active connections from database
        let mut pa_active = self.db.get_active_connection_id(Some("pa_cntrl")).await?;
        let mut ise_active = self.db.get_active_connection_id(Some("ise_cntrl")).await?;
        let mut catalyst_active = self.db.get_active_connection_id(Some("catalyst_cntrl")).await?;
        let mut mist_active = self.db.get_active_connection_id(Some("mist_cntrl")).await?;

        // Enterprise-grade auto-initialization: If no active connection is set but a primary exists,
        // automatically set the primary as active. This ensures PA-CNTRL works immediately after
        // configuring API keys without requiring manual activation.
        if pa_active.is_none() && primary_panorama.is_some() {
            let primary_id = primary_panorama.as_ref().unwrap();
            tracing::info!("Auto-setting primary Panorama connection {} as active for PA-CNTRL", primary_id);
            self.db.set_active_connection_id(Some(primary_id.clone()), Some("pa_cntrl")).await?;
            pa_active = Some(primary_id.clone());
        }

        if mist_active.is_none() && primary_mist.is_some() {
            let primary_id = primary_mist.as_ref().unwrap();
            tracing::info!("Auto-setting primary Mist connection {} as active for Mist-CNTRL", primary_id);
            self.db.set_active_connection_id(Some(primary_id.clone()), Some("mist_cntrl")).await?;
            mist_active = Some(primary_id.clone());
        }

        // Enterprise-grade ISE connection initialization:
        // 1. First check Admin > API Keys (primary ISE connection)
        // 2. If not found, check ISE-CNTRL > ISE Connection page (any ISE connection)
        if ise_active.is_none() {
            if let Some(ref primary_id) = primary_ise {
                tracing::info!("Auto-setting primary ISE connection {} as active for ISE-CNTRL (from Admin > API Keys)", primary_id);
                self.db.set_active_connection_id(Some(primary_id.clone()), Some("ise_cntrl")).await?;
                ise_active = Some(primary_id.clone());
            } else {
                // Fallback: Check ISE Connect page for any ISE connection
                let all_connections = self.db.list_connections(Some("ise_cntrl"), None, None).await?;
                use crate::shared::models::DeviceKind;
                if let Some(first_ise) = all_connections.iter()
                    .find(|conn| matches!(conn.kind, DeviceKind::ISE))
                    .cloned() {
                    tracing::info!("Auto-setting ISE connection {} as active for ISE-CNTRL (from ISE Connect page)", first_ise.id);
                    self.db.set_active_connection_id(Some(first_ise.id.clone()), Some("ise_cntrl")).await?;
                    ise_active = Some(first_ise.id);
                }
            }
        }

        // Enterprise-grade Catalyst Center connection initialization:
        // Auto-set primary Catalyst Center connection as active if no active is set
        if catalyst_active.is_none() {
            if let Some(ref primary_id) = primary_catalyst {
                tracing::info!("Auto-setting primary Catalyst Center connection {} as active for Catalyst-CNTRL", primary_id);
                self.db.set_active_connection_id(Some(primary_id.clone()), Some("catalyst_cntrl")).await?;
                catalyst_active = Some(primary_id.clone());
            } else {
                // Fallback: Check for any Catalyst Center connection
                let all_connections = self.db.list_connections(Some("catalyst_cntrl"), None, None).await?;
                use crate::shared::models::DeviceKind;
                if let Some(first_catalyst) = all_connections.iter()
                    .find(|conn| matches!(conn.kind, DeviceKind::CatalystCenter))
                    .cloned() {
                    tracing::info!("Auto-setting Catalyst Center connection {} as active for Catalyst-CNTRL", first_catalyst.id);
                    self.db.set_active_connection_id(Some(first_catalyst.id.clone()), Some("catalyst_cntrl")).await?;
                    catalyst_active = Some(first_catalyst.id);
                }
            }
        }

        *self.active_pa_connection.write().await = pa_active;
        *self.active_ise_connection.write().await = ise_active;
        *self.active_catalyst_connection.write().await = catalyst_active;
        *self.active_mist_connection.write().await = mist_active;

        // Load all connections
        let all_connections = self.db.list_connections(None, None, None).await?;
        *self.connections.write().await = all_connections;

        Ok(())
    }

    pub async fn list_connections(
        &self, 
        platform: Option<&str>,
        user_id: Option<&str>,
        is_global: Option<bool>,
    ) -> Result<Vec<ConnectionProfile>> {
        if let Some(platform) = platform {
            Ok(self.db.list_connections(Some(platform), user_id, is_global).await?)
        } else {
            // For now, return cached connections (may need filtering in future)
            let connections = self.connections.read().await;
            Ok(connections.clone())
        }
    }

    pub async fn add_connection(
        &self, 
        connection: ConnectionProfile, 
        platform: &str,
        user_id: Option<&str>,
        is_global: bool,
    ) -> Result<()> {
        self.db.save_connection(&connection, platform, user_id, Some(is_global)).await?;
        
        // Update cache
        let mut connections = self.connections.write().await;
        if let Some(pos) = connections.iter().position(|c| c.id == connection.id) {
            connections[pos] = connection.clone();
        } else {
            connections.push(connection);
        }

        Ok(())
    }

    pub async fn remove_connection(&self, connection_id: &str) -> Result<bool> {
        let removed = self.db.delete_connection(connection_id).await?;
        
        if removed {
            // Remove from cache
            let mut connections = self.connections.write().await;
            connections.retain(|c| c.id != connection_id);

            // Clear active connection if it was removed
            let pa_active = self.active_pa_connection.read().await.clone();
            if pa_active.as_ref() == Some(&connection_id.to_string()) {
                *self.active_pa_connection.write().await = None;
                self.db.set_active_connection_id(None, Some("pa_cntrl")).await?;
            }

            let ise_active = self.active_ise_connection.read().await.clone();
            if ise_active.as_ref() == Some(&connection_id.to_string()) {
                *self.active_ise_connection.write().await = None;
                self.db.set_active_connection_id(None, Some("ise_cntrl")).await?;
            }

            let catalyst_active = self.active_catalyst_connection.read().await.clone();
            if catalyst_active.as_ref() == Some(&connection_id.to_string()) {
                *self.active_catalyst_connection.write().await = None;
                self.db.set_active_connection_id(None, Some("catalyst_cntrl")).await?;
            }

            let mist_active = self.active_mist_connection.read().await.clone();
            if mist_active.as_ref() == Some(&connection_id.to_string()) {
                *self.active_mist_connection.write().await = None;
                self.db.set_active_connection_id(None, Some("mist_cntrl")).await?;
            }

            // Delete password
            self.db.delete_connection_password(connection_id).await?;
        }

        Ok(removed)
    }

    pub async fn get_connection(&self, connection_id: &str) -> Result<Option<ConnectionProfile>> {
        self.db.get_connection(connection_id).await
    }

    pub async fn set_active_connection(&self, connection_id: Option<String>, platform: &str) -> Result<()> {
        self.db.set_active_connection_id(connection_id.clone(), Some(platform)).await?;

        match platform {
            "pa_cntrl" => {
                *self.active_pa_connection.write().await = connection_id;
            }
            "ise_cntrl" => {
                *self.active_ise_connection.write().await = connection_id;
            }
            "catalyst_cntrl" => {
                *self.active_catalyst_connection.write().await = connection_id;
            }
            "mist_cntrl" => {
                *self.active_mist_connection.write().await = connection_id;
            }
            _ => {}
        }

        Ok(())
    }

    pub async fn get_active_connection(&self, platform: &str) -> Result<Option<ConnectionProfile>> {
        let connection_id = match platform {
            "pa_cntrl" => self.active_pa_connection.read().await.clone(),
            "ise_cntrl" => self.active_ise_connection.read().await.clone(),
            "catalyst_cntrl" => self.active_catalyst_connection.read().await.clone(),
            "mist_cntrl" => self.active_mist_connection.read().await.clone(),
            _ => return Ok(None),
        };

        if let Some(id) = connection_id {
            self.get_connection(&id).await
        } else {
            Ok(None)
        }
    }

    pub async fn get_primary_panorama_connection(&self) -> Result<Option<ConnectionProfile>> {
        let connection_id = self.primary_panorama_connection.read().await.clone();
        if let Some(id) = connection_id {
            self.get_connection(&id).await
        } else {
            Ok(None)
        }
    }

    pub async fn get_secondary_panorama_connection(&self) -> Result<Option<ConnectionProfile>> {
        // For backward compatibility, return the first secondary connection if available
        // Note: This method is deprecated - use get_secondary_panorama_connections() for multiple secondaries
        let secondary_ids = self.db.get_secondary_panorama_connection_ids().await?;
        if let Some(first_id) = secondary_ids.first() {
            self.get_connection(first_id).await
        } else {
            Ok(None)
        }
    }
    
    pub async fn get_secondary_panorama_connections(&self) -> Result<Vec<ConnectionProfile>> {
        let secondary_ids = self.db.get_secondary_panorama_connection_ids().await?;
        let mut connections = Vec::new();
        for id in secondary_ids {
            if let Ok(Some(conn)) = self.get_connection(&id).await {
                connections.push(conn);
            }
        }
        Ok(connections)
    }

    pub async fn set_primary_panorama_connection(&self, connection_id: Option<String>) -> Result<()> {
        self.db.set_primary_panorama_connection_id(connection_id.clone()).await?;
        *self.primary_panorama_connection.write().await = connection_id.clone();
        
        // Enterprise-grade behavior: When setting a primary Panorama connection,
        // ALWAYS set it as the active connection for PA-CNTRL. This ensures PA-CNTRL
        // immediately recognizes the connection after API keys are configured.
        if let Some(ref conn_id) = connection_id {
            tracing::info!("Auto-setting primary Panorama connection {} as active for PA-CNTRL", conn_id);
            self.set_active_connection(Some(conn_id.clone()), "pa_cntrl").await?;
        }
        
        Ok(())
    }

    pub async fn set_secondary_panorama_connection(&self, connection_id: Option<String>) -> Result<()> {
        self.db.set_secondary_panorama_connection_id(connection_id.clone()).await?;
        *self.secondary_panorama_connection.write().await = connection_id;
        Ok(())
    }

    pub async fn get_primary_mist_connection(&self) -> Result<Option<ConnectionProfile>> {
        let connection_id = self.primary_mist_connection.read().await.clone();
        if let Some(id) = connection_id {
            self.get_connection(&id).await
        } else {
            Ok(None)
        }
    }

    pub async fn set_primary_mist_connection(&self, connection_id: Option<String>) -> Result<()> {
        self.db.set_primary_mist_connection_id(connection_id.clone()).await?;
        *self.primary_mist_connection.write().await = connection_id.clone();
        
        // Enterprise-grade behavior: When setting a primary Mist connection,
        // ALWAYS set it as the active connection for Mist-CNTRL
        if let Some(ref conn_id) = connection_id {
            tracing::info!("Auto-setting primary Mist connection {} as active for Mist-CNTRL", conn_id);
            self.set_active_connection(Some(conn_id.clone()), "mist_cntrl").await?;
        }
        
        Ok(())
    }

    pub async fn get_primary_ise_connection(&self) -> Result<Option<ConnectionProfile>> {
        let connection_id = self.primary_ise_connection.read().await.clone();
        if let Some(id) = connection_id {
            self.get_connection(&id).await
        } else {
            Ok(None)
        }
    }

    pub async fn set_primary_ise_connection(&self, connection_id: Option<String>) -> Result<()> {
        self.db.set_primary_ise_connection_id(connection_id.clone()).await?;
        *self.primary_ise_connection.write().await = connection_id.clone();
        
        // Enterprise-grade behavior: When setting a primary ISE connection,
        // ALWAYS set it as the active connection for ISE-CNTRL
        if let Some(ref conn_id) = connection_id {
            tracing::info!("Auto-setting primary ISE connection {} as active for ISE-CNTRL", conn_id);
            self.set_active_connection(Some(conn_id.clone()), "ise_cntrl").await?;
        }
        
        Ok(())
    }

    pub async fn get_primary_catalyst_connection(&self) -> Result<Option<ConnectionProfile>> {
        let connection_id = self.primary_catalyst_connection.read().await.clone();
        if let Some(id) = connection_id {
            self.get_connection(&id).await
        } else {
            Ok(None)
        }
    }

    pub async fn set_primary_catalyst_connection(&self, connection_id: Option<String>) -> Result<()> {
        self.db.set_primary_catalyst_connection_id(connection_id.clone()).await?;
        *self.primary_catalyst_connection.write().await = connection_id.clone();
        
        // Enterprise-grade behavior: When setting a primary Catalyst Center connection,
        // ALWAYS set it as the active connection for Catalyst-CNTRL
        if let Some(ref conn_id) = connection_id {
            tracing::info!("Auto-setting primary Catalyst Center connection {} as active for Catalyst-CNTRL", conn_id);
            self.set_active_connection(Some(conn_id.clone()), "catalyst_cntrl").await?;
        }
        
        Ok(())
    }

    pub async fn store_password(&self, connection_id: &str, password: &str) -> Result<()> {
        self.db.store_connection_password(connection_id, password).await
    }

    pub async fn get_password(&self, connection_id: &str) -> Result<Option<String>> {
        // First check if connection uses A-account credential
        let row = sqlx::query(
            "SELECT a_account_credential_id, user_id FROM connections WHERE id = ?"
        )
        .bind(connection_id)
        .fetch_optional(self.db.pool())
        .await?;

        if let Some(row) = row {
            let a_account_id: Option<String> = row.try_get("a_account_credential_id").ok().flatten();
            let user_id: Option<String> = row.try_get("user_id").ok().flatten();

            if let (Some(credential_id), Some(user_id)) = (a_account_id, user_id) {
                // Check if credential is expired
                let is_expired = self.db.is_a_account_credential_expired(&credential_id).await.unwrap_or(true);
                if is_expired {
                    tracing::warn!("A-account credential {} is expired, deleting", credential_id);
                    self.db.delete_a_account_credential(&credential_id).await.ok();
                    return Ok(None);
                }

                // Get A-account credential password
                if let Ok(Some((_id, _username, password, _expires_at))) = self.db.get_a_account_credential(&user_id).await {
                    return Ok(Some(password));
                }
            }
        }

        // Fall back to connection-specific password (legacy)
        self.db.get_connection_password(connection_id).await
    }
}
