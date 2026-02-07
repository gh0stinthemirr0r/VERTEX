//! GhostSNMP - SNMP Commands
//!
//! Real SNMPv2c operations via the `snmp` crate:
//! - SNMP GET / WALK operations
//! - Interface statistics polling (IF-MIB)
//! - System information retrieval

use chrono::Utc;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use tracing::info;

use super::types::*;

// ============================================================================
// OID / VALUE HELPERS
// ============================================================================

/// Parse a dotted OID string like `".1.3.6.1.2.1.1.1.0"` into `Vec<u32>`.
pub fn parse_oid(oid: &str) -> Result<Vec<u32>, String> {
    let trimmed = oid.trim().trim_start_matches('.');
    if trimmed.is_empty() {
        return Err(format!("Empty OID: '{}'", oid));
    }
    trimmed
        .split('.')
        .map(|part| {
            part.parse::<u32>()
                .map_err(|e| format!("Invalid OID component '{}' in '{}': {}", part, oid, e))
        })
        .collect()
}

/// Format a slice of OID arcs into standard leading-dot notation.
pub fn format_oid(arcs: &[u32]) -> String {
    let mut s = String::new();
    for arc in arcs {
        s.push('.');
        s.push_str(&arc.to_string());
    }
    s
}

/// Convert `snmp::Value` into our typed `SnmpValue`.
fn convert_snmp_value(val: snmp::Value<'_>) -> SnmpValue {
    match val {
        snmp::Value::Boolean(b) => SnmpValue::Integer(if b { 1 } else { 0 }),
        snmp::Value::Null => SnmpValue::Null,
        snmp::Value::Integer(i) => SnmpValue::Integer(i),
        snmp::Value::OctetString(bytes) => match std::str::from_utf8(bytes) {
            Ok(s) if s.chars().all(|c| !c.is_control() || c == '\n' || c == '\r' || c == '\t') => {
                SnmpValue::String(s.to_string())
            }
            _ => SnmpValue::OctetString(bytes.to_vec()),
        },
        snmp::Value::ObjectIdentifier(oid) => {
            let mut buf = [0u32; 128];
            match oid.read_name(&mut buf) {
                Ok(arcs) => SnmpValue::ObjectId(format_oid(arcs)),
                Err(_) => SnmpValue::ObjectId(String::new()),
            }
        }
        snmp::Value::IpAddress(octets) => {
            SnmpValue::IpAddress(format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3]))
        }
        snmp::Value::Counter32(c) => SnmpValue::Counter32(c),
        snmp::Value::Unsigned32(g) => SnmpValue::Gauge32(g),
        snmp::Value::Timeticks(t) => SnmpValue::TimeTicks(t),
        snmp::Value::Counter64(c) => SnmpValue::Counter64(c),
        snmp::Value::Opaque(b) => SnmpValue::OctetString(b.to_vec()),
        _ => SnmpValue::Null,
    }
}

fn status_from_i64(v: i64) -> InterfaceStatus {
    match v {
        1 => InterfaceStatus::Up,
        2 => InterfaceStatus::Down,
        3 => InterfaceStatus::Testing,
        5 => InterfaceStatus::Dormant,
        6 => InterfaceStatus::NotPresent,
        7 => InterfaceStatus::LowerLayerDown,
        _ => InterfaceStatus::Unknown,
    }
}

fn format_mac(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<Vec<_>>()
        .join(":")
}

fn format_snmp_err(e: snmp::SnmpError) -> String {
    format!("SNMP error: {:?}", e)
}

fn target_addr(target: &SnmpTarget) -> String {
    if target.address.contains(':') && !target.address.starts_with('[') {
        format!("[{}]:{}", target.address, target.port)
    } else {
        format!("{}:{}", target.address, target.port)
    }
}

// ============================================================================
// SNMP GET COMMANDS
// ============================================================================

