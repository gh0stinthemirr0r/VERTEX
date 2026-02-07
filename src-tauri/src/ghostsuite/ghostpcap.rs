//! GhostPCAP — Pure-Rust Packet Capture Analysis
//!
//! Opens `.pcap` files (libpcap little-endian & big-endian, microsecond &
//! nanosecond precision), decodes Ethernet/Linux-SLL/Raw-IP, IPv4, IPv6, ARP,
//! TCP, UDP, and ICMP headers, and computes packets, hex dumps, 5-tuple flows,
//! endpoint statistics, protocol breakdowns, and 1-second IO graphs.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

/// Hard cap on packets kept in memory per capture to bound RAM usage.
const MAX_DECODED_PACKETS: usize = 100_000;
/// Hard cap on raw bytes stored per packet for hex inspection.
const MAX_RAW_BYTES_PER_PACKET: usize = 2048;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedPacket {
    pub index: usize,
    pub timestamp_ms: i64,
    pub timestamp_sec: f64,
    pub incl_len: u32,
    pub orig_len: u32,
    pub src_ip: String,
    pub dst_ip: String,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub protocol: String,
    pub info: String,
    #[serde(skip_serializing)]
    pub raw_bytes: Vec<u8>,
}

struct PcapSession {
    id: String,
    filename: String,
    file_path: String,
    file_size: u64,
    linktype: u32,
    packet_count: usize,
    opened_at: i64,
    packets: Vec<DecodedPacket>,
}

#[derive(Default)]
pub struct GhostPcapState {
    pub db: RwLock<Option<String>>,
    pub sessions: RwLock<Vec<PcapSession>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostpcap.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY, filename TEXT, file_path TEXT, file_size INTEGER,
            packet_count INTEGER, opened_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS coloring_rules (
            id TEXT PRIMARY KEY, name TEXT, expression TEXT, color TEXT, enabled INTEGER DEFAULT 1
        );",
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

// ── Pure-Rust libpcap decoder ──────────────────────────────────────────────

fn read_u16(bytes: &[u8], off: usize, le: bool) -> u16 {
    let b = [bytes[off], bytes[off + 1]];
    if le { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) }
}

fn read_u32(bytes: &[u8], off: usize, le: bool) -> u32 {
    let b = [bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]];
    if le { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
}

fn format_mac(b: &[u8]) -> String {
    format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", b[0], b[1], b[2], b[3], b[4], b[5])
}

fn decode_transport(
    proto_num: u8,
    payload: &[u8],
) -> (String, Option<u16>, Option<u16>, String) {
    match proto_num {
        6 if payload.len() >= 14 => {
            let sp = u16::from_be_bytes([payload[0], payload[1]]);
            let dp = u16::from_be_bytes([payload[2], payload[3]]);
            let flags = payload[13];
            let mut flag_names = Vec::new();
            if flags & 0x02 != 0 { flag_names.push("SYN"); }
            if flags & 0x10 != 0 { flag_names.push("ACK"); }
            if flags & 0x01 != 0 { flag_names.push("FIN"); }
            if flags & 0x04 != 0 { flag_names.push("RST"); }
            if flags & 0x08 != 0 { flag_names.push("PSH"); }
            let proto = if dp == 443 || sp == 443 {
                "TLS"
            } else if dp == 80 || sp == 80 {
                "HTTP"
            } else if dp == 22 || sp == 22 {
                "SSH"
            } else {
                "TCP"
            };
            let info = format!("{} → {} [{}]", sp, dp, flag_names.join(","));
            (proto.to_string(), Some(sp), Some(dp), info)
        }
        17 if payload.len() >= 8 => {
            let sp = u16::from_be_bytes([payload[0], payload[1]]);
            let dp = u16::from_be_bytes([payload[2], payload[3]]);
            let len = u16::from_be_bytes([payload[4], payload[5]]);
            let proto = if dp == 53 || sp == 53 {
                "DNS"
            } else if dp == 123 || sp == 123 {
                "NTP"
            } else if dp == 161 || sp == 161 || dp == 162 || sp == 162 {
                "SNMP"
            } else {
                "UDP"
            };
            let info = format!("{} → {} Len={}", sp, dp, len);
            (proto.to_string(), Some(sp), Some(dp), info)
        }
        1 => {
            let info = if payload.len() >= 2 {
                format!("Type={} Code={}", payload[0], payload[1])
            } else {
                "ICMP".to_string()
            };
            ("ICMP".to_string(), None, None, info)
        }
        58 => ("ICMPv6".to_string(), None, None, "ICMPv6".to_string()),
        other => (format!("IP-{}", other), None, None, format!("Protocol {}", other)),
    }
}

