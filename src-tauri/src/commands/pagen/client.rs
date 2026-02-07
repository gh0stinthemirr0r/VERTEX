//! Palo Alto API Client
//! Client for interacting with Palo Alto Panorama and Firewall XML API

use crate::commands::pagen::types::{
    ConnectivityResult, DeviceInfo, DeviceType, PaGenError, PaGenErrorCode,
};
use reqwest::{Client, ClientBuilder};
use std::time::Duration;
use tracing::{debug, error, info};

pub type Result<T> = std::result::Result<T, PaGenError>;

/// Palo Alto API Client - works with both Panorama and Firewalls
pub struct PaloAltoClient {
    base_url: String,
    client: Client,
    api_key: Option<String>,
    device_type: DeviceType,
}

impl PaloAltoClient {
    /// Create a new client for API key generation (no key yet)
    pub fn new(
        hostname: &str,
        port: u16,
        use_https: bool,
        verify_ssl: bool,
        timeout_ms: u64,
        device_type: DeviceType,
    ) -> Result<Self> {
        let scheme = if use_https { "https" } else { "http" };
        let base_url = format!("{}://{}:{}", scheme, hostname, port);

        let client = ClientBuilder::new()
            .danger_accept_invalid_certs(!verify_ssl)
            .timeout(Duration::from_millis(timeout_ms))
            .connect_timeout(Duration::from_millis(10_000))
            .pool_max_idle_per_host(1)
            .build()
            .map_err(|e| PaGenError::connection(format!("Failed to create HTTP client: {}", e)))?;

        Ok(Self {
            base_url,
            client,
            api_key: None,
            device_type,
        })
    }

    /// Create a client with an existing API key
    pub fn with_api_key(
        hostname: &str,
        port: u16,
        use_https: bool,
        verify_ssl: bool,
        api_key: String,
        timeout_ms: u64,
        device_type: DeviceType,
    ) -> Result<Self> {
        let mut client = Self::new(hostname, port, use_https, verify_ssl, timeout_ms, device_type)?;
        client.api_key = Some(api_key);
        Ok(client)
    }

    /// Generate API key from username/password
    pub async fn generate_api_key(&self, username: &str, password: &str) -> Result<String> {
        info!("Generating API key for user: {}", username);

        let url = format!(
            "{}/api/?type=keygen&user={}&password={}",
            self.base_url,
            urlencoding::encode(username),
            urlencoding::encode(password)
        );

        debug!(
            "Sending keygen request to: {}/api/?type=keygen&user={}&password=***",
            self.base_url, username
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| self.map_reqwest_error(e))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| PaGenError::api_error(format!("Failed to read response: {}", e)))?;

        debug!("Keygen response status: {}, body length: {}", status, body.len());

