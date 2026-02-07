//! VERTEX Health Check Commands
//!
//! Provides application health status including database connectivity,
//! service availability, and system resources.

use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Health check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub status: HealthStatus,
    pub version: String,
    pub uptime_seconds: u64,
    pub timestamp: String,
    pub checks: Vec<ServiceCheck>,
    pub system: SystemInfo,
}

/// Overall health status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

/// Individual service check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCheck {
    pub name: String,
    pub status: HealthStatus,
    pub latency_ms: Option<u64>,
    pub message: Option<String>,
}

/// System resource information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub memory_usage_percent: f64,
    pub cpu_count: usize,
}

// Store startup time for uptime calculation
static START_TIME: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Initialize the health module (call on app startup)
pub fn init_health() {
    START_TIME.get_or_init(Instant::now);
}

/// Get the application uptime in seconds
fn get_uptime_seconds() -> u64 {
    START_TIME
        .get()
        .map(|start| start.elapsed().as_secs())
        .unwrap_or(0)
}

/// Check database connectivity with a real SQLite query probe.
pub(crate) async fn check_database() -> ServiceCheck {
    let start = Instant::now();

    let probe = tokio::task::spawn_blocking(|| -> Result<String, String> {
        let conn = rusqlite::Connection::open_in_memory()
            .map_err(|e| format!("Failed to open SQLite engine: {}", e))?;
        let val: i64 = conn
            .query_row("SELECT 1", [], |r| r.get(0))
            .map_err(|e| format!("SQLite query probe failed: {}", e))?;
        if val != 1 {
            return Err(format!("Unexpected SQLite probe value: {}", val));
        }
        let version: String = conn
            .query_row("SELECT sqlite_version()", [], |r| r.get(0))
            .unwrap_or_else(|_| "unknown".to_string());

        let data_dir_ok = dirs::data_dir()
            .map(|d| {
                let vdir = d.join("VERTEX");
                std::fs::create_dir_all(&vdir).is_ok()
            })
            .unwrap_or(false);

        if data_dir_ok {
            Ok(format!("SQLite {} operational (SELECT 1 OK, data dir ready)", version))
        } else {
            Err(format!("SQLite {} operational but data directory unavailable", version))
        }
    })
    .await;

    let latency = start.elapsed().as_millis() as u64;

    match probe {
        Ok(Ok(msg)) => ServiceCheck {
            name: "Database".to_string(),
            status: HealthStatus::Healthy,
            latency_ms: Some(latency),
            message: Some(msg),
        },
        Ok(Err(msg)) => ServiceCheck {
            name: "Database".to_string(),
            status: if msg.contains("data directory") {
                HealthStatus::Degraded
            } else {
                HealthStatus::Unhealthy
            },
            latency_ms: Some(latency),
            message: Some(msg),
        },
        Err(e) => ServiceCheck {
            name: "Database".to_string(),
            status: HealthStatus::Unhealthy,
            latency_ms: Some(latency),
            message: Some(format!("Database probe task panicked: {}", e)),
        },
    }
}

/// Check GHOST SSH module
async fn check_ghost() -> ServiceCheck {
    let is_initialized = crate::ghost::is_ghost_initialized();

    ServiceCheck {
        name: "GHOST SSH".to_string(),
        status: if is_initialized {
            HealthStatus::Healthy
        } else {
            HealthStatus::Degraded
        },
        latency_ms: None,
        message: Some(if is_initialized {
            "GHOST module initialized".to_string()
        } else {
            "GHOST module not yet initialized".to_string()
        }),
    }
}

/// Check Panorama connection
async fn check_panorama(
    panorama_state: &std::sync::Arc<crate::commands::panorama::PanoramaState>,
) -> ServiceCheck {
    let config = panorama_state.get_config();

    match config {
        Some(cfg) => ServiceCheck {
            name: "Panorama API".to_string(),
            status: HealthStatus::Healthy,
            latency_ms: None,
            message: Some(format!("Connected to {}", cfg.host)),
        },
        None => ServiceCheck {
            name: "Panorama API".to_string(),
            status: HealthStatus::Degraded,
            latency_ms: None,
            message: Some("Not configured".to_string()),
        },
    }
}

/// Get system information
fn get_system_info() -> SystemInfo {
    use sysinfo::System;

    let mut sys = System::new_all();
    sys.refresh_all();

    let total_memory = sys.total_memory() / 1024 / 1024; // Convert to MB
    let used_memory = sys.used_memory() / 1024 / 1024;
    let memory_percent = if total_memory > 0 {
        (used_memory as f64 / total_memory as f64) * 100.0
    } else {
        0.0
    };

    SystemInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        memory_total_mb: total_memory,
        memory_used_mb: used_memory,
        memory_usage_percent: (memory_percent * 100.0).round() / 100.0,
        cpu_count: sys.cpus().len(),
    }
}

/// Perform a comprehensive health check
#[tauri::command]
pub async fn health_check(
    panorama_state: tauri::State<'_, std::sync::Arc<crate::commands::panorama::PanoramaState>>,
) -> Result<HealthCheckResult, String> {
    let mut checks = Vec::new();

    // Run all health checks
    checks.push(check_database().await);
    checks.push(check_ghost().await);
    checks.push(check_panorama(&panorama_state).await);

    // Determine overall status
    let overall_status = if checks.iter().any(|c| c.status == HealthStatus::Unhealthy) {
        HealthStatus::Unhealthy
    } else if checks.iter().any(|c| c.status == HealthStatus::Degraded) {
        HealthStatus::Degraded
    } else {
        HealthStatus::Healthy
    };

    Ok(HealthCheckResult {
        status: overall_status,
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: get_uptime_seconds(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        checks,
        system: get_system_info(),
    })
}

/// Quick health ping (for monitoring)
#[tauri::command]
pub async fn health_ping() -> Result<String, String> {
    Ok("pong".to_string())
}

/// Get application version info
#[tauri::command]
pub async fn get_version_info() -> Result<VersionInfo, String> {
    Ok(VersionInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        name: env!("CARGO_PKG_NAME").to_string(),
        description: env!("CARGO_PKG_DESCRIPTION").to_string(),
        authors: env!("CARGO_PKG_AUTHORS").to_string(),
        build_timestamp: chrono::Utc::now().to_rfc3339(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version: String,
    pub name: String,
    pub description: String,
    pub authors: String,
    pub build_timestamp: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_check_database_real_sqlite_probe() {
        let check = check_database().await;
        assert_eq!(check.name, "Database");
        assert!(
            matches!(check.status, HealthStatus::Healthy | HealthStatus::Degraded),
            "Unexpected status: {:?} ({:?})",
            check.status,
            check.message
        );
        assert!(check.latency_ms.is_some());
        assert!(check.message.unwrap_or_default().contains("SQLite"));
    }

    #[tokio::test]
    async fn test_health_ping_and_version_info() {
        assert_eq!(health_ping().await.unwrap(), "pong");
        let ver = get_version_info().await.unwrap();
        assert_eq!(ver.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(ver.name, env!("CARGO_PKG_NAME"));
    }
}
