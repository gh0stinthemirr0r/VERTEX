//! GhostCalc - Network Calculator Commands
//!
//! Tauri commands for network calculations:
//! - Subnet calculator
//! - VLSM calculator
//! - Supernet aggregation
//! - MAC address utilities
//! - Bandwidth conversion
//! - TCP window calculation

use std::net::Ipv4Addr;
use tracing::info;

use super::types::*;

// ============================================================================
// SUBNET CALCULATOR
// ============================================================================

/// Calculate subnet information
#[tauri::command]
pub async fn ghostcalc_subnet(
    network: String,
) -> Result<SubnetInfo, String> {
    info!("GhostCalc subnet: {}", network);

    // Parse CIDR notation (e.g., "192.168.1.0/24")
    let parts: Vec<&str> = network.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid CIDR notation. Use format: IP/prefix (e.g., 192.168.1.0/24)".to_string());
    }

    let ip: Ipv4Addr = parts[0].parse()
        .map_err(|_| "Invalid IP address")?;
    let prefix: u8 = parts[1].parse()
        .map_err(|_| "Invalid prefix length")?;

    if prefix > 32 {
        return Err("Prefix length must be 0-32".to_string());
    }

    // Calculate network mask
    let mask = if prefix == 0 { 0u32 } else { !0u32 << (32 - prefix) };
    let wildcard = !mask;

    let ip_u32 = u32::from(ip);
    let network_addr = ip_u32 & mask;
    let broadcast_addr = network_addr | wildcard;

    // Calculate hosts
    let total_hosts = if prefix == 32 { 1 } else { 2u64.pow((32 - prefix) as u32) };
    let usable_hosts = if prefix >= 31 { total_hosts } else { total_hosts.saturating_sub(2) };

    // First and last usable hosts
    let first_host = if prefix >= 31 { network_addr } else { network_addr + 1 };
    let last_host = if prefix >= 31 { broadcast_addr } else { broadcast_addr - 1 };

    // Determine network class
    let first_octet = (ip_u32 >> 24) as u8;
    let network_class = match first_octet {
        0..=127 => "Class A",
        128..=191 => "Class B",
        192..=223 => "Class C",
        224..=239 => "Class D (Multicast)",
        240..=255 => "Class E (Reserved)",
    };

    // Check if private
    let is_private = is_private_ip(ip_u32);

    // Format netmask in binary
    let binary_netmask = format!(
        "{:08b}.{:08b}.{:08b}.{:08b}",
        (mask >> 24) as u8,
        (mask >> 16) as u8,
        (mask >> 8) as u8,
        mask as u8
    );

    // Format netmask in hex
    let hex_netmask = format!("{:08X}", mask);

    Ok(SubnetInfo {
        network: Ipv4Addr::from(network_addr).to_string(),
        broadcast: Ipv4Addr::from(broadcast_addr).to_string(),
        first_host: Ipv4Addr::from(first_host).to_string(),
        last_host: Ipv4Addr::from(last_host).to_string(),
        netmask: Ipv4Addr::from(mask).to_string(),
        wildcard: Ipv4Addr::from(wildcard).to_string(),
        prefix_length: prefix,
        total_hosts,
        usable_hosts,
        network_class: network_class.to_string(),
        is_private,
        binary_netmask,
        hex_netmask,
    })
}

/// Calculate VLSM subnets
#[tauri::command]
pub async fn ghostcalc_vlsm(
    base_network: String,
    requirements: Vec<(String, u32)>,
) -> Result<VlsmResult, String> {
    info!("GhostCalc VLSM: {} with {} requirements", base_network, requirements.len());

    // Parse base network
    let parts: Vec<&str> = base_network.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid CIDR notation".to_string());
    }

    let base_ip: Ipv4Addr = parts[0].parse()
        .map_err(|_| "Invalid IP address")?;
    let base_prefix: u8 = parts[1].parse()
        .map_err(|_| "Invalid prefix length")?;

    let base_ip_u32 = u32::from(base_ip);
    let total_addresses = 2u64.pow((32 - base_prefix) as u32);

    // Sort requirements by size (largest first)
    let mut sorted_reqs: Vec<_> = requirements.into_iter().collect();
    sorted_reqs.sort_by(|a, b| b.1.cmp(&a.1));

    let mut current_ip = base_ip_u32;
    let mut subnets = Vec::new();
    let mut used_addresses = 0u64;

    for (name, required_hosts) in sorted_reqs {
        // Calculate needed prefix for this subnet
        let needed_addresses = required_hosts + 2; // +2 for network and broadcast
        let prefix = calculate_prefix_for_hosts(needed_addresses);
        let subnet_size = 2u32.pow((32 - prefix) as u32);

        // Align to subnet boundary
        let aligned_ip = (current_ip + subnet_size - 1) & !(subnet_size - 1);

        // Check if we have space
        if (aligned_ip as u64 - base_ip_u32 as u64) + subnet_size as u64 > total_addresses {
            return Err(format!("Not enough space for subnet '{}' ({} hosts)", name, required_hosts));
        }

        let mask = !0u32 << (32 - prefix);
        let broadcast = aligned_ip | !mask;

        subnets.push(VlsmSubnet {
            name,
            required_hosts,
            allocated_hosts: subnet_size - 2,
            network: Ipv4Addr::from(aligned_ip).to_string(),
            broadcast: Ipv4Addr::from(broadcast).to_string(),
            first_host: Ipv4Addr::from(aligned_ip + 1).to_string(),
            last_host: Ipv4Addr::from(broadcast - 1).to_string(),
            prefix_length: prefix,
            netmask: Ipv4Addr::from(mask).to_string(),
        });

        current_ip = broadcast + 1;
        used_addresses += subnet_size as u64;
    }

    let wasted_addresses = subnets.iter()
        .map(|s| s.allocated_hosts - s.required_hosts)
        .sum::<u32>() as u64;

    let efficiency = if used_addresses > 0 {
        ((used_addresses - wasted_addresses) as f64 / used_addresses as f64) * 100.0
    } else {
        0.0
    };

    Ok(VlsmResult {
        base_network,
        subnets,
        total_addresses,
        used_addresses,
        wasted_addresses,
        efficiency_percent: efficiency,
    })
}

