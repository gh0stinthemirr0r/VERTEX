// PANOPTICUS - Global Health & Situational Awareness
// Comprehensive health analysis and scoring for Panorama-managed devices

use serde_json::Value;
use anyhow::Result;
use chrono::{DateTime, Utc, Duration};

#[derive(Debug, Clone)]
pub struct DeviceHealthSnapshot {
    pub device: DeviceHealthInfo,
    pub resources: ResourceMetrics,
    pub content: ContentVersions,
    pub jobs: JobStatusSummary,
    pub ha_state: Option<HAState>,
    pub health_score: f64,
    pub status: String, // "healthy", "warning", "critical"
    pub issues: Vec<HealthIssue>,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DeviceHealthInfo {
    pub serial: String,
    pub hostname: String,
    pub model: String,
    pub sw_version: String,
    pub connected: bool,
    pub ip_address: Option<String>,
    pub uptime: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResourceMetrics {
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub disk_usage: f64,
    pub session_count: i32,
    pub session_max: i32,
    pub packet_rate: Option<i64>,
    pub flow_rate: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct ContentVersions {
    pub app_version: Option<String>,
    pub threat_version: Option<String>,
    pub url_filtering_version: Option<String>,
    pub gp_client_version: Option<String>,
    pub content_age_days: Option<i64>, // Days since last content update
}

#[derive(Debug, Clone)]
pub struct JobStatusSummary {
    pub active_jobs: usize,
    pub failed_jobs_24h: usize,
    pub last_commit_time: Option<DateTime<Utc>>,
    pub pending_changes: bool,
}

#[derive(Debug, Clone)]
pub struct HAState {
    pub state: String, // "active", "passive", "disabled", "suspended", etc.
    pub peer_serial: Option<String>,
    pub peer_state: Option<String>,
    pub sync_status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HealthIssue {
    pub severity: String, // "critical", "warning", "info"
    pub category: String, // "connectivity", "resources", "content", "ha", "jobs"
    pub message: String,
    pub recommendation: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OrgHealthSnapshot {
    pub total_devices: usize,
    pub healthy_devices: usize,
    pub warning_devices: usize,
    pub critical_devices: usize,
    pub average_health_score: f64,
    pub devices: Vec<DeviceHealthSnapshot>,
    pub generated_at: DateTime<Utc>,
}

pub struct PanopticusAnalyzer;

impl PanopticusAnalyzer {
    /// Analyze device health and generate comprehensive health snapshot
    pub fn analyze_device_health(
        device_info: &Value,
        resources: &Value,
        content: &Value,
        jobs: &[Value],
        ha_state: Option<&Value>,
        last_commit: Option<DateTime<Utc>>,
    ) -> Result<DeviceHealthSnapshot> {
        // Extract device info
        let device = DeviceHealthInfo {
            serial: device_info.get("serial")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            hostname: device_info.get("hostname")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            model: device_info.get("model")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            sw_version: device_info.get("sw_version")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            connected: device_info.get("connected")
                .and_then(|v| v.as_bool())
                .unwrap_or(true), // Default to true - if device is in Panorama's managed list, it's connected
            ip_address: device_info.get("ip_address")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            uptime: device_info.get("uptime")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
        };
        
        // Extract resource metrics
        let resource_metrics = ResourceMetrics {
            cpu_usage: resources.get("cpu_usage")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            memory_usage: resources.get("memory_usage")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            disk_usage: resources.get("disk_usage")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            session_count: resources.get("session_count")
                .and_then(|v| v.as_i64())
                .map(|v| v as i32)
                .unwrap_or(0),
            session_max: resources.get("session_max")
                .and_then(|v| v.as_i64())
                .map(|v| v as i32)
                .unwrap_or(0),
            packet_rate: resources.get("packet_rate")
                .and_then(|v| v.as_i64()),
            flow_rate: resources.get("flow_rate")
                .and_then(|v| v.as_i64()),
        };
        
        // Extract content versions
        let content_versions = Self::extract_content_versions(content);
        
        // Analyze jobs
        let job_summary = Self::analyze_jobs(jobs, last_commit);
        
        // Extract HA state
        let ha = ha_state.map(|h| Self::extract_ha_state(h));
        
        // Calculate health score
        let (health_score, issues) = Self::calculate_health_score(
            &device,
            &resource_metrics,
            &content_versions,
            &job_summary,
            &ha,
        );
        
        // Determine status
        let status = if health_score < 50.0 {
            "critical"
        } else if health_score < 80.0 {
            "warning"
        } else {
            "healthy"
        };
        
        Ok(DeviceHealthSnapshot {
            device,
            resources: resource_metrics,
            content: content_versions,
            jobs: job_summary,
            ha_state: ha,
            health_score,
            status: status.to_string(),
            issues,
            last_updated: Utc::now(),
        })
    }
    
    /// Extract content versions from system info
    fn extract_content_versions(content: &Value) -> ContentVersions {
        let app_version = content.get("app_version")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let threat_version = content.get("threat_version")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let url_filtering_version = content.get("url_filtering_version")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let gp_client_version = content.get("gp_client_version")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        // Calculate content age (simplified - would need actual timestamp)
        let content_age_days = None; // Would need to parse version timestamps
        
        ContentVersions {
            app_version,
            threat_version,
            url_filtering_version,
            gp_client_version,
            content_age_days,
        }
    }
    
    /// Analyze job status
    fn analyze_jobs(jobs: &[Value], last_commit: Option<DateTime<Utc>>) -> JobStatusSummary {
        let now = Utc::now();
        let day_ago = now - Duration::days(1);
        
        let active_jobs = jobs.iter()
            .filter(|j| {
                j.get("status")
                    .and_then(|v| v.as_str())
                    .map(|s| s == "ACT" || s == "RUN")
                    .unwrap_or(false)
            })
            .count();
        
        let failed_jobs_24h = jobs.iter()
            .filter(|j| {
                if let Some(status) = j.get("status").and_then(|v| v.as_str()) {
                    if status == "FIN" || status == "FAIL" {
                        // Check if job completed/failed in last 24h
                        if let Some(completion_time) = j.get("tfinq")
                            .and_then(|v| v.as_str())
                            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                            .map(|dt| dt.with_timezone(&Utc))
                        {
                            return completion_time > day_ago;
                        }
                    }
                }
                false
            })
            .count();
        
        JobStatusSummary {
            active_jobs,
            failed_jobs_24h,
            last_commit_time: last_commit,
            pending_changes: false, // Would need to check Panorama config status
        }
    }
    
    /// Extract HA state information
    fn extract_ha_state(ha_data: &Value) -> HAState {
        let state = ha_data.get("state")
            .and_then(|v| v.as_str())
            .unwrap_or("disabled")
            .to_string();
        
        let peer_serial = ha_data.get("peer_serial")
            .or_else(|| ha_data.get("peer-serial"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let peer_state = ha_data.get("peer_state")
            .or_else(|| ha_data.get("peer-state"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let sync_status = ha_data.get("sync_status")
            .or_else(|| ha_data.get("sync-status"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        HAState {
            state,
            peer_serial,
            peer_state,
            sync_status,
        }
    }
    
    /// Calculate comprehensive health score (0-100)
    fn calculate_health_score(
        device: &DeviceHealthInfo,
        resources: &ResourceMetrics,
        content: &ContentVersions,
        jobs: &JobStatusSummary,
        ha_state: &Option<HAState>,
    ) -> (f64, Vec<HealthIssue>) {
        let mut score = 100.0;
        let mut issues = Vec::new();
        
        // Connectivity (30 points)
        if !device.connected {
            score -= 30.0;
            issues.push(HealthIssue {
                severity: "critical".to_string(),
                category: "connectivity".to_string(),
                message: "Device is not connected to Panorama".to_string(),
                recommendation: Some("Check network connectivity and Panorama management interface".to_string()),
            });
        }
        
        // Resource utilization (25 points)
        if resources.cpu_usage > 90.0 {
            score -= 15.0;
            issues.push(HealthIssue {
                severity: "critical".to_string(),
                category: "resources".to_string(),
                message: format!("CPU usage is critically high: {:.1}%", resources.cpu_usage),
                recommendation: Some("Investigate high CPU usage - check for resource-intensive processes or attacks".to_string()),
            });
        } else if resources.cpu_usage > 80.0 {
            score -= 8.0;
            issues.push(HealthIssue {
                severity: "warning".to_string(),
                category: "resources".to_string(),
                message: format!("CPU usage is elevated: {:.1}%", resources.cpu_usage),
                recommendation: Some("Monitor CPU usage and consider optimization".to_string()),
            });
        }
        
        if resources.memory_usage > 90.0 {
            score -= 15.0;
            issues.push(HealthIssue {
                severity: "critical".to_string(),
                category: "resources".to_string(),
                message: format!("Memory usage is critically high: {:.1}%", resources.memory_usage),
                recommendation: Some("Investigate high memory usage - may indicate memory leak or excessive sessions".to_string()),
            });
        } else if resources.memory_usage > 80.0 {
            score -= 8.0;
            issues.push(HealthIssue {
                severity: "warning".to_string(),
                category: "resources".to_string(),
                message: format!("Memory usage is elevated: {:.1}%", resources.memory_usage),
                recommendation: Some("Monitor memory usage".to_string()),
            });
        }
        
        if resources.disk_usage > 90.0 {
            score -= 10.0;
            issues.push(HealthIssue {
                severity: "critical".to_string(),
                category: "resources".to_string(),
                message: format!("Disk usage is critically high: {:.1}%", resources.disk_usage),
                recommendation: Some("Free up disk space - logs may be filling disk".to_string()),
            });
        } else if resources.disk_usage > 80.0 {
            score -= 5.0;
            issues.push(HealthIssue {
                severity: "warning".to_string(),
                category: "resources".to_string(),
                message: format!("Disk usage is elevated: {:.1}%", resources.disk_usage),
                recommendation: Some("Monitor disk usage and consider log cleanup".to_string()),
            });
        }
        
        // Session utilization (10 points)
        if resources.session_max > 0 {
            let session_utilization = (resources.session_count as f64 / resources.session_max as f64) * 100.0;
            if session_utilization > 90.0 {
                score -= 10.0;
                issues.push(HealthIssue {
                    severity: "critical".to_string(),
                    category: "resources".to_string(),
                    message: format!("Session capacity nearly exhausted: {}/{} ({:.1}%)", 
                        resources.session_count, resources.session_max, session_utilization),
                    recommendation: Some("Session capacity is critical - consider increasing limits or investigating session leaks".to_string()),
                });
            } else if session_utilization > 80.0 {
                score -= 5.0;
                issues.push(HealthIssue {
                    severity: "warning".to_string(),
                    category: "resources".to_string(),
                    message: format!("Session capacity is high: {}/{} ({:.1}%)", 
                        resources.session_count, resources.session_max, session_utilization),
                    recommendation: Some("Monitor session usage".to_string()),
                });
            }
        }
        
        // HA state (15 points)
        if let Some(ha) = ha_state {
            match ha.state.as_str() {
                "suspended" | "error" | "non-functional" => {
                    score -= 15.0;
                    issues.push(HealthIssue {
                        severity: "critical".to_string(),
                        category: "ha".to_string(),
                        message: format!("HA state is problematic: {}", ha.state),
                        recommendation: Some("Investigate HA configuration and peer connectivity".to_string()),
                    });
                }
                "passive" => {
                    // Passive is normal, but check peer state
                    if let Some(ref peer_state) = ha.peer_state {
                        if peer_state != "active" {
                            score -= 5.0;
                            issues.push(HealthIssue {
                                severity: "warning".to_string(),
                                category: "ha".to_string(),
                                message: format!("HA peer state is not active: {}", peer_state),
                                recommendation: Some("Verify HA peer is functioning correctly".to_string()),
                            });
                        }
                    }
                }
                _ => {} // active, disabled (no HA) are fine
            }
        }
        
        // Job status (10 points)
        if jobs.active_jobs > 5 {
            score -= 5.0;
            issues.push(HealthIssue {
                severity: "warning".to_string(),
                category: "jobs".to_string(),
                message: format!("Multiple active jobs: {}", jobs.active_jobs),
                recommendation: Some("Monitor job queue - high number of active jobs may indicate issues".to_string()),
            });
        }
        
        if jobs.failed_jobs_24h > 0 {
            score -= (jobs.failed_jobs_24h as f64 * 2.0).min(10.0);
            issues.push(HealthIssue {
                severity: if jobs.failed_jobs_24h > 3 { "critical" } else { "warning" }.to_string(),
                category: "jobs".to_string(),
                message: format!("{} failed jobs in last 24 hours", jobs.failed_jobs_24h),
                recommendation: Some("Review failed jobs and investigate root causes".to_string()),
            });
        }
        
        // Content freshness (10 points)
        if let Some(age_days) = content.content_age_days {
            if age_days > 30 {
                score -= 10.0;
                issues.push(HealthIssue {
                    severity: "critical".to_string(),
                    category: "content".to_string(),
                    message: format!("Content updates are {} days old", age_days),
                    recommendation: Some("Update content packages - outdated content reduces security effectiveness".to_string()),
                });
            } else if age_days > 14 {
                score -= 5.0;
                issues.push(HealthIssue {
                    severity: "warning".to_string(),
                    category: "content".to_string(),
                    message: format!("Content updates are {} days old", age_days),
                    recommendation: Some("Consider updating content packages".to_string()),
                });
            }
        }
        
        // Ensure score doesn't go below 0
        score = score.max(0.0);
        
        (score, issues)
    }
    
    /// Generate organization-wide health snapshot
    pub fn generate_org_snapshot(devices: Vec<DeviceHealthSnapshot>) -> OrgHealthSnapshot {
        let total = devices.len();
        let healthy = devices.iter().filter(|d| d.status == "healthy").count();
        let warning = devices.iter().filter(|d| d.status == "warning").count();
        let critical = devices.iter().filter(|d| d.status == "critical").count();
        
        let avg_score = if total > 0 {
            devices.iter().map(|d| d.health_score).sum::<f64>() / total as f64
        } else {
            0.0
        };
        
        OrgHealthSnapshot {
            total_devices: total,
            healthy_devices: healthy,
            warning_devices: warning,
            critical_devices: critical,
            average_health_score: avg_score,
            devices,
            generated_at: Utc::now(),
        }
    }
}