fn decode_frame(
    linktype: u32,
    frame: &[u8],
) -> (String, String, Option<u16>, Option<u16>, String, String) {
    let (ethertype, l3) = match linktype {
        // Ethernet (DLT_EN10MB)
        1 => {
            if frame.len() < 14 {
                return ("".into(), "".into(), None, None, "RAW".into(), "Truncated Ethernet".into());
            }
            let mut off = 12;
            let mut et = u16::from_be_bytes([frame[off], frame[off + 1]]);
            off += 2;
            // Skip 802.1Q VLAN tag(s)
            if (et == 0x8100 || et == 0x88a8) && frame.len() >= off + 4 {
                et = u16::from_be_bytes([frame[off + 2], frame[off + 3]]);
                off += 4;
            }
            (et, &frame[off..])
        }
        // Linux cooked capture (DLT_LINUX_SLL)
        113 if frame.len() >= 16 => {
            let et = u16::from_be_bytes([frame[14], frame[15]]);
            (et, &frame[16..])
        }
        // Raw IP (DLT_RAW)
        101 if !frame.is_empty() => {
            let ver = frame[0] >> 4;
            let et = if ver == 6 { 0x86dd } else { 0x0800 };
            (et, frame)
        }
        _ => {
            return ("".into(), "".into(), None, None, "RAW".into(), format!("Linktype {}", linktype));
        }
    };

    match ethertype {
        // IPv4
        0x0800 if l3.len() >= 20 => {
            let ihl = ((l3[0] & 0x0f) as usize) * 4;
            let proto_num = l3[9];
            let src = Ipv4Addr::new(l3[12], l3[13], l3[14], l3[15]).to_string();
            let dst = Ipv4Addr::new(l3[16], l3[17], l3[18], l3[19]).to_string();
            let l4 = if l3.len() > ihl && ihl >= 20 { &l3[ihl..] } else { &[] };
            let (proto, sp, dp, info) = decode_transport(proto_num, l4);
            (src, dst, sp, dp, proto, info)
        }
        // IPv6
        0x86dd if l3.len() >= 40 => {
            let next_hdr = l3[6];
            let mut src_b = [0u8; 16];
            let mut dst_b = [0u8; 16];
            src_b.copy_from_slice(&l3[8..24]);
            dst_b.copy_from_slice(&l3[24..40]);
            let src = Ipv6Addr::from(src_b).to_string();
            let dst = Ipv6Addr::from(dst_b).to_string();
            let (proto, sp, dp, info) = decode_transport(next_hdr, &l3[40..]);
            (src, dst, sp, dp, proto, info)
        }
        // ARP
        0x0806 if l3.len() >= 28 => {
            let op = u16::from_be_bytes([l3[6], l3[7]]);
            let spa = Ipv4Addr::new(l3[14], l3[15], l3[16], l3[17]).to_string();
            let tpa = Ipv4Addr::new(l3[24], l3[25], l3[26], l3[27]).to_string();
            let info = if op == 1 {
                format!("Who has {}? Tell {}", tpa, spa)
            } else {
                format!("{} is at {}", spa, format_mac(&l3[8..14]))
            };
            (spa, tpa, None, None, "ARP".to_string(), info)
        }
        _ => (
            "".into(),
            "".into(),
            None,
            None,
            format!("0x{:04x}", ethertype),
            format!("EtherType 0x{:04x}", ethertype),
        ),
    }
}