/// SNMP GET operation (v2c over UDP)
#[tauri::command]
pub async fn ghostsnmp_get(
    target: SnmpTarget,
    oids: Vec<String>,
) -> Result<SnmpQueryResult, String> {
    info!("GhostSNMP GET: {} {:?}", target.address, oids);

    let start = Instant::now();
    let addr = target_addr(&target);
    let community = target.community.as_bytes().to_vec();
    let timeout = Duration::from_millis(target.timeout_ms.max(200));
    let target_display = target.address.clone();

    let (bindings, error) = tokio::task::spawn_blocking(move || -> (Vec<SnmpVarBind>, Option<String>) {
        let mut sess = match snmp::SyncSession::new(&addr, &community, Some(timeout), 1) {
            Ok(s) => s,
            Err(e) => return (Vec::new(), Some(format!("Failed to open SNMP session to {}: {}", addr, e))),
        };

        let mut results = Vec::with_capacity(oids.len());
        let mut first_error = None;

        for oid_str in oids {
            let parsed = match parse_oid(&oid_str) {
                Ok(o) => o,
                Err(e) => {
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                    continue;
                }
            };

            match sess.get(&parsed) {
                Ok(mut resp) => {
                    let mut got_one = false;
                    for (resp_oid, val) in &mut resp.varbinds {
                        got_one = true;
                        let mut buf = [0u32; 128];
                        let formatted_oid = resp_oid
                            .read_name(&mut buf)
                            .map(format_oid)
                            .unwrap_or_else(|_| oid_str.clone());
                        results.push(SnmpVarBind {
                            name: resolve_oid_name(&formatted_oid),
                            oid: formatted_oid,
                            value: convert_snmp_value(val),
                            description: None,
                        });
                    }
                    if !got_one && resp.error_status != 0 && first_error.is_none() {
                        first_error = Some(format!("SNMP error status {}", resp.error_status));
                    }
                }
                Err(e) => {
                    if first_error.is_none() {
                        first_error = Some(format_snmp_err(e));
                    }
                }
            }
        }

        (results, first_error)
    })
    .await
    .map_err(|e| format!("SNMP task failed: {}", e))?;

    let request_time = start.elapsed().as_secs_f64() * 1000.0;

    Ok(SnmpQueryResult {
        target: target_display,
        bindings,
        request_time_ms: request_time,
        error,
        timestamp: Utc::now(),
    })
}

/// SNMP WALK operation (iterative GETNEXT bounded by `max_objects`)
#[tauri::command]
pub async fn ghostsnmp_walk(
    target: SnmpTarget,
    root_oid: String,
    max_objects: Option<usize>,
) -> Result<Vec<SnmpVarBind>, String> {
    info!("GhostSNMP WALK: {} {}", target.address, root_oid);

    let root = parse_oid(&root_oid)?;
    let addr = target_addr(&target);
    let community = target.community.as_bytes().to_vec();
    let timeout = Duration::from_millis(target.timeout_ms.max(200));
    let limit = max_objects.unwrap_or(256).max(1);

    tokio::task::spawn_blocking(move || -> Result<Vec<SnmpVarBind>, String> {
        let mut sess = snmp::SyncSession::new(&addr, &community, Some(timeout), 1)
            .map_err(|e| format!("Failed to open SNMP session to {}: {}", addr, e))?;

        let mut results = Vec::new();
        let mut current = root.clone();

        for _ in 0..limit {
            let resp = match sess.getnext(&current) {
                Ok(r) => r,
                Err(e) => {
                    if results.is_empty() {
                        return Err(format_snmp_err(e));
                    }
                    break;
                }
            };

            let mut varbinds = resp.varbinds;
            let Some((next_oid, val)) = varbinds.next() else {
                break;
            };

            let mut buf = [0u32; 128];
            let Ok(arcs) = next_oid.read_name(&mut buf) else {
                break;
            };

            // Stop when we leave the requested subtree or stop advancing.
            if arcs.len() < root.len() || &arcs[..root.len()] != root.as_slice() || arcs == current.as_slice() {
                break;
            }

            let formatted_oid = format_oid(arcs);
            results.push(SnmpVarBind {
                name: resolve_oid_name(&formatted_oid),
                oid: formatted_oid,
                value: convert_snmp_value(val),
                description: None,
            });
            current = arcs.to_vec();
        }

        Ok(results)
    })
    .await
    .map_err(|e| format!("SNMP walk task failed: {}", e))?
}