/// Check if networks can be aggregated into a supernet
#[tauri::command]
pub async fn ghostcalc_supernet(
    networks: Vec<String>,
) -> Result<SupernetResult, String> {
    info!("GhostCalc supernet: {:?}", networks);

    if networks.is_empty() {
        return Err("No networks provided".to_string());
    }

    // Parse all networks
    let mut parsed: Vec<(u32, u8)> = Vec::new();
    for net in &networks {
        let parts: Vec<&str> = net.split('/').collect();
        if parts.len() != 2 {
            return Err(format!("Invalid CIDR: {}", net));
        }
        let ip: Ipv4Addr = parts[0].parse()
            .map_err(|_| format!("Invalid IP in {}", net))?;
        let prefix: u8 = parts[1].parse()
            .map_err(|_| format!("Invalid prefix in {}", net))?;
        parsed.push((u32::from(ip), prefix));
    }

    // Sort by IP
    parsed.sort_by_key(|&(ip, _)| ip);

    // Find common prefix
    let first_ip = parsed[0].0;
    let last_ip = parsed.last().unwrap().0;

    // Calculate the minimum prefix that covers all networks
    let diff = first_ip ^ last_ip;
    let supernet_prefix = if diff == 0 {
        parsed[0].1
    } else {
        32 - (32 - diff.leading_zeros()) as u8
    };

    // Get supernet address
    let mask = if supernet_prefix == 0 { 0u32 } else { !0u32 << (32 - supernet_prefix) };
    let supernet_addr = first_ip & mask;

    // Check if aggregation is possible
    let can_aggregate = supernet_prefix < parsed.iter().map(|(_, p)| *p).min().unwrap_or(32);

    let details = if can_aggregate {
        format!("{} networks can be aggregated into /{}", networks.len(), supernet_prefix)
    } else {
        "Networks cannot be efficiently aggregated".to_string()
    };

    Ok(SupernetResult {
        networks,
        supernet: format!("{}/{}", Ipv4Addr::from(supernet_addr), supernet_prefix),
        supernet_prefix,
        can_aggregate,
        aggregation_details: details,
    })
}

// ============================================================================
// MAC ADDRESS UTILITIES
// ============================================================================