        // Parse XML response
        self.parse_keygen_response(&body)
    }

    /// Parse keygen XML response
    fn parse_keygen_response(&self, xml: &str) -> Result<String> {
        // Check for error response
        if xml.contains("status=\"error\"") || xml.contains("status='error'") {
            let msg = self.extract_xml_value(xml, "msg")
                .or_else(|_| self.extract_xml_value(xml, "line"))
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!("Keygen failed: {}", msg);
            return Err(self.map_api_error(&msg));
        }

        // Extract key
        if let Ok(key) = self.extract_xml_value(xml, "key") {
            if !key.is_empty() {
                info!("API key generated successfully");
                return Ok(key);
            }
        }

        Err(PaGenError::api_error("No API key in response".into()))
    }

    /// Test connectivity to device
    pub async fn test_connectivity(&self) -> Result<ConnectivityResult> {
        let start = std::time::Instant::now();

        // Simple connectivity test - just try to reach the API
        let url = format!("{}/api/", self.base_url);

        match self.client.get(&url).send().await {
            Ok(response) => {
                let latency = start.elapsed().as_millis() as u64;
                Ok(ConnectivityResult {
                    success: true,
                    device_type: self.device_type,
                    dns_resolved: true,
                    dns_ip: None,
                    tcp_connected: true,
                    tcp_latency_ms: Some(latency),
                    ssl_valid: true,
                    ssl_issuer: None,
                    ssl_expires: None,
                    ssl_hostname_match: true,
                    ssl_fingerprint: None,
                    tofu_new_fingerprint: false,
                    tofu_fingerprint_matched: None,
                    api_responsive: response.status().is_success() || response.status().as_u16() == 403,
                    device_version: None,
                    error: None,
                })
            }
            Err(e) => {
                let error = self.map_reqwest_error(e);
                Ok(ConnectivityResult {
                    success: false,
                    device_type: self.device_type,
                    dns_resolved: !matches!(error.code, PaGenErrorCode::DnsFailed),
                    dns_ip: None,
                    tcp_connected: false,
                    tcp_latency_ms: None,
                    ssl_valid: !matches!(
                        error.code,
                        PaGenErrorCode::SslError | PaGenErrorCode::SslExpired
                    ),
                    ssl_issuer: None,
                    ssl_expires: None,
                    ssl_hostname_match: true,
                    ssl_fingerprint: None,
                    tofu_new_fingerprint: false,
                    tofu_fingerprint_matched: None,
                    api_responsive: false,
                    device_version: None,
                    error: Some(error),
                })
            }
        }
    }

    /// Get system info using API key
    pub async fn get_system_info(&self) -> Result<DeviceInfo> {
        let api_key = self
            .api_key
            .as_ref()
            .ok_or_else(|| PaGenError::api_error("No API key configured".into()))?;

        let cmd = "<show><system><info></info></system></show>";
        let url = format!(
            "{}/api/?type=op&cmd={}&key={}",
            self.base_url,
            urlencoding::encode(cmd),
            api_key
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| self.map_reqwest_error(e))?;

        let body = response
            .text()
            .await
            .map_err(|e| PaGenError::api_error(format!("Failed to read response: {}", e)))?;

        self.parse_system_info(&body)
    }

    /// Parse system info XML response
    fn parse_system_info(&self, xml: &str) -> Result<DeviceInfo> {
        if xml.contains("status=\"error\"") || xml.contains("status='error'") {
            return Err(PaGenError::api_error("Failed to get system info".into()));
        }

        let hostname = self.extract_xml_value(xml, "hostname").unwrap_or_default();
        let ip_address = self.extract_xml_value(xml, "ip-address").unwrap_or_default();
        let model = self.extract_xml_value(xml, "model").unwrap_or_default();
        let serial = self.extract_xml_value(xml, "serial").unwrap_or_default();
        let sw_version = self.extract_xml_value(xml, "sw-version").unwrap_or_default();
        let app_version = self.extract_xml_value(xml, "app-version").ok();
        let av_version = self.extract_xml_value(xml, "av-version").ok();
        let wildfire_version = self.extract_xml_value(xml, "wildfire-version").ok();
        let uptime = self.extract_xml_value(xml, "uptime").ok();

        // Detect device type from model
        let device_type = if model.starts_with("Panorama") || model.contains("M-") {
            DeviceType::Panorama
        } else {
            DeviceType::Firewall
        };

        Ok(DeviceInfo {
            device_type,
            hostname,
            ip_address,
            model,
            serial,
            sw_version,
            app_version,
            av_version,
            wildfire_version,
            uptime,
            admin_role: None,
        })
    }

    /// Validate an API key
    pub async fn validate_api_key(&self) -> Result<bool> {
        match self.get_system_info().await {
            Ok(_) => Ok(true),
            Err(e) => {
                if matches!(
                    e.code,
                    PaGenErrorCode::AuthFailed | PaGenErrorCode::PermDenied
                ) {
                    Ok(false)
                } else {
                    Err(e)
                }
            }
        }
    }

    /// Get admin role for username
    pub async fn get_admin_role(&self, username: &str) -> Result<String> {
        let api_key = self
            .api_key
            .as_ref()
            .ok_or_else(|| PaGenError::api_error("No API key configured".into()))?;

        let cmd = format!("<show><admins><admin>{}</admin></admins></show>", username);
        let url = format!(
            "{}/api/?type=op&cmd={}&key={}",
            self.base_url,
            urlencoding::encode(&cmd),
            api_key
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| self.map_reqwest_error(e))?;

        let body = response
            .text()
            .await
            .map_err(|e| PaGenError::api_error(format!("Failed to read response: {}", e)))?;

        // Parse and extract role (simplified)
        if body.contains("superuser") {
            Ok("superuser".into())
        } else if body.contains("superreader") {
            Ok("superreader".into())
        } else if body.contains("deviceadmin") {
            Ok("deviceadmin".into())
        } else {
            Ok("custom".into())
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // HELPER METHODS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Extract XML value from a simple tag
    fn extract_xml_value(&self, xml: &str, tag: &str) -> Result<String> {
        let start_tag = format!("<{}>", tag);
        let end_tag = format!("</{}>", tag);

        if let Some(start_pos) = xml.find(&start_tag) {
            if let Some(end_pos) = xml[start_pos..].find(&end_tag) {
                let value = &xml[start_pos + start_tag.len()..start_pos + end_pos];
                return Ok(value.trim().to_string());
            }
        }

        Err(PaGenError::api_error(format!("Tag '{}' not found", tag)))
    }

    fn map_reqwest_error(&self, e: reqwest::Error) -> PaGenError {
        if e.is_timeout() {
            PaGenError {
                code: PaGenErrorCode::ConnTimeout,
                message: "Connection timed out".into(),
                details: Some(e.to_string()),
                http_status: None,
                troubleshooting: PaGenErrorCode::ConnTimeout.troubleshooting_tips(),
            }
        } else if e.is_connect() {
            let msg = e.to_string().to_lowercase();
            if msg.contains("dns") || msg.contains("resolve") {
                PaGenError {
                    code: PaGenErrorCode::DnsFailed,
                    message: "DNS resolution failed".into(),
                    details: Some(e.to_string()),
                    http_status: None,
                    troubleshooting: PaGenErrorCode::DnsFailed.troubleshooting_tips(),
                }
            } else if msg.contains("refused") {
                PaGenError {
                    code: PaGenErrorCode::ConnRefused,
                    message: "Connection refused".into(),
                    details: Some(e.to_string()),
                    http_status: None,
                    troubleshooting: PaGenErrorCode::ConnRefused.troubleshooting_tips(),
                }
            } else {
                PaGenError {
                    code: PaGenErrorCode::ConnTimeout,
                    message: "Connection failed".into(),
                    details: Some(e.to_string()),
                    http_status: None,
                    troubleshooting: PaGenErrorCode::ConnTimeout.troubleshooting_tips(),
                }
            }
        } else if e.to_string().to_lowercase().contains("certificate")
            || e.to_string().to_lowercase().contains("ssl")
            || e.to_string().to_lowercase().contains("tls")
        {
            PaGenError {
                code: PaGenErrorCode::SslError,
                message: "SSL/TLS error".into(),
                details: Some(e.to_string()),
                http_status: None,
                troubleshooting: PaGenErrorCode::SslError.troubleshooting_tips(),
            }
        } else {
            PaGenError {
                code: PaGenErrorCode::Unknown,
                message: "Connection error".into(),
                details: Some(e.to_string()),
                http_status: e.status().map(|s| s.as_u16()),
                troubleshooting: vec!["Check network connectivity".into()],
            }
        }
    }

    fn map_api_error(&self, msg: &str) -> PaGenError {
        let msg_lower = msg.to_lowercase();

        if msg_lower.contains("invalid")
            && (msg_lower.contains("credential")
                || msg_lower.contains("password")
                || msg_lower.contains("username"))
        {
            PaGenError {
                code: PaGenErrorCode::AuthFailed,
                message: "Invalid credentials".into(),
                details: Some(msg.to_string()),
                http_status: Some(403),
                troubleshooting: PaGenErrorCode::AuthFailed.troubleshooting_tips(),
            }
        } else if msg_lower.contains("locked") {
            PaGenError {
                code: PaGenErrorCode::AuthLocked,
                message: "Account is locked".into(),
                details: Some(msg.to_string()),
                http_status: Some(403),
                troubleshooting: PaGenErrorCode::AuthLocked.troubleshooting_tips(),
            }
        } else if msg_lower.contains("disabled") || msg_lower.contains("not enabled") {
            PaGenError {
                code: PaGenErrorCode::ApiDisabled,
                message: "API access is disabled".into(),
                details: Some(msg.to_string()),
                http_status: Some(403),
                troubleshooting: PaGenErrorCode::ApiDisabled.troubleshooting_tips(),
            }
        } else if msg_lower.contains("permission") || msg_lower.contains("unauthorized") {
            PaGenError {
                code: PaGenErrorCode::PermDenied,
                message: "Insufficient permissions".into(),
                details: Some(msg.to_string()),
                http_status: Some(403),
                troubleshooting: PaGenErrorCode::PermDenied.troubleshooting_tips(),
            }
        } else {
            PaGenError {
                code: PaGenErrorCode::ApiError,
                message: msg.to_string(),
                details: None,
                http_status: None,
                troubleshooting: vec!["Check device logs for details".into()],
            }
        }
    }
}
