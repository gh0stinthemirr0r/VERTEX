//! PA-GEN Types
//! Type definitions for Palo Alto API Key Generator and Connection Manager

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

// ═══════════════════════════════════════════════════════════════════════════════
// DEVICE TYPE
// ═══════════════════════════════════════════════════════════════════════════════

/// Type of Palo Alto device
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    #[default]
    Panorama,
    Firewall,
}

impl DeviceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceType::Panorama => "panorama",
            DeviceType::Firewall => "firewall",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// INPUT TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// SSL verification mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SslMode {
    /// Strict SSL verification - certificate must be valid and trusted
    Strict,
    /// TOFU (Trust On First Use) - accept certificate on first connect,
    /// store fingerprint, verify on subsequent connections
    #[default]
    Tofu,
    /// Insecure - disable all SSL verification (not recommended)
    Insecure,
}

impl SslMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            SslMode::Strict => "strict",
            SslMode::Tofu => "tofu",
            SslMode::Insecure => "insecure",
        }
    }
}

/// Input configuration for API key generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaGenInput {
    // Device type
    pub device_type: DeviceType,

    // Connection
    pub hostname: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_ssl: bool,

    /// SSL verification mode (Strict, TOFU, or Insecure)
    #[serde(default)]
    pub ssl_mode: SslMode,

    /// Known certificate fingerprint for TOFU mode (SHA-256)
    pub known_fingerprint: Option<String>,

    // Credentials (not serialized to logs)
    #[serde(skip_serializing)]
    pub username: String,
    #[serde(skip_serializing)]
    pub password: String,

    // Options
    pub connection_name: String,
    pub save_connection: bool,
    pub set_as_default: bool,

    // Timeouts (milliseconds)
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
}

fn default_timeout() -> u64 {
    30_000
}

impl Default for PaGenInput {
    fn default() -> Self {
        Self {
            device_type: DeviceType::Panorama,
            hostname: String::new(),
            port: 443,
            use_https: true,
            verify_ssl: false,
            ssl_mode: SslMode::Tofu,
            known_fingerprint: None,
            username: String::new(),
            password: String::new(),
            connection_name: String::new(),
            save_connection: true,
            set_as_default: false,
            timeout_ms: 30_000,
        }
    }
}

impl Drop for PaGenInput {
    fn drop(&mut self) {
        self.username.zeroize();
        self.password.zeroize();
    }
}

/// Validation result for input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// RESULT TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Result of API key generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaGenResult {
    pub success: bool,

    // API Key Details (masked in serialization)
    #[serde(skip_serializing)]
    pub api_key: Option<String>,
    pub api_key_masked: Option<String>,
    pub key_role: Option<String>,

    // Device Info
    pub device_type: DeviceType,
    pub device_hostname: Option<String>,
    pub device_ip: Option<String>,
    pub device_model: Option<String>,
    pub device_serial: Option<String>,
    pub device_version: Option<String>,

    // Connection Info
    pub connection_url: String,
    pub verified_ssl: bool,

    // Storage Results
    pub saved: bool,
    pub connection_id: Option<String>,
    pub set_as_default: bool,

    // Metadata
    pub generated_at: DateTime<Utc>,
    pub generated_by: String,

    // Error
    pub error: Option<PaGenError>,
}

impl PaGenResult {
    pub fn success(api_key: String, device_info: DeviceInfo) -> Self {
        let masked = mask_api_key(&api_key);
        Self {
            success: true,
            api_key: Some(api_key),
            api_key_masked: Some(masked),
            key_role: device_info.admin_role,
            device_type: device_info.device_type,
            device_hostname: Some(device_info.hostname),
            device_ip: Some(device_info.ip_address),
            device_model: Some(device_info.model),
            device_serial: Some(device_info.serial),
            device_version: Some(device_info.sw_version),
            connection_url: String::new(),
            verified_ssl: false,
            saved: false,
            connection_id: None,
            set_as_default: false,
            generated_at: Utc::now(),
            generated_by: String::new(),
            error: None,
        }
    }

    pub fn failure(error: PaGenError) -> Self {
        Self {
            success: false,
            api_key: None,
            api_key_masked: None,
            key_role: None,
            device_type: DeviceType::Panorama,
            device_hostname: None,
            device_ip: None,
            device_model: None,
            device_serial: None,
            device_version: None,
            connection_url: String::new(),
            verified_ssl: false,
            saved: false,
            connection_id: None,
            set_as_default: false,
            generated_at: Utc::now(),
            generated_by: String::new(),
            error: Some(error),
        }
    }
}

fn mask_api_key(key: &str) -> String {
    if key.len() <= 16 {
        return "********".to_string();
    }
    format!(
        "{}****************{}",
        &key[..8],
        &key[key.len()-8..]
    )
}

