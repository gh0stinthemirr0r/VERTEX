// Unified Credential Management System for PA-TACENG
// Maps platforms to their authentication methods and provides unified credential retrieval

use crate::shared::models::{ConnectionProfile, DeviceKind};
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

/// ISE Credentials (defined locally to avoid cisco module dependency)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IseCredentials {
    pub host: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalystCenterCredentials {
    pub host: String,
    pub username: String,
    pub password: String,
    pub auth_token: Option<String>,
    pub token_expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub tls_mode: Option<crate::shared::models::TlsMode>, // TOFU support
}

/// Authentication method used by each platform
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMethod {
    /// API Key authentication (used by Palo Alto and Mist)
    ApiKey,
    /// Username/Password Basic Auth (used by Cisco ISE)
    BasicAuth,
}

impl DeviceKind {
    /// Returns the authentication method required for this device type
    pub fn auth_method(&self) -> AuthMethod {
        match self {
            DeviceKind::Panorama | DeviceKind::Firewall => AuthMethod::ApiKey,
            DeviceKind::Mist => AuthMethod::ApiKey,
            DeviceKind::ISE => AuthMethod::BasicAuth,
            DeviceKind::CatalystCenter => AuthMethod::BasicAuth,
            DeviceKind::Strata => AuthMethod::ApiKey, // Uses OAuth2 client_id/client_secret
        }
    }
    
    /// Returns the platform identifier for this device type
    pub fn platform(&self) -> &'static str {
        match self {
            DeviceKind::Panorama | DeviceKind::Firewall => "pa_cntrl",
            DeviceKind::Mist => "mist_cntrl",
            DeviceKind::ISE => "ise_cntrl",
            DeviceKind::CatalystCenter => "catalyst_cntrl",
            DeviceKind::Strata => "pa_cntrl", // Strata is part of PA-CNTRL platform
        }
    }
}

/// Unified credential structure that can represent any platform's credentials
#[derive(Debug, Clone)]
pub enum PlatformCredentials {
    /// Palo Alto Networks credentials (API Key)
    PaloAlto {
        connection: ConnectionProfile,
        api_key: String,
    },
    /// Juniper Mist credentials (API Token)
    Mist {
        connection: ConnectionProfile,
        api_token: String,
    },
    /// Cisco ISE credentials (Username/Password)
    Ise {
        credentials: IseCredentials,
    },
    /// Cisco Catalyst Center credentials (Username/Password)
    CatalystCenter {
        credentials: CatalystCenterCredentials,
    },
    /// Strata Cloud Manager credentials (OAuth2 client_id/client_secret/email)
    Strata {
        client_id: String,
        client_secret: String,
        email: Option<String>, // Email address for multi-tenant identification
    },
}

impl PlatformCredentials {
    /// Create credentials from a connection profile and password
    /// For Strata, password should be in format "client_id:client_secret"
    pub fn from_connection(connection: ConnectionProfile, password: String) -> Result<Self> {
        match connection.kind {
            DeviceKind::Panorama | DeviceKind::Firewall => {
                Ok(PlatformCredentials::PaloAlto {
                    connection,
                    api_key: password,
                })
            }
            DeviceKind::Mist => {
                Ok(PlatformCredentials::Mist {
                    connection,
                    api_token: password,
                })
            }
            DeviceKind::ISE => {
                // Construct host with port if not already included
                // ISE 3.3 ERS API uses port 9060 by default (OpenAPI 3.0 uses port 443)
                // ERS API endpoints (/ers/config/...) require Admin persona node
                let host = if connection.host.contains(':') && (connection.host.contains(":443") || connection.host.contains(":9060") || connection.host.contains("://")) {
                    // Host already includes port or protocol
                    connection.host.clone()
                } else {
                    // Append port to host (use connection.port, which defaults to 9060 for ERS API)
                    format!("{}:{}", connection.host, connection.port)
                };
                
                Ok(PlatformCredentials::Ise {
                    credentials: IseCredentials {
                        host,
                        username: connection.username.clone(),
                        password,
                    },
                })
            }
            DeviceKind::CatalystCenter => {
                // Construct host with port if not already included
                // Catalyst Center uses port 9060 (same as ISE ERS API in this environment)
                let host = if connection.host.contains(':') && (connection.host.contains(":443") || connection.host.contains(":9060") || connection.host.contains("://")) {
                    // Host already includes port or protocol
                    connection.host.clone()
                } else {
                    // Append port to host (use connection.port, which should be 9060 for Catalyst Center)
                    format!("{}:{}", connection.host, connection.port)
                };
                
                Ok(PlatformCredentials::CatalystCenter {
                    credentials: CatalystCenterCredentials {
                        host,
                        username: connection.username.clone(),
                        password,
                        auth_token: None, // Will be loaded separately from database
                        token_expires_at: None,
                        tls_mode: Some(connection.tls.clone()), // Include TLS mode for TOFU
                    },
                })
            }
            DeviceKind::Strata => {
                // For Strata, password field contains "client_id:client_secret" or "client_id:client_secret:email"
                // Email is optional but recommended for multi-tenant scenarios
                let parts: Vec<&str> = password.splitn(3, ':').collect();
                if parts.len() < 2 {
                    return Err(anyhow!("Strata credentials must be in format 'client_id:client_secret' or 'client_id:client_secret:email'"));
                }
                Ok(PlatformCredentials::Strata {
                    client_id: parts[0].to_string(),
                    client_secret: parts[1].to_string(),
                    email: parts.get(2).map(|s| s.to_string()),
                })
            }
        }
    }
    
