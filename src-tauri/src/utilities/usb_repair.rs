//! USB Repair - USB Device Management and Repair Tool
//!
//! Provides functionality to manage, diagnose, and repair USB storage devices

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Stdio;
use tokio::process::Command as AsyncCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: String,
    pub product: String,
    pub serial_number: String,
    pub device_path: String,
    pub is_removable: bool,
    pub capacity_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
    pub file_system: String,
    pub health_status: String,
    pub last_checked: Option<String>,
    pub device_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDeviceStats {
    pub device_path: String,
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_size: u64,
    pub largest_file: String,
    pub largest_file_size: u64,
    pub file_types: HashMap<String, u64>,
    pub last_scan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbRepairResult {
    pub success: bool,
    pub message: String,
    pub details: Vec<String>,
}

#[tauri::command]
pub async fn usb_get_devices() -> Result<Vec<UsbDevice>, String> {
    use sysinfo::Disks;

    let disks_info = Disks::new_with_refreshed_list();
    let mut devices: Vec<UsbDevice> = Vec::new();

    for disk in disks_info.list() {
        if disk.is_removable() {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);

            let device_path = disk.mount_point().to_string_lossy().to_string();
            let health_status = determine_health_status(total, available);

            devices.push(UsbDevice {
                vendor_id: 0,
                product_id: 0,
                manufacturer: "Unknown".to_string(),
                product: disk.name().to_string_lossy().to_string(),
                serial_number: "Unknown".to_string(),
                device_path,
                is_removable: true,
                capacity_bytes: total,
                free_bytes: available,
                used_bytes: used,
                file_system: disk.file_system().to_string_lossy().to_string(),
                health_status,
                last_checked: Some(chrono::Utc::now().to_rfc3339()),
                device_type: "Mass Storage".to_string(),
            });
        }
    }

    Ok(devices)
}

fn determine_health_status(total: u64, available: u64) -> String {
    if total == 0 {
        return "Error".to_string();
    }

    let used_percent = ((total - available) * 100) / total;

    if used_percent > 95 {
        "Critical".to_string()
    } else if used_percent > 85 {
        "Warning".to_string()
    } else if used_percent > 50 {
        "Good".to_string()
    } else {
        "Excellent".to_string()
    }
}

#[tauri::command]
pub async fn usb_check_health(device_path: String) -> Result<UsbDevice, String> {
    use sysinfo::Disks;

    let disks_info = Disks::new_with_refreshed_list();
    let normalized_path = device_path.trim_end_matches('\\').trim_end_matches('/');

    let mut found_disk: Option<&sysinfo::Disk> = None;
    for disk in disks_info.list() {
        let mount_point = disk.mount_point().to_string_lossy();
        let normalized_mount = mount_point.trim_end_matches('\\').trim_end_matches('/');

        if normalized_mount.eq_ignore_ascii_case(normalized_path) {
            found_disk = Some(disk);
            break;
        }
    }

    let disk = found_disk.ok_or_else(|| format!("Device not found: {}", device_path))?;

    let mount_point = disk.mount_point().to_string_lossy().to_string();
    let mut health_status = "Excellent".to_string();

    // Check file system dirty flag
    let drive_letter = mount_point.chars().next().unwrap_or('C').to_uppercase().to_string();
    if let Ok(is_dirty) = check_filesystem_dirty(&drive_letter).await {
        if is_dirty {
            health_status = "Warning".to_string();
        }
    }

    // Run read-only chkdsk
    if let Ok(result) = run_chkdsk_readonly(&mount_point).await {
        if !result.success {
            health_status = "Warning".to_string();
        }
        for detail in &result.details {
            let detail_lower = detail.to_lowercase();
            if detail_lower.contains("bad sector") || detail_lower.contains("corrupt") {
                health_status = "Critical".to_string();
            }
        }
    }

    let total = disk.total_space();
    let available = disk.available_space();
    let used = total.saturating_sub(available);
    let space_status = determine_health_status(total, available);

    if space_status == "Critical" || health_status == "Critical" {
        health_status = "Critical".to_string();
    } else if space_status == "Warning" && health_status == "Excellent" {
        health_status = "Warning".to_string();
    }

    Ok(UsbDevice {
        vendor_id: 0,
        product_id: 0,
        manufacturer: "Unknown".to_string(),
        product: disk.name().to_string_lossy().to_string(),
        serial_number: "Unknown".to_string(),
        device_path: mount_point,
        is_removable: disk.is_removable(),
        capacity_bytes: total,
        free_bytes: available,
        used_bytes: used,
        file_system: disk.file_system().to_string_lossy().to_string(),
        health_status,
        last_checked: Some(chrono::Utc::now().to_rfc3339()),
        device_type: "Mass Storage".to_string(),
    })
}