/// Parse a libpcap byte buffer into `(linktype, packets)`.
pub fn parse_pcap_bytes(bytes: &[u8]) -> Result<(u32, Vec<DecodedPacket>), String> {
    if bytes.len() < 24 {
        return Err("File is too small to be a valid libpcap capture".to_string());
    }

    let magic = &bytes[0..4];
    let (le, nanos) = match magic {
        [0xd4, 0xc3, 0xb2, 0xa1] => (true, false),
        [0xa1, 0xb2, 0xc3, 0xd4] => (false, false),
        [0x4d, 0x3c, 0xb2, 0xa1] => (true, true),
        [0xa1, 0xb2, 0x3c, 0x4d] => (false, true),
        _ => return Err("Unsupported capture format (expected libpcap magic header)".to_string()),
    };

    let linktype = read_u32(bytes, 20, le);
    let mut packets = Vec::new();
    let mut pos = 24usize;
    let mut index = 0usize;

    while pos + 16 <= bytes.len() && index < MAX_DECODED_PACKETS {
        let ts_sec = read_u32(bytes, pos, le);
        let ts_sub = read_u32(bytes, pos + 4, le);
        let incl_len = read_u32(bytes, pos + 8, le);
        let orig_len = read_u32(bytes, pos + 12, le);
        pos += 16;

        let end = pos.saturating_add(incl_len as usize);
        if end > bytes.len() {
            break;
        }
        let frame = &bytes[pos..end];
        pos = end;

        let frac = if nanos {
            ts_sub as f64 / 1_000_000_000.0
        } else {
            ts_sub as f64 / 1_000_000.0
        };
        let timestamp_sec = ts_sec as f64 + frac;
        let timestamp_ms = (timestamp_sec * 1000.0) as i64;

        let (src_ip, dst_ip, src_port, dst_port, protocol, info) = decode_frame(linktype, frame);
        let raw_cap = frame.len().min(MAX_RAW_BYTES_PER_PACKET);

        packets.push(DecodedPacket {
            index,
            timestamp_ms,
            timestamp_sec,
            incl_len,
            orig_len,
            src_ip,
            dst_ip,
            src_port,
            dst_port,
            protocol,
            info,
            raw_bytes: frame[..raw_cap].to_vec(),
        });
        index += 1;
    }

    Ok((linktype, packets))
}