/// Get SNMP system information
#[tauri::command]
pub async fn ghostsnmp_system_info(target: SnmpTarget) -> Result<SnmpQueryResult, String> {
    info!("GhostSNMP system info: {}", target.address);

    let system_oids = vec![
        ".1.3.6.1.2.1.1.1.0".to_string(), // sysDescr
        ".1.3.6.1.2.1.1.2.0".to_string(), // sysObjectID
        ".1.3.6.1.2.1.1.3.0".to_string(), // sysUpTime
        ".1.3.6.1.2.1.1.4.0".to_string(), // sysContact
        ".1.3.6.1.2.1.1.5.0".to_string(), // sysName
        ".1.3.6.1.2.1.1.6.0".to_string(), // sysLocation
    ];

    ghostsnmp_get(target, system_oids).await
}

/// Poll interface statistics from IF-MIB (`.1.3.6.1.2.1.2.2.1`).
#[tauri::command]
pub async fn ghostsnmp_poll_interfaces(target: SnmpTarget) -> Result<Vec<InterfaceStats>, String> {
    info!("GhostSNMP poll interfaces: {}", target.address);

    let bindings = ghostsnmp_walk(target, ".1.3.6.1.2.1.2.2.1".to_string(), Some(1024)).await?;
    let mut by_index: BTreeMap<u32, InterfaceStats> = BTreeMap::new();
    let now = Utc::now();

    for vb in bindings {
        let Ok(arcs) = parse_oid(&vb.oid) else {
            continue;
        };
        // .1.3.6.1.2.1.2.2.1.<col>.<ifIndex>
        if arcs.len() < 11 {
            continue;
        }
        let col = arcs[9];
        let if_index = arcs[10];

        let entry = by_index.entry(if_index).or_insert_with(|| InterfaceStats {
            index: if_index,
            name: format!("if{}", if_index),
            description: String::new(),
            if_type: 0,
            mtu: 0,
            speed: 0,
            phys_address: String::new(),
            admin_status: InterfaceStatus::Unknown,
            oper_status: InterfaceStatus::Unknown,
            in_octets: 0,
            in_errors: 0,
            out_octets: 0,
            out_errors: 0,
            polled_at: now,
        });

        match col {
            2 => {
                let s = vb.value.as_string();
                entry.name = s.clone();
                entry.description = s;
            }
            3 => {
                if let SnmpValue::Integer(i) = vb.value {
                    entry.if_type = i.max(0) as u32;
                }
            }
            4 => {
                if let SnmpValue::Integer(i) = vb.value {
                    entry.mtu = i.max(0) as u32;
                }
            }
            5 => match vb.value {
                SnmpValue::Gauge32(g) => entry.speed = g as u64,
                SnmpValue::Counter32(c) => entry.speed = c as u64,
                SnmpValue::Integer(i) => entry.speed = i.max(0) as u64,
                _ => {}
            },
            6 => match vb.value {
                SnmpValue::OctetString(ref b) => entry.phys_address = format_mac(b),
                SnmpValue::String(ref s) => entry.phys_address = format_mac(s.as_bytes()),
                _ => {}
            },
            7 => {
                if let SnmpValue::Integer(i) = vb.value {
                    entry.admin_status = status_from_i64(i);
                }
            }
            8 => {
                if let SnmpValue::Integer(i) = vb.value {
                    entry.oper_status = status_from_i64(i);
                }
            }
            10 => match vb.value {
                SnmpValue::Counter32(c) => entry.in_octets = c as u64,
                SnmpValue::Counter64(c) => entry.in_octets = c,
                _ => {}
            },
            14 => match vb.value {
                SnmpValue::Counter32(c) => entry.in_errors = c as u64,
                SnmpValue::Counter64(c) => entry.in_errors = c,
                _ => {}
            },
            16 => match vb.value {
                SnmpValue::Counter32(c) => entry.out_octets = c as u64,
                SnmpValue::Counter64(c) => entry.out_octets = c,
                _ => {}
            },
            20 => match vb.value {
                SnmpValue::Counter32(c) => entry.out_errors = c as u64,
                SnmpValue::Counter64(c) => entry.out_errors = c,
                _ => {}
            },
            _ => {}
        }
    }

    Ok(by_index.into_values().collect())
}