    /// Get the platform identifier
    pub fn platform(&self) -> &'static str {
        match self {
            PlatformCredentials::PaloAlto { .. } | PlatformCredentials::Strata { .. } => "pa_cntrl",
            PlatformCredentials::Mist { .. } => "mist_cntrl",
            PlatformCredentials::Ise { .. } => "ise_cntrl",
            PlatformCredentials::CatalystCenter { .. } => "catalyst_cntrl",
        }
    }
    
    /// Get the authentication method
    pub fn auth_method(&self) -> AuthMethod {
        match self {
            PlatformCredentials::PaloAlto { .. } 
            | PlatformCredentials::Mist { .. }
            | PlatformCredentials::Strata { .. } => {
                AuthMethod::ApiKey
            }
            PlatformCredentials::Ise { .. } 
            | PlatformCredentials::CatalystCenter { .. } => AuthMethod::BasicAuth,
        }
    }
}

/// Credential resolver trait for retrieving credentials from state
pub trait CredentialResolver {
    /// Get credentials for a specific platform
    async fn get_platform_credentials(
        &self,
        platform: &str,
        connection_id: Option<&str>,
    ) -> Result<PlatformCredentials>;
    
    /// Get ISE credentials specifically (for backward compatibility)
    async fn get_ise_credentials(
        &self,
        connection_id: Option<&str>,
    ) -> Result<IseCredentials>;
    
    /// Get Palo Alto credentials (connection + API key)
    async fn get_pa_credentials(
        &self,
        connection_id: Option<&str>,
    ) -> Result<(ConnectionProfile, String)>;
    
    /// Get Mist credentials (connection + API token)
    async fn get_mist_credentials(
        &self,
        connection_id: Option<&str>,
    ) -> Result<(ConnectionProfile, String)>;
}

/// Documentation of authentication methods per platform
pub struct AuthMethodDoc;

impl AuthMethodDoc {
    /// Returns documentation mapping platforms to auth methods
    pub fn get_documentation() -> &'static str {
        r#"
CNTRL Platform Authentication Methods:

1. PA-CNTRL (Palo Alto Networks):
   - Auth Method: API Key
   - Storage: Admin > API Keys (Palo Alto section)
   - Usage: API key is passed as password in API requests
   - Device Types: Panorama, Firewall

2. ISE-CNTRL (Cisco ISE):
   - Auth Method: Username/Password (Basic Auth)
   - Storage: ISE Connect (under ISE-CNTRL menu)
   - Usage: Username and password used for HTTP Basic Authentication
   - Device Type: ISE

3. Mist-CNTRL (Juniper Mist):
   - Auth Method: API Token
   - Storage: Admin > API Keys (Juniper section)
   - Usage: API token passed in Authorization header
   - Device Type: Mist

4. CNTRL-OMNI:
   - Auth Method: Multiple (uses credentials from all platforms)
   - Storage: Inherits from PA-CNTRL, ISE-CNTRL, and Mist-CNTRL
   - Usage: Aggregates data from all three platforms using their respective auth methods
"#
    }
}