fn format_hex_dump(data: &[u8]) -> String {
    let mut out = String::new();
    for (i, chunk) in data.chunks(16).enumerate() {
        out.push_str(&format!("{:04x}  ", i * 16));
        for j in 0..16 {
            if j < chunk.len() {
                out.push_str(&format!("{:02x} ", chunk[j]));
            } else {
                out.push_str("   ");
            }
            if j == 7 {
                out.push(' ');
            }
        }
        out.push(' ');
        for &b in chunk {
            let c = if (0x20..=0x7e).contains(&b) { b as char } else { '.' };
            out.push(c);
        }
        out.push('\n');
    }
    out
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostpcap_list_sessions(state: State<'_, Arc<GhostPcapState>>) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let rows: Vec<Value> = sessions
        .iter()
        .map(|s| {
            json!({
                "id": s.id,
                "filename": s.filename,
                "file_path": s.file_path,
                "file_size": s.file_size,
                "linktype": s.linktype,
                "packet_count": s.packet_count,
                "opened_at": s.opened_at,
            })
        })
        .collect();
    Ok(json!({ "sessions": rows }))
}

#[tauri::command]
pub async fn ghostpcap_open_file(state: State<'_, Arc<GhostPcapState>>, file_path: String) -> Result<Value, String> {
    let path = db_path()?;
    let conn = connect(&path)?;
    let meta = std::fs::metadata(&file_path).map_err(|e| format!("Cannot read file: {}", e))?;
    let filename = std::path::Path::new(&file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("capture.pcap")
        .to_string();
    let id = format!("pcap_{}", chrono::Utc::now().timestamp_millis());
    let now = chrono::Utc::now().timestamp_millis();

    let bytes = std::fs::read(&file_path).map_err(|e| e.to_string())?;
    let (linktype, packets) = parse_pcap_bytes(&bytes)?;
    let packet_count = packets.len();

    let session = PcapSession {
        id: id.clone(),
        filename: filename.clone(),
        file_path: file_path.clone(),
        file_size: meta.len(),
        linktype,
        packet_count,
        opened_at: now,
        packets,
    };
    state.sessions.write().await.push(session);

    conn.execute(
        "INSERT OR REPLACE INTO sessions (id, filename, file_path, file_size, packet_count, opened_at) VALUES (?1,?2,?3,?4,?5,?6)",
        params![id, filename, file_path, meta.len(), packet_count, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "id": id,
        "filename": filename,
        "file_size": meta.len(),
        "linktype": linktype,
        "packet_count": packet_count,
    }))
}

#[tauri::command]
pub async fn ghostpcap_get_session(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;
    Ok(json!({
        "id": s.id,
        "filename": s.filename,
        "file_path": s.file_path,
        "file_size": s.file_size,
        "linktype": s.linktype,
        "packet_count": s.packet_count,
        "opened_at": s.opened_at,
    }))
}

#[tauri::command]
pub async fn ghostpcap_close_session(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let mut sessions = state.sessions.write().await;
    sessions.retain(|s| s.id != id);
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostpcap_get_packets(
    state: State<'_, Arc<GhostPcapState>>,
    id: String,
    offset: Option<usize>,
    limit: Option<usize>,
) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;
    let start = offset.unwrap_or(0).min(s.packets.len());
    let count = limit.unwrap_or(200);
    let end = start.saturating_add(count).min(s.packets.len());
    Ok(json!({
        "packets": &s.packets[start..end],
        "total": s.packets.len(),
        "offset": start,
        "limit": count,
    }))
}

#[tauri::command]
pub async fn ghostpcap_get_packet(
    state: State<'_, Arc<GhostPcapState>>,
    id: String,
    packet_index: usize,
) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;
    let pkt = s.packets.get(packet_index).ok_or("Packet index out of range")?;
    serde_json::to_value(pkt).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ghostpcap_get_packet_bytes(
    state: State<'_, Arc<GhostPcapState>>,
    id: String,
    packet_index: usize,
) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;
    let pkt = s.packets.get(packet_index).ok_or("Packet index out of range")?;
    let bytes_hex: String = pkt.raw_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    let hex_dump = format_hex_dump(&pkt.raw_bytes);
    Ok(json!({
        "session_id": id,
        "index": packet_index,
        "length": pkt.raw_bytes.len(),
        "bytes_hex": bytes_hex,
        "hex_dump": hex_dump,
    }))
}