// ============================================================================
// MIB BROWSER COMMANDS
// ============================================================================

/// Get MIB tree structure
#[tauri::command]
pub async fn ghostsnmp_get_mib_tree() -> MibTreeNode {
    MibTreeNode {
        oid: ".1.3.6.1.2.1".to_string(),
        name: "mib-2".to_string(),
        full_name: "iso.org.dod.internet.mgmt.mib-2".to_string(),
        children: vec![
            MibTreeNode {
                oid: ".1.3.6.1.2.1.1".to_string(),
                name: "system".to_string(),
                full_name: "mib-2.system".to_string(),
                children: vec![
                    create_scalar_node(".1.3.6.1.2.1.1.1", "sysDescr"),
                    create_scalar_node(".1.3.6.1.2.1.1.2", "sysObjectID"),
                    create_scalar_node(".1.3.6.1.2.1.1.3", "sysUpTime"),
                    create_scalar_node(".1.3.6.1.2.1.1.4", "sysContact"),
                    create_scalar_node(".1.3.6.1.2.1.1.5", "sysName"),
                    create_scalar_node(".1.3.6.1.2.1.1.6", "sysLocation"),
                ],
                is_table: false,
                is_scalar: false,
            },
            MibTreeNode {
                oid: ".1.3.6.1.2.1.2".to_string(),
                name: "interfaces".to_string(),
                full_name: "mib-2.interfaces".to_string(),
                children: vec![
                    create_scalar_node(".1.3.6.1.2.1.2.1", "ifNumber"),
                    MibTreeNode {
                        oid: ".1.3.6.1.2.1.2.2".to_string(),
                        name: "ifTable".to_string(),
                        full_name: "mib-2.interfaces.ifTable".to_string(),
                        children: vec![],
                        is_table: true,
                        is_scalar: false,
                    },
                ],
                is_table: false,
                is_scalar: false,
            },
        ],
        is_table: false,
        is_scalar: false,
    }
}