async fn check_filesystem_dirty(drive_letter: &str) -> Result<bool, String> {
    let mut cmd = AsyncCommand::new("fsutil");
    cmd.arg("dirty");
    cmd.arg("query");
    cmd.arg(format!("{}:", drive_letter));
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().await.map_err(|e| format!("Failed to check filesystem: {}", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    Ok(stdout.to_lowercase().contains("is dirty") || stdout.to_lowercase().contains("dirty bit"))
}

async fn run_chkdsk_readonly(device_path: &str) -> Result<UsbRepairResult, String> {
    let drive_letter = device_path
        .chars()
        .next()
        .ok_or_else(|| "Invalid device path".to_string())?
        .to_uppercase()
        .to_string();

    let mut cmd = AsyncCommand::new("chkdsk");
    cmd.arg(format!("{}:", drive_letter));
    cmd.arg("/scan");
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().await.map_err(|e| format!("Failed to run chkdsk: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let success = output.status.success();
    let mut details = Vec::new();

    for line in stdout.lines() {
        if !line.trim().is_empty() {
            details.push(line.to_string());
        }
    }

    for line in stderr.lines() {
        if !line.trim().is_empty() {
            details.push(format!("ERROR: {}", line));
        }
    }

    Ok(UsbRepairResult {
        success,
        message: if success {
            format!("chkdsk scan completed on drive {}", drive_letter)
        } else {
            format!("chkdsk scan found issues on drive {}", drive_letter)
        },
        details,
    })
}

#[tauri::command]
pub async fn usb_repair_device(device_path: String) -> Result<UsbRepairResult, String> {
    let mut details = Vec::new();
    let mut success = true;

    // Step 1: Check disk health
    details.push("Step 1: Running disk health check...".to_string());
    let chkdsk_result = usb_run_chkdsk(device_path.clone(), true).await;
    match chkdsk_result {
        Ok(result) => {
            details.extend(result.details);
            if !result.success {
                success = false;
            }
        }
        Err(e) => {
            details.push(format!("Error running chkdsk: {}", e));
            success = false;
        }
    }

    // Step 2: Check file system integrity
    details.push("Step 2: Checking file system integrity...".to_string());
    let drive_letter = device_path.chars().next().unwrap_or('C').to_uppercase().to_string();
    let mut cmd = AsyncCommand::new("fsutil");
    cmd.arg("dirty");
    cmd.arg("query");
    cmd.arg(format!("{}:", drive_letter));

    if let Ok(output) = cmd.output().await {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if !line.trim().is_empty() {
                details.push(line.to_string());
            }
        }
    }

    // Step 3: Optimize drive
    details.push("Step 3: Optimizing drive...".to_string());
    let mut cmd = AsyncCommand::new("defrag");
    cmd.arg(format!("{}:", drive_letter));
    cmd.arg("/O");

    if let Ok(output) = cmd.output().await {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if !line.trim().is_empty() {
                details.push(line.to_string());
            }
        }
    }

    Ok(UsbRepairResult {
        success,
        message: if success {
            "USB device repair completed successfully".to_string()
        } else {
            "USB device repair completed with some errors".to_string()
        },
        details,
    })
}

#[tauri::command]
pub async fn usb_run_chkdsk(device_path: String, fix_errors: bool) -> Result<UsbRepairResult, String> {
    let drive_letter = device_path
        .chars()
        .next()
        .ok_or_else(|| "Invalid device path".to_string())?
        .to_uppercase()
        .to_string();

    let mut cmd = AsyncCommand::new("chkdsk");
    cmd.arg(format!("{}:", drive_letter));

    if fix_errors {
        cmd.arg("/f");
    }

    cmd.arg("/r");
    cmd.arg("/x");
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().await.map_err(|e| format!("Failed to run chkdsk: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let success = output.status.success();
    let mut details = Vec::new();

    for line in stdout.lines() {
        if !line.trim().is_empty() {
            details.push(line.to_string());
        }
    }

    for line in stderr.lines() {
        if !line.trim().is_empty() {
            details.push(format!("ERROR: {}", line));
        }
    }

    Ok(UsbRepairResult {
        success,
        message: if success {
            format!("chkdsk completed successfully on drive {}", drive_letter)
        } else {
            format!("chkdsk encountered errors on drive {}", drive_letter)
        },
        details,
    })
}

#[tauri::command]
pub async fn usb_scan_files(device_path: String) -> Result<UsbDeviceStats, String> {
    use std::path::Path;
    use tokio::fs;

    let path = Path::new(&device_path);

    if !path.exists() {
        return Err(format!("Path does not exist: {}", device_path));
    }

    let mut total_files = 0u64;
    let mut total_dirs = 0u64;
    let mut total_size = 0u64;
    let mut largest_file = String::new();
    let mut largest_file_size = 0u64;
    let mut file_types: HashMap<String, u64> = HashMap::new();

    let mut dirs_to_scan = vec![path.to_path_buf()];

    while let Some(current_dir) = dirs_to_scan.pop() {
        let mut entries = match fs::read_dir(&current_dir).await {
            Ok(e) => e,
            Err(_) => continue,
        };

        while let Ok(Some(entry)) = entries.next_entry().await {
            let entry_path = entry.path();
            let metadata = match entry.metadata().await {
                Ok(m) => m,
                Err(_) => continue,
            };

            if metadata.is_dir() {
                total_dirs += 1;
                dirs_to_scan.push(entry_path);
            } else if metadata.is_file() {
                total_files += 1;
                let file_size = metadata.len();
                total_size += file_size;

                if file_size > largest_file_size {
                    largest_file_size = file_size;
                    largest_file = entry_path.to_string_lossy().to_string();
                }

                if let Some(ext) = entry_path.extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    *file_types.entry(ext_str).or_insert(0) += 1;
                } else {
                    *file_types.entry("no_extension".to_string()).or_insert(0) += 1;
                }
            }
        }
    }

    Ok(UsbDeviceStats {
        device_path,
        total_files,
        total_dirs,
        total_size,
        largest_file,
        largest_file_size,
        file_types,
        last_scan: chrono::Utc::now().to_rfc3339(),
    })
}

#[tauri::command]
pub async fn usb_eject_device(device_path: String) -> Result<UsbRepairResult, String> {
    let drive_letter = device_path
        .chars()
        .next()
        .ok_or_else(|| "Invalid device path".to_string())?
        .to_uppercase()
        .to_string();

    let mut cmd = AsyncCommand::new("powershell");
    cmd.arg("-Command");
    cmd.arg(format!(
        "(New-Object -comObject Shell.Application).Namespace(17).ParseName('{}:').InvokeVerb('Eject')",
        drive_letter
    ));

    let output = cmd.output().await.map_err(|e| format!("Failed to eject device: {}", e))?;

    Ok(UsbRepairResult {
        success: output.status.success(),
        message: format!("Eject operation completed for drive {}", drive_letter),
        details: vec![String::from_utf8_lossy(&output.stdout).to_string()],
    })
}

#[tauri::command]
pub async fn usb_get_system_info() -> Result<serde_json::Value, String> {
    use sysinfo::{System, Disks};

    let mut system = System::new_all();
    system.refresh_all();

    let disks_info = Disks::new_with_refreshed_list();
    let disks: Vec<serde_json::Value> = disks_info.list().iter().map(|disk| {
        serde_json::json!({
            "name": disk.name().to_string_lossy(),
            "mount_point": disk.mount_point().to_string_lossy(),
            "total_space": disk.total_space(),
            "available_space": disk.available_space(),
            "file_system": disk.file_system().to_string_lossy(),
            "is_removable": disk.is_removable(),
        })
    }).collect();

    Ok(serde_json::json!({
        "disks": disks,
        "total_memory": system.total_memory(),
        "used_memory": system.used_memory(),
        "cpu_count": system.cpus().len(),
    }))
}