/// Parse and analyze MAC address
#[tauri::command]
pub async fn ghostcalc_mac_info(
    address: String,
) -> Result<MacInfo, String> {
    info!("GhostCalc MAC info: {}", address);

    // Normalize MAC address
    let clean: String = address.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();

    if clean.len() != 12 {
        return Err("Invalid MAC address length".to_string());
    }

    // Parse bytes
    let bytes: Vec<u8> = (0..6)
        .map(|i| u8::from_str_radix(&clean[i*2..i*2+2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Invalid hex in MAC address")?;

    // Format normalized
    let normalized = bytes.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(":");

    // OUI (first 3 bytes)
    let oui = format!("{:02X}:{:02X}:{:02X}", bytes[0], bytes[1], bytes[2]);

    // Check unicast/multicast (LSB of first byte)
    let is_unicast = (bytes[0] & 0x01) == 0;

    // Check local/universal (second LSB of first byte)
    let is_local = (bytes[0] & 0x02) != 0;

    // Binary representation
    let binary = bytes.iter()
        .map(|b| format!("{:08b}", b))
        .collect::<Vec<_>>()
        .join(" ");

    // Vendor lookup (simplified - would use OUI database in production)
    let vendor = lookup_vendor(&oui);

    Ok(MacInfo {
        address,
        normalized,
        vendor,
        oui,
        is_unicast,
        is_local,
        binary,
    })
}

// ============================================================================
// BANDWIDTH CONVERSION
// ============================================================================

/// Convert bandwidth between units
#[tauri::command]
pub async fn ghostcalc_bandwidth(
    value: f64,
    unit: String,
) -> Result<BandwidthConversion, String> {
    info!("GhostCalc bandwidth: {} {}", value, unit);

    // Convert to bits per second first
    let bps = match unit.to_lowercase().as_str() {
        "bps" | "bits" => value,
        "kbps" | "kilobits" => value * 1000.0,
        "mbps" | "megabits" => value * 1_000_000.0,
        "gbps" | "gigabits" => value * 1_000_000_000.0,
        "bytes" | "bps_bytes" => value * 8.0,
        "kbytes" | "kb" => value * 8.0 * 1024.0,
        "mbytes" | "mb" => value * 8.0 * 1024.0 * 1024.0,
        "gbytes" | "gb" => value * 8.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return Err(format!("Unknown unit: {}", unit)),
    };

    Ok(BandwidthConversion {
        bits_per_second: bps,
        bytes_per_second: bps / 8.0,
        kilobits_per_second: bps / 1000.0,
        kilobytes_per_second: bps / 8.0 / 1024.0,
        megabits_per_second: bps / 1_000_000.0,
        megabytes_per_second: bps / 8.0 / 1024.0 / 1024.0,
        gigabits_per_second: bps / 1_000_000_000.0,
        gigabytes_per_second: bps / 8.0 / 1024.0 / 1024.0 / 1024.0,
    })
}

/// Calculate TCP bandwidth-delay product
#[tauri::command]
pub async fn ghostcalc_tcp_bdp(
    bandwidth_mbps: f64,
    rtt_ms: f64,
) -> Result<TcpCalculation, String> {
    info!("GhostCalc TCP BDP: {} Mbps, {} ms RTT", bandwidth_mbps, rtt_ms);

    // Bandwidth-Delay Product calculation
    // BDP (bits) = Bandwidth (bps) × RTT (seconds)
    let bandwidth_bps = bandwidth_mbps * 1_000_000.0;
    let rtt_seconds = rtt_ms / 1000.0;

    let bdp_bits = bandwidth_bps * rtt_seconds;
    let bdp_bytes = (bdp_bits / 8.0) as u64;

    // Recommended window size (typically 2x BDP for full duplex)
    let recommended_window = bdp_bytes * 2;

    // Maximum theoretical throughput with given window size
    let max_throughput_bps = (recommended_window as f64 * 8.0) / rtt_seconds;
    let max_throughput_mbps = max_throughput_bps / 1_000_000.0;

    Ok(TcpCalculation {
        bandwidth_mbps,
        rtt_ms,
        bdp_bytes,
        bdp_bits: bdp_bits as u64,
        recommended_window_size: recommended_window,
        max_throughput_mbps,
    })
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

fn is_private_ip(ip: u32) -> bool {
    let first_octet = (ip >> 24) as u8;
    let second_octet = (ip >> 16) as u8;

    // 10.0.0.0/8
    if first_octet == 10 {
        return true;
    }
    // 172.16.0.0/12
    if first_octet == 172 && (16..=31).contains(&second_octet) {
        return true;
    }
    // 192.168.0.0/16
    if first_octet == 192 && second_octet == 168 {
        return true;
    }
    // 127.0.0.0/8 (loopback)
    if first_octet == 127 {
        return true;
    }
    false
}

fn calculate_prefix_for_hosts(hosts: u32) -> u8 {
    // Find the smallest prefix that can accommodate the required hosts
    for prefix in (0..=32).rev() {
        let size = 2u32.pow((32 - prefix) as u32);
        if size >= hosts {
            return prefix;
        }
    }
    0
}

fn lookup_vendor(oui: &str) -> Option<String> {
    // Simplified vendor lookup - in production would use full OUI database
    let vendors = [
        ("00:00:5E", "IANA"),
        ("00:50:56", "VMware"),
        ("00:0C:29", "VMware"),
        ("00:1A:A0", "Dell"),
        ("00:14:22", "Dell"),
        ("00:1E:67", "Intel"),
        ("00:1F:3C", "Intel"),
        ("00:21:5A", "HP"),
        ("00:22:64", "HP"),
        ("00:23:AE", "Dell"),
        ("00:25:B5", "Cisco"),
        ("00:26:0B", "Cisco"),
        ("00:0A:B8", "Cisco"),
        ("00:17:88", "Philips"),
        ("00:1E:C9", "Dell"),
        ("00:15:5D", "Microsoft"),
        ("00:50:F2", "Microsoft"),
        ("08:00:27", "Oracle VirtualBox"),
        ("52:54:00", "QEMU"),
        ("AC:DE:48", "Private"),
        ("DC:A6:32", "Raspberry Pi"),
        ("B8:27:EB", "Raspberry Pi"),
        ("E4:5F:01", "Raspberry Pi"),
    ];

    for (prefix, vendor) in vendors {
        if oui.to_uppercase() == prefix.to_uppercase() {
            return Some(vendor.to_string());
        }
    }
    None
}