/// Get well-known OIDs
#[tauri::command]
pub async fn ghostsnmp_get_well_known_oids() -> Vec<(String, String)> {
    vec![
        ("sysDescr".to_string(), ".1.3.6.1.2.1.1.1.0".to_string()),
        ("sysObjectID".to_string(), ".1.3.6.1.2.1.1.2.0".to_string()),
        ("sysUpTime".to_string(), ".1.3.6.1.2.1.1.3.0".to_string()),
        ("sysContact".to_string(), ".1.3.6.1.2.1.1.4.0".to_string()),
        ("sysName".to_string(), ".1.3.6.1.2.1.1.5.0".to_string()),
        ("sysLocation".to_string(), ".1.3.6.1.2.1.1.6.0".to_string()),
        ("ifTable".to_string(), ".1.3.6.1.2.1.2.2".to_string()),
        ("ifNumber".to_string(), ".1.3.6.1.2.1.2.1.0".to_string()),
    ]
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

fn create_scalar_node(oid: &str, name: &str) -> MibTreeNode {
    MibTreeNode {
        oid: oid.to_string(),
        name: name.to_string(),
        full_name: format!("mib-2.system.{}", name),
        children: vec![],
        is_table: false,
        is_scalar: true,
    }
}

fn resolve_oid_name(oid: &str) -> Option<String> {
    let oid_names = [
        (".1.3.6.1.2.1.1.1", "sysDescr"),
        (".1.3.6.1.2.1.1.2", "sysObjectID"),
        (".1.3.6.1.2.1.1.3", "sysUpTime"),
        (".1.3.6.1.2.1.1.4", "sysContact"),
        (".1.3.6.1.2.1.1.5", "sysName"),
        (".1.3.6.1.2.1.1.6", "sysLocation"),
        (".1.3.6.1.2.1.2.1", "ifNumber"),
        (".1.3.6.1.2.1.2.2.1.1", "ifIndex"),
        (".1.3.6.1.2.1.2.2.1.2", "ifDescr"),
        (".1.3.6.1.2.1.2.2.1.3", "ifType"),
        (".1.3.6.1.2.1.2.2.1.4", "ifMtu"),
        (".1.3.6.1.2.1.2.2.1.5", "ifSpeed"),
        (".1.3.6.1.2.1.2.2.1.6", "ifPhysAddress"),
        (".1.3.6.1.2.1.2.2.1.7", "ifAdminStatus"),
        (".1.3.6.1.2.1.2.2.1.8", "ifOperStatus"),
        (".1.3.6.1.2.1.2.2.1.10", "ifInOctets"),
        (".1.3.6.1.2.1.2.2.1.14", "ifInErrors"),
        (".1.3.6.1.2.1.2.2.1.16", "ifOutOctets"),
        (".1.3.6.1.2.1.2.2.1.20", "ifOutErrors"),
        (".1.3.6.1.2.1.2.2", "ifTable"),
    ];

    let oid_clean = oid.trim_end_matches(".0");
    for (prefix, name) in oid_names.iter() {
        if oid_clean.starts_with(prefix) {
            return Some(name.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    fn ber_len(len: usize) -> Vec<u8> {
        if len < 0x80 {
            vec![len as u8]
        } else if len < 0x100 {
            vec![0x81, len as u8]
        } else {
            vec![0x82, (len >> 8) as u8, (len & 0xff) as u8]
        }
    }

    fn ber_tlv(tag: u8, value: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(1 + 3 + value.len());
        out.push(tag);
        out.extend_from_slice(&ber_len(value.len()));
        out.extend_from_slice(value);
        out
    }

    fn ber_int(v: i64) -> Vec<u8> {
        if v == 0 {
            return ber_tlv(0x02, &[0]);
        }
        let mut bytes = Vec::new();
        let mut n = v;
        loop {
            bytes.push((n & 0xff) as u8);
            n >>= 8;
            if (n == 0 && (bytes.last().unwrap() & 0x80) == 0)
                || (n == -1 && (bytes.last().unwrap() & 0x80) != 0)
            {
                break;
            }
        }
        bytes.reverse();
        ber_tlv(0x02, &bytes)
    }

    fn ber_oid(arcs: &[u32]) -> Vec<u8> {
        let mut body = Vec::new();
        body.push((arcs[0] * 40 + arcs[1]) as u8);
        for &arc in &arcs[2..] {
            if arc < 0x80 {
                body.push(arc as u8);
            } else {
                let mut tmp = vec![(arc & 0x7f) as u8];
                let mut v = arc >> 7;
                while v > 0 {
                    tmp.push(((v & 0x7f) as u8) | 0x80);
                    v >>= 7;
                }
                tmp.reverse();
                body.extend_from_slice(&tmp);
            }
        }
        ber_tlv(0x06, &body)
    }

    fn read_ber_tlv(data: &[u8], pos: usize) -> Option<(u8, &[u8], usize)> {
        let tag = *data.get(pos)?;
        let len_b = *data.get(pos + 1)?;
        let (len, hdr) = if len_b < 0x80 {
            (len_b as usize, 2)
        } else if len_b == 0x81 {
            (*data.get(pos + 2)? as usize, 3)
        } else if len_b == 0x82 {
            let l = ((*data.get(pos + 2)? as usize) << 8) | (*data.get(pos + 3)? as usize);
            (l, 4)
        } else {
            return None;
        };
        let start = pos + hdr;
        let end = start + len;
        Some((tag, data.get(start..end)?, end))
    }

    fn decode_ber_oid(body: &[u8]) -> Vec<u32> {
        let mut arcs = vec![(body[0] / 40) as u32, (body[0] % 40) as u32];
        let mut i = 1;
        while i < body.len() {
            let mut val = 0u32;
            loop {
                let b = body[i];
                i += 1;
                val = (val << 7) | ((b & 0x7f) as u32);
                if b & 0x80 == 0 || i >= body.len() {
                    break;
                }
            }
            arcs.push(val);
        }
        arcs
    }

    #[derive(Clone)]
    enum MockVal {
        Str(&'static [u8]),
        Int(i64),
        Counter(u32),
        Gauge(u32),
        Ticks(u32),
    }

    impl MockVal {
        fn encode(&self) -> Vec<u8> {
            match self {
                Self::Str(b) => ber_tlv(0x04, b),
                Self::Int(i) => ber_int(*i),
                Self::Counter(c) => {
                    let b = c.to_be_bytes();
                    ber_tlv(0x41, &b)
                }
                Self::Gauge(g) => {
                    let b = g.to_be_bytes();
                    ber_tlv(0x42, &b)
                }
                Self::Ticks(t) => {
                    let b = t.to_be_bytes();
                    ber_tlv(0x43, &b)
                }
            }
        }
    }

    fn spawn_mock_snmp_agent() -> (u16, std::thread::JoinHandle<()>) {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        socket.set_read_timeout(Some(Duration::from_millis(500))).unwrap();

        let mib: Vec<(Vec<u32>, MockVal)> = vec![
            (vec![1, 3, 6, 1, 2, 1, 1, 1, 0], MockVal::Str(b"PAN-OS PA-3220")),
            (vec![1, 3, 6, 1, 2, 1, 1, 2, 0], MockVal::Str(b"oid")),
            (vec![1, 3, 6, 1, 2, 1, 1, 3, 0], MockVal::Ticks(12345)),
            (vec![1, 3, 6, 1, 2, 1, 1, 4, 0], MockVal::Str(b"netops@example.com")),
            (vec![1, 3, 6, 1, 2, 1, 1, 5, 0], MockVal::Str(b"fw-core-01")),
            (vec![1, 3, 6, 1, 2, 1, 1, 6, 0], MockVal::Str(b"DC1")),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 2, 1], MockVal::Str(b"ethernet1/1")),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 5, 1], MockVal::Gauge(1_000_000_000)),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 7, 1], MockVal::Int(1)),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 8, 1], MockVal::Int(1)),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 10, 1], MockVal::Counter(4242)),
            (vec![1, 3, 6, 1, 2, 1, 2, 2, 1, 16, 1], MockVal::Counter(8484)),
        ];

        let handle = std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                let Ok((n, peer)) = socket.recv_from(&mut buf) else {
                    continue;
                };
                let pkt = &buf[..n];
                let Some((_, msg, _)) = read_ber_tlv(pkt, 0) else { continue };
                let Some((_, _ver, p)) = read_ber_tlv(msg, 0) else { continue };
                let Some((_, comm, p)) = read_ber_tlv(msg, p) else { continue };
                let Some((pdu_tag, pdu, _)) = read_ber_tlv(msg, p) else { continue };
                let Some((_, req_id_b, p)) = read_ber_tlv(pdu, 0) else { continue };
                let Some((_, _err_s, p)) = read_ber_tlv(pdu, p) else { continue };
                let Some((_, _err_i, p)) = read_ber_tlv(pdu, p) else { continue };
                let Some((_, vbl, _)) = read_ber_tlv(pdu, p) else { continue };
                let Some((_, vb, _)) = read_ber_tlv(vbl, 0) else { continue };
                let Some((_, oid_b, _)) = read_ber_tlv(vb, 0) else { continue };

                let req_oid = decode_ber_oid(oid_b);
                let found = if pdu_tag == 0xA0 {
                    mib.iter().find(|(k, _)| *k == req_oid)
                } else {
                    mib.iter().find(|(k, _)| *k > req_oid)
                };

                let (resp_oid, resp_val) = match found {
                    Some((k, v)) => (k.clone(), v.encode()),
                    None => (vec![1, 3, 6, 1, 9, 9], ber_tlv(0x05, &[])),
                };

                let mut vb_body = ber_oid(&resp_oid);
                vb_body.extend_from_slice(&resp_val);
                let vbl_enc = ber_tlv(0x30, &ber_tlv(0x30, &vb_body));

                let mut pdu_body = ber_tlv(0x02, req_id_b);
                pdu_body.extend_from_slice(&ber_int(0));
                pdu_body.extend_from_slice(&ber_int(0));
                pdu_body.extend_from_slice(&vbl_enc);

                let mut msg_body = ber_int(1); // SNMPv2c
                msg_body.extend_from_slice(&ber_tlv(0x04, comm));
                msg_body.extend_from_slice(&ber_tlv(0xA2, &pdu_body));
                let resp = ber_tlv(0x30, &msg_body);
                let _ = socket.send_to(&resp, peer);
            }
        });

        (port, handle)
    }

    #[test]
    fn test_parse_and_format_oid() {
        let parsed = parse_oid(".1.3.6.1.2.1.1.1.0").unwrap();
        assert_eq!(parsed, vec![1, 3, 6, 1, 2, 1, 1, 1, 0]);
        assert_eq!(format_oid(&parsed), ".1.3.6.1.2.1.1.1.0");
        assert!(parse_oid("").is_err());
        assert!(parse_oid(".1.abc.3").is_err());
    }

    #[tokio::test]
    async fn test_ghostsnmp_real_udp_get_walk_and_interfaces() {
        let (port, _agent) = spawn_mock_snmp_agent();
        let target = SnmpTarget {
            address: "127.0.0.1".to_string(),
            port,
            version: SnmpVersion::V2c,
            community: "public".to_string(),
            timeout_ms: 1000,
            retries: 1,
        };

        // GET sysDescr & sysName
        let res = ghostsnmp_get(
            target.clone(),
            vec![".1.3.6.1.2.1.1.1.0".into(), ".1.3.6.1.2.1.1.5.0".into()],
        )
        .await
        .unwrap();
        assert!(res.error.is_none(), "unexpected error: {:?}", res.error);
        assert_eq!(res.bindings.len(), 2);
        assert_eq!(res.bindings[0].value.as_string(), "PAN-OS PA-3220");
        assert_eq!(res.bindings[0].name.as_deref(), Some("sysDescr"));
        assert_eq!(res.bindings[1].value.as_string(), "fw-core-01");

        // system_info
        let sys = ghostsnmp_system_info(target.clone()).await.unwrap();
        assert_eq!(sys.bindings.len(), 6);

        // WALK system subtree
        let walked = ghostsnmp_walk(target.clone(), ".1.3.6.1.2.1.1".into(), Some(20))
            .await
            .unwrap();
        assert_eq!(walked.len(), 6);

        // poll_interfaces
        let ifaces = ghostsnmp_poll_interfaces(target).await.unwrap();
        assert_eq!(ifaces.len(), 1);
        assert_eq!(ifaces[0].name, "ethernet1/1");
        assert_eq!(ifaces[0].oper_status, InterfaceStatus::Up);
        assert_eq!(ifaces[0].in_octets, 4242);
        assert_eq!(ifaces[0].out_octets, 8484);
    }
}