// ═══════════════════════════════════════════════════════════════════════════════
// ERROR TYPES
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaGenError {
    pub code: PaGenErrorCode,
    pub message: String,
    pub details: Option<String>,
    pub http_status: Option<u16>,
    pub troubleshooting: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaGenErrorCode {
    // Connection errors
    ConnTimeout,
    ConnRefused,
    DnsFailed,
    SslError,
    SslExpired,
    SslHostnameMismatch,

    /// TOFU fingerprint mismatch - possible MITM attack
    TofuMismatch,

    // Authentication errors
    AuthFailed,
    AuthLocked,
    AuthDisabled,
    AuthExpired,

    // Permission errors
    PermDenied,
    ApiDisabled,

    // Response errors
    InvalidResponse,
    XmlParseError,
    ApiError,

    // Storage errors
    StorageError,

    // Validation errors
    ValidationError,

    // Unknown
    Unknown,
}

impl PaGenErrorCode {
    pub fn troubleshooting_tips(&self) -> Vec<String> {
        match self {
            PaGenErrorCode::ConnTimeout => vec![
                "Verify hostname/IP is correct".into(),
                "Check firewall rules allow HTTPS (443)".into(),
                "Ensure management interface is accessible".into(),
                "Try using IP address instead of hostname".into(),
            ],
            PaGenErrorCode::ConnRefused => vec![
                "Verify device is running".into(),
                "Check the port is correct (default: 443)".into(),
                "Ensure management interface is enabled".into(),
            ],
            PaGenErrorCode::DnsFailed => vec![
                "Check the hostname is spelled correctly".into(),
                "Verify DNS server is accessible".into(),
                "Try using IP address instead".into(),
            ],
            PaGenErrorCode::SslError | PaGenErrorCode::SslExpired => vec![
                "Try using TOFU mode for self-signed certificates".into(),
                "Self-signed certificates are common on PAN-OS devices".into(),
                "For production, import the device's CA certificate".into(),
            ],
            PaGenErrorCode::TofuMismatch => vec![
                "WARNING: Certificate fingerprint has changed!".into(),
                "This could indicate a man-in-the-middle attack".into(),
                "Verify the device hasn't been compromised".into(),
                "If legitimate (cert renewal), clear and re-add the connection".into(),
            ],
            PaGenErrorCode::AuthFailed => vec![
                "Double-check username and password".into(),
                "Passwords are case-sensitive".into(),
                "Special characters may need encoding".into(),
            ],
            PaGenErrorCode::AuthLocked => vec![
                "Too many failed login attempts".into(),
                "Contact administrator to unlock".into(),
                "Wait for lockout period to expire".into(),
            ],
            PaGenErrorCode::AuthDisabled | PaGenErrorCode::ApiDisabled => vec![
                "API access must be enabled for the user".into(),
                "Check Device > Setup > Operations".into(),
                "Verify admin role allows XML API access".into(),
            ],
            PaGenErrorCode::PermDenied => vec![
                "User must have admin role that allows API access".into(),
                "Some operations require superuser role".into(),
                "Check role in Device > Administrators".into(),
            ],
            _ => vec![
                "Check device logs for more details".into(),
                "Contact your administrator".into(),
            ],
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            PaGenErrorCode::ConnTimeout => "CONN_TIMEOUT",
            PaGenErrorCode::ConnRefused => "CONN_REFUSED",
            PaGenErrorCode::DnsFailed => "DNS_FAILED",
            PaGenErrorCode::SslError => "SSL_ERROR",
            PaGenErrorCode::SslExpired => "SSL_EXPIRED",
            PaGenErrorCode::SslHostnameMismatch => "SSL_HOSTNAME_MISMATCH",
            PaGenErrorCode::TofuMismatch => "TOFU_MISMATCH",
            PaGenErrorCode::AuthFailed => "AUTH_FAILED",
            PaGenErrorCode::AuthLocked => "AUTH_LOCKED",
            PaGenErrorCode::AuthDisabled => "AUTH_DISABLED",
            PaGenErrorCode::AuthExpired => "AUTH_EXPIRED",
            PaGenErrorCode::PermDenied => "PERM_DENIED",
            PaGenErrorCode::ApiDisabled => "API_DISABLED",
            PaGenErrorCode::InvalidResponse => "INVALID_RESPONSE",
            PaGenErrorCode::XmlParseError => "XML_PARSE_ERROR",
            PaGenErrorCode::ApiError => "API_ERROR",
            PaGenErrorCode::StorageError => "STORAGE_ERROR",
            PaGenErrorCode::ValidationError => "VALIDATION_ERROR",
            PaGenErrorCode::Unknown => "UNKNOWN",
        }
    }
}

impl PaGenError {
    pub fn connection(message: String) -> Self {
        Self {
            code: PaGenErrorCode::ConnTimeout,
            message,
            details: None,
            http_status: None,
            troubleshooting: PaGenErrorCode::ConnTimeout.troubleshooting_tips(),
        }
    }

    pub fn api_error(message: String) -> Self {
        Self {
            code: PaGenErrorCode::ApiError,
            message,
            details: None,
            http_status: None,
            troubleshooting: vec!["Check device logs for details".into()],
        }
    }

    pub fn xml_parse_error(message: String) -> Self {
        Self {
            code: PaGenErrorCode::XmlParseError,
            message,
            details: None,
            http_status: None,
            troubleshooting: vec!["Unexpected response format from device".into()],
        }
    }

    pub fn storage_error(message: String) -> Self {
        Self {
            code: PaGenErrorCode::StorageError,
            message,
            details: None,
            http_status: None,
            troubleshooting: vec!["Check storage permissions".into()],
        }
    }

    pub fn validation_error(message: String) -> Self {
        Self {
            code: PaGenErrorCode::ValidationError,
            message,
            details: None,
            http_status: None,
            troubleshooting: vec!["Please correct the validation errors".into()],
        }
    }
}

impl std::fmt::Display for PaGenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for PaGenError {}

// ═══════════════════════════════════════════════════════════════════════════════
// DEVICE INFO
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_type: DeviceType,
    pub hostname: String,
    pub ip_address: String,
    pub model: String,
    pub serial: String,
    pub sw_version: String,
    pub app_version: Option<String>,
    pub av_version: Option<String>,
    pub wildfire_version: Option<String>,
    pub uptime: Option<String>,
    pub admin_role: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONNECTIVITY TEST
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectivityResult {
    pub success: bool,
    pub device_type: DeviceType,
    pub dns_resolved: bool,
    pub dns_ip: Option<String>,
    pub tcp_connected: bool,
    pub tcp_latency_ms: Option<u64>,
    pub ssl_valid: bool,
    pub ssl_issuer: Option<String>,
    pub ssl_expires: Option<String>,
    pub ssl_hostname_match: bool,
    /// SSL certificate fingerprint (SHA-256)
    pub ssl_fingerprint: Option<String>,
    /// Whether this is a new fingerprint (first connection)
    pub tofu_new_fingerprint: bool,
    /// Whether fingerprint matches stored value
    pub tofu_fingerprint_matched: Option<bool>,
    pub api_responsive: bool,
    pub device_version: Option<String>,
    pub error: Option<PaGenError>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONNECTION GROUP
// ═══════════════════════════════════════════════════════════════════════════════

/// Connection group for organizing connections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionGroup {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SAVED CONNECTION
// ═══════════════════════════════════════════════════════════════════════════════

/// Connection health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    #[default]
    Unknown,
    Healthy,
    Degraded,
    Unhealthy,
    Unreachable,
}

/// Saved API connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConnection {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
    pub hostname: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_ssl: bool,
    /// SSL verification mode
    #[serde(default)]
    pub ssl_mode: SslMode,
    /// Stored certificate fingerprint (SHA-256) for TOFU mode
    pub cert_fingerprint: Option<String>,
    pub api_key: String,
    pub device_model: Option<String>,
    pub device_serial: Option<String>,
    pub device_version: Option<String>,
    pub key_role: Option<String>,
    pub is_default: bool,
    pub is_valid: bool,
    /// Group ID for organization
    #[serde(default)]
    pub group_id: Option<String>,
    /// Tags for filtering
    #[serde(default)]
    pub tags: Vec<String>,
    /// Health status
    #[serde(default)]
    pub health_status: HealthStatus,
    /// Last health check latency in ms
    pub last_latency_ms: Option<u64>,
    pub last_validated: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Connection summary (without API key for listing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSummary {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
    pub hostname: String,
    pub port: u16,
    pub use_https: bool,
    pub ssl_mode: SslMode,
    pub device_model: Option<String>,
    pub device_version: Option<String>,
    pub key_role: Option<String>,
    pub is_default: bool,
    pub is_valid: bool,
    pub group_id: Option<String>,
    pub tags: Vec<String>,
    pub health_status: HealthStatus,
    pub last_latency_ms: Option<u64>,
    pub last_validated: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<&SavedConnection> for ConnectionSummary {
    fn from(conn: &SavedConnection) -> Self {
        Self {
            id: conn.id.clone(),
            name: conn.name.clone(),
            device_type: conn.device_type,
            hostname: conn.hostname.clone(),
            port: conn.port,
            use_https: conn.use_https,
            ssl_mode: conn.ssl_mode,
            device_model: conn.device_model.clone(),
            device_version: conn.device_version.clone(),
            key_role: conn.key_role.clone(),
            is_default: conn.is_default,
            is_valid: conn.is_valid,
            group_id: conn.group_id.clone(),
            tags: conn.tags.clone(),
            health_status: conn.health_status,
            last_latency_ms: conn.last_latency_ms,
            last_validated: conn.last_validated,
            created_at: conn.created_at,
        }
    }
}

/// Export format for connections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionExport {
    pub version: String,
    pub exported_at: DateTime<Utc>,
    pub connections: Vec<SavedConnection>,
    pub groups: Vec<ConnectionGroup>,
}

/// Update settings for a connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSettingsUpdate {
    pub name: Option<String>,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    pub use_https: Option<bool>,
    pub ssl_mode: Option<SslMode>,
    pub device_type: Option<DeviceType>,
    pub group_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
}

/// Health check result for a single connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionHealthResult {
    pub id: String,
    pub name: String,
    pub health_status: HealthStatus,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
    pub checked_at: DateTime<Utc>,
}
