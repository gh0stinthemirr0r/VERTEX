//! RSAT Vision - Windows RSAT Tool Management
//!
//! Provides functionality to manage Windows Remote Server Administration Tools (RSAT)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RsatSystemStatus {
    #[serde(rename = "osVersion")]
    pub os_version: String,
    #[serde(rename = "wsusStatus")]
    pub wsus_status: String,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    #[serde(rename = "internetConnected")]
    pub internet_connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RsatFeatureState {
    Installed,
    NotPresent,
    Installing,
    Removing,
    Error,
    Unknown,
}

// List of all RSAT features
const RSAT_FEATURES: &[&str] = &[
    "Rsat.ActiveDirectory.DS-LDS.Tools",
    "Rsat.DHCP.Tools",
    "Rsat.Dns.Tools",
    "Rsat.GroupPolicy.Management.Tools",
    "Rsat.ServerManager.Tools",
    "Rsat.FileServices.Tools",
    "Rsat.IPAM.Client.Tools",
    "Rsat.LLDP.Tools",
    "Rsat.NetworkController.Tools",
    "Rsat.NetworkLoadBalancing.Tools",
    "Rsat.RemoteAccess.Management.Tools",
    "Rsat.RemoteDesktop.Services.Tools",
    "Rsat.StorageMigrationService.Management.Tools",
    "Rsat.StorageReplica.Tools",
    "Rsat.SystemInsights.Management.Tools",
    "Rsat.VolumeActivation.Tools",
    "Rsat.WSUS.Tools",
    "Rsat.CertificateServices.Tools",
    "Rsat.BitLocker.Recovery.Tools",
    "Rsat.FailoverCluster.Management.Tools",
    "Rsat.Shielded.VM.Tools",
];

#[tauri::command]
pub async fn rsat_get_system_status() -> Result<RsatSystemStatus, String> {
    let os_version = get_os_version();
    let wsus_status = check_wsus_status();
    let is_admin = check_admin_status();
    let internet_connected = check_internet_connectivity().await;

    Ok(RsatSystemStatus {
        os_version,
        wsus_status,
        is_admin,
        internet_connected,
    })
}

fn get_os_version() -> String {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_OperatingSystem).Caption + ' (Build ' + (Get-CimInstance Win32_OperatingSystem).BuildNumber + ')'"
        ])
        .output();

    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => "Unknown Windows Version".to_string(),
    }
}

fn check_wsus_status() -> String {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "if (Get-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate' -Name 'WUServer' -ErrorAction SilentlyContinue) { 'WSUS' } else { 'Direct' }"
        ])
        .output();

    match output {
        Ok(out) => {
            let result = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if result == "WSUS" { "WSUS".to_string() } else { "Direct".to_string() }
        }
        Err(_) => "Unknown".to_string(),
    }
}

fn check_admin_status() -> bool {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)"
        ])
        .output();

    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_lowercase() == "true",
        Err(_) => false,
    }
}

async fn check_internet_connectivity() -> bool {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Test-Connection -ComputerName 'download.microsoft.com' -Count 1 -Quiet"
        ])
        .output();

    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_lowercase() == "true",
        Err(_) => false,
    }
}

#[tauri::command]
pub async fn rsat_scan_features() -> Result<HashMap<String, RsatFeatureState>, String> {
    let mut states = HashMap::new();

    let script = r#"
        $features = @{}
        Get-WindowsCapability -Online -Name 'Rsat.*' | ForEach-Object {
            $name = $_.Name -replace '~~~~.*$', ''
            $features[$name] = $_.State.ToString()
        }
        $features | ConvertTo-Json -Compress
    "#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output();

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();

            if let Ok(json_states) = serde_json::from_str::<HashMap<String, String>>(&stdout) {
                for (name, state_str) in json_states {
                    let state = match state_str.as_str() {
                        "Installed" => RsatFeatureState::Installed,
                        "NotPresent" => RsatFeatureState::NotPresent,
                        _ => RsatFeatureState::Unknown,
                    };
                    states.insert(name, state);
                }
            }

            // Fill in any missing features
            for feature in RSAT_FEATURES {
                if !states.contains_key(*feature) {
                    states.insert(feature.to_string(), RsatFeatureState::Unknown);
                }
            }
        }
        Err(_) => {
            for feature in RSAT_FEATURES {
                states.insert(feature.to_string(), RsatFeatureState::Unknown);
            }
        }
    }

    Ok(states)
}

#[tauri::command]
pub async fn rsat_install_feature(feature_name: String) -> Result<bool, String> {
    let script = format!(
        r#"
        try {{
            $cap = Get-WindowsCapability -Online -Name '{}*' | Where-Object {{ $_.State -ne 'Installed' }} | Select-Object -First 1
            if ($cap) {{
                $result = Add-WindowsCapability -Online -Name $cap.Name -ErrorAction Stop
                if ($result.RestartNeeded) {{ 'REBOOT' }} else {{ 'SUCCESS' }}
            }} else {{
                $installed = Get-WindowsCapability -Online -Name '{}*' | Where-Object {{ $_.State -eq 'Installed' }}
                if ($installed) {{ 'ALREADY_INSTALLED' }} else {{ 'NOT_FOUND' }}
            }}
        }} catch {{
            "ERROR: $($_.Exception.Message)"
        }}
        "#,
        feature_name, feature_name
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if !stderr.is_empty() {
            return Err(format!("Installation failed: {}", stderr));
        }
        return Err("Installation returned no output".to_string());
    }

    if stdout.starts_with("ERROR:") {
        Err(stdout)
    } else if stdout == "NOT_FOUND" {
        Err(format!("Feature '{}' not found on this system", feature_name))
    } else if stdout == "SUCCESS" || stdout == "REBOOT" || stdout == "ALREADY_INSTALLED" {
        Ok(true)
    } else {
        Err(format!("Unexpected response: {}", stdout))
    }
}

#[tauri::command]
pub async fn rsat_uninstall_feature(feature_name: String) -> Result<bool, String> {
    let script = format!(
        r#"
        try {{
            $cap = Get-WindowsCapability -Online -Name '{}*' | Select-Object -First 1
            if ($cap -and $cap.State -eq 'Installed') {{
                $result = Remove-WindowsCapability -Online -Name $cap.Name -ErrorAction Stop
                if ($result.RestartNeeded) {{ 'REBOOT' }} else {{ 'SUCCESS' }}
            }} else {{
                'NOT_INSTALLED'
            }}
        }} catch {{
            "ERROR: $($_.Exception.Message)"
        }}
        "#,
        feature_name
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| e.to_string())?;

    let result = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if result.starts_with("ERROR:") {
        Err(result)
    } else {
        Ok(result == "SUCCESS" || result == "REBOOT" || result == "NOT_INSTALLED")
    }
}

#[tauri::command]
pub async fn rsat_launch_tool(executable: String, tool_type: String) -> Result<(), String> {
    match tool_type.as_str() {
        "MMC" => {
            Command::new("mmc.exe")
                .arg(&executable)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "EXE" => {
            Command::new("cmd")
                .args(["/c", "start", "", &executable])
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "PowerShell" => {
            Command::new("powershell.exe")
                .args(["-NoExit", "-Command", &format!("Start-Process '{}'", executable)])
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        _ => {
            Command::new("cmd")
                .args(["/c", "start", "", &executable])
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}