#[tauri::command]
pub async fn ghostpcap_get_flows(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;

    let mut flows: HashMap<(String, String, Option<u16>, Option<u16>, String), (u64, u64, f64, f64)> =
        HashMap::new();
    for p in &s.packets {
        let key = (p.src_ip.clone(), p.dst_ip.clone(), p.src_port, p.dst_port, p.protocol.clone());
        let entry = flows.entry(key).or_insert((0, 0, p.timestamp_sec, p.timestamp_sec));
        entry.0 += 1;
        entry.1 += p.orig_len as u64;
        if p.timestamp_sec < entry.2 { entry.2 = p.timestamp_sec; }
        if p.timestamp_sec > entry.3 { entry.3 = p.timestamp_sec; }
    }

    let mut rows: Vec<Value> = flows
        .into_iter()
        .map(|((src_ip, dst_ip, src_port, dst_port, protocol), (packets, bytes, first_seen, last_seen))| {
            json!({
                "src_ip": src_ip,
                "dst_ip": dst_ip,
                "src_port": src_port,
                "dst_port": dst_port,
                "protocol": protocol,
                "packets": packets,
                "bytes": bytes,
                "first_seen": first_seen,
                "last_seen": last_seen,
                "duration_sec": (last_seen - first_seen).max(0.0),
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        b["bytes"].as_u64().unwrap_or(0).cmp(&a["bytes"].as_u64().unwrap_or(0))
    });
    Ok(json!({ "flows": rows }))
}

#[tauri::command]
pub async fn ghostpcap_get_endpoints(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;

    let mut map: HashMap<String, (u64, u64, u64, u64)> = HashMap::new();
    for p in &s.packets {
        if !p.src_ip.is_empty() {
            let e = map.entry(p.src_ip.clone()).or_default();
            e.0 += 1;
            e.1 += p.orig_len as u64;
        }
        if !p.dst_ip.is_empty() {
            let e = map.entry(p.dst_ip.clone()).or_default();
            e.2 += 1;
            e.3 += p.orig_len as u64;
        }
    }

    let mut rows: Vec<Value> = map
        .into_iter()
        .map(|(address, (tx_packets, tx_bytes, rx_packets, rx_bytes))| {
            json!({
                "address": address,
                "tx_packets": tx_packets,
                "tx_bytes": tx_bytes,
                "rx_packets": rx_packets,
                "rx_bytes": rx_bytes,
                "total_packets": tx_packets + rx_packets,
                "total_bytes": tx_bytes + rx_bytes,
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        b["total_bytes"].as_u64().unwrap_or(0).cmp(&a["total_bytes"].as_u64().unwrap_or(0))
    });
    Ok(json!({ "endpoints": rows }))
}

#[tauri::command]
pub async fn ghostpcap_get_protocol_stats(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;

    let mut stats: HashMap<String, (u64, u64)> = HashMap::new();
    for p in &s.packets {
        let e = stats.entry(p.protocol.clone()).or_default();
        e.0 += 1;
        e.1 += p.orig_len as u64;
    }

    let protocols: serde_json::Map<String, Value> = stats
        .into_iter()
        .map(|(proto, (packets, bytes))| (proto, json!({ "packets": packets, "bytes": bytes })))
        .collect();
    Ok(json!({ "protocols": protocols }))
}

#[tauri::command]
pub async fn ghostpcap_get_io_graph(state: State<'_, Arc<GhostPcapState>>, id: String) -> Result<Value, String> {
    let sessions = state.sessions.read().await;
    let s = sessions.iter().find(|s| s.id == id).ok_or("Session not found")?;

    let mut buckets: BTreeMap<i64, (u64, u64)> = BTreeMap::new();
    for p in &s.packets {
        let sec = p.timestamp_sec.floor() as i64;
        let e = buckets.entry(sec).or_default();
        e.0 += 1;
        e.1 += p.orig_len as u64;
    }

    let points: Vec<Value> = buckets
        .into_iter()
        .map(|(timestamp_sec, (packets, bytes))| {
            json!({ "timestamp_sec": timestamp_sec, "packets": packets, "bytes": bytes })
        })
        .collect();
    Ok(json!({ "points": points }))
}

#[tauri::command]
pub async fn ghostpcap_get_coloring_rules(_state: State<'_, Arc<GhostPcapState>>) -> Result<Value, String> {
    let path = db_path()?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, name, expression, color, enabled FROM coloring_rules")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "name": r.get::<_, String>(1)?,
                "expression": r.get::<_, String>(2)?,
                "color": r.get::<_, String>(3)?,
                "enabled": r.get::<_, bool>(4)?,
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    let final_rows = if rows.is_empty() {
        vec![
            json!({"id": "c_tcp_err", "name": "TCP Errors", "expression": "tcp.flags.reset == 1", "color": "#ef4444", "enabled": true}),
            json!({"id": "c_http", "name": "HTTP", "expression": "http", "color": "#22c55e", "enabled": true}),
            json!({"id": "c_dns", "name": "DNS", "expression": "dns", "color": "#3b82f6", "enabled": true}),
            json!({"id": "c_tls", "name": "TLS", "expression": "tls", "color": "#a855f7", "enabled": true}),
        ]
    } else {
        rows
    };
    Ok(json!({ "rules": final_rows }))
}
