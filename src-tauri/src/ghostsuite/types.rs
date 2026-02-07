//! GHOSTSUITE Types - Shared data structures for network tools

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

// ============================================================================
// DNS TYPES
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RecordType {
    A,
    AAAA,
    CNAME,
    MX,
    TXT,
    NS,
    SOA,
    PTR,
    SRV,
    CAA,
    ANY,
}

impl RecordType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "A" => Some(RecordType::A),
            "AAAA" => Some(RecordType::AAAA),
            "CNAME" => Some(RecordType::CNAME),
            "MX" => Some(RecordType::MX),
            "TXT" => Some(RecordType::TXT),
            "NS" => Some(RecordType::NS),
            "SOA" => Some(RecordType::SOA),
            "PTR" => Some(RecordType::PTR),
            "SRV" => Some(RecordType::SRV),
            "CAA" => Some(RecordType::CAA),
            "ANY" => Some(RecordType::ANY),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "UPPERCASE")]
pub enum RecordData {
    A { address: Ipv4Addr },
    AAAA { address: Ipv6Addr },
    CNAME { target: String },
    MX { preference: u16, exchange: String },
    TXT { text: Vec<String> },
    NS { nameserver: String },
    SOA { mname: String, rname: String, serial: u32, refresh: u32, retry: u32, expire: u32, minimum: u32 },
    PTR { target: String },
    SRV { priority: u16, weight: u16, port: u16, target: String },
    CAA { flags: u8, tag: String, value: String },
    Unknown { rdata: String },
}

impl RecordData {
    pub fn display_value(&self) -> String {
        match self {
            RecordData::A { address } => address.to_string(),
            RecordData::AAAA { address } => address.to_string(),
            RecordData::CNAME { target } => target.clone(),
            RecordData::MX { preference, exchange } => format!("{} {}", preference, exchange),
            RecordData::TXT { text } => text.join(" "),
            RecordData::NS { nameserver } => nameserver.clone(),
            RecordData::SOA { mname, rname, serial, .. } => format!("{} {} {}", mname, rname, serial),
            RecordData::PTR { target } => target.clone(),
            RecordData::SRV { priority, weight, port, target } => format!("{} {} {} {}", priority, weight, port, target),
            RecordData::CAA { flags, tag, value } => format!("{} {} \"{}\"", flags, tag, value),
            RecordData::Unknown { rdata } => rdata.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    pub name: String,
    pub record_type: RecordType,
    pub ttl: u32,
    pub data: RecordData,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolver {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub addresses: Vec<String>,
    pub is_doh: bool,
    pub doh_url: Option<String>,
    pub is_dot: bool,
    pub location: Option<String>,
    pub is_custom: bool,
}

impl Resolver {
    pub fn google() -> Self {
        Self {
            id: "google".into(),
            name: "Google Public DNS".into(),
            provider: "Google".into(),
            addresses: vec!["8.8.8.8".into(), "8.8.4.4".into()],
            is_doh: true,
            doh_url: Some("https://dns.google/dns-query".into()),
            is_dot: true,
            location: Some("Global".into()),
            is_custom: false,
        }
    }

    pub fn cloudflare() -> Self {
        Self {
            id: "cloudflare".into(),
            name: "Cloudflare DNS".into(),
            provider: "Cloudflare".into(),
            addresses: vec!["1.1.1.1".into(), "1.0.0.1".into()],
            is_doh: true,
            doh_url: Some("https://cloudflare-dns.com/dns-query".into()),
            is_dot: true,
            location: Some("Global".into()),
            is_custom: false,
        }
    }

    pub fn quad9() -> Self {
        Self {
            id: "quad9".into(),
            name: "Quad9".into(),
            provider: "Quad9".into(),
            addresses: vec!["9.9.9.9".into(), "149.112.112.112".into()],
            is_doh: true,
            doh_url: Some("https://dns.quad9.net/dns-query".into()),
            is_dot: true,
            location: Some("Global".into()),
            is_custom: false,
        }
    }

    pub fn opendns() -> Self {
        Self {
            id: "opendns".into(),
            name: "OpenDNS".into(),
            provider: "Cisco".into(),
            addresses: vec!["208.67.222.222".into(), "208.67.220.220".into()],
            is_doh: true,
            doh_url: Some("https://doh.opendns.com/dns-query".into()),
            is_dot: false,
            location: Some("Global".into()),
            is_custom: false,
        }
    }

    pub fn all_public() -> Vec<Resolver> {
        vec![Self::google(), Self::cloudflare(), Self::quad9(), Self::opendns()]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolverResult {
    pub resolver: Resolver,
    pub records: Vec<DnsRecord>,
    pub response_time_ms: f64,
    pub error: Option<String>,
    pub queried_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationCheck {
    pub server_name: String,
    pub server_location: String,
    pub records: Vec<DnsRecord>,
    pub matches_expected: bool,
    pub response_time_ms: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationResult {
    pub domain: String,
    pub record_type: RecordType,
    pub checks: Vec<PropagationCheck>,
    pub propagation_percent: f64,
    pub fully_propagated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PtrResult {
    pub address: String,
    pub ptr_name: String,
    pub hostnames: Vec<String>,
    pub error: Option<String>,
}

// ============================================================================
// PROBE TYPES
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LatencyStats {
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub jitter: f64,
    pub stddev: f64,
    pub samples: Vec<f64>,
}

impl LatencyStats {
    pub fn add_sample(&mut self, rtt_ms: f64) {
        self.samples.push(rtt_ms);
        self.recalculate();
    }

    fn recalculate(&mut self) {
        if self.samples.is_empty() {
            return;
        }

        self.min = self.samples.iter().cloned().fold(f64::INFINITY, f64::min);
        self.max = self.samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        self.avg = self.samples.iter().sum::<f64>() / self.samples.len() as f64;

        let variance = self.samples.iter()
            .map(|x| (x - self.avg).powi(2))
            .sum::<f64>() / self.samples.len() as f64;
        self.stddev = variance.sqrt();

        if self.samples.len() > 1 {
            let diffs: Vec<f64> = self.samples.windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .collect();
            self.jitter = diffs.iter().sum::<f64>() / diffs.len() as f64;
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LossStats {
    pub sent: u32,
    pub received: u32,
    pub lost: u32,
    pub loss_percent: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PingStatus {
    Success,
    Timeout,
    Unreachable,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResponse {
    pub seq: u32,
    pub timestamp: DateTime<Utc>,
    pub status: PingStatus,
    pub rtt_ms: Option<f64>,
    pub ttl: Option<u8>,
    pub size: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub target: String,
    pub resolved_ip: String,
    pub reachable: bool,
    pub responses: Vec<PingResponse>,
    pub latency: LatencyStats,
    pub loss: LossStats,
    pub status: ProbeStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracerouteHop {
    pub ttl: u8,
    pub ip: Option<String>,
    pub hostname: Option<String>,
    pub rtt_ms: Vec<Option<f64>>,
    pub is_target: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracerouteResult {
    pub target: String,
    pub resolved_ip: String,
    pub hops: Vec<TracerouteHop>,
    pub completed: bool,
    pub status: ProbeStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MtuProbe {
    pub size: u16,
    pub success: bool,
    pub rtt_ms: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MtuResult {
    pub target: String,
    pub resolved_ip: String,
    pub discovered_mtu: Option<u16>,
    pub probes: Vec<MtuProbe>,
    pub status: ProbeStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortStatus {
    Open,
    Closed,
    Filtered,
    OpenFiltered,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortProbe {
    pub port: u16,
    pub protocol: String,
    pub status: PortStatus,
    pub service: Option<String>,
    pub banner: Option<String>,
    pub rtt_ms: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortTestResult {
    pub target: String,
    pub resolved_ip: String,
    pub probes: Vec<PortProbe>,
    pub status: ProbeStatus,
}

// ============================================================================
// SNMP TYPES
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnmpVersion {
    V1,
    V2c,
    V3,
}

impl Default for SnmpVersion {
    fn default() -> Self {
        SnmpVersion::V2c
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnmpTarget {
    pub address: String,
    pub port: u16,
    pub version: SnmpVersion,
    pub community: String,
    pub timeout_ms: u64,
    pub retries: u8,
}

impl Default for SnmpTarget {
    fn default() -> Self {
        Self {
            address: "127.0.0.1".to_string(),
            port: 161,
            version: SnmpVersion::V2c,
            community: "public".to_string(),
            timeout_ms: 5000,
            retries: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum SnmpValue {
    Integer(i64),
    String(String),
    OctetString(Vec<u8>),
    ObjectId(String),
    IpAddress(String),
    Counter32(u32),
    Counter64(u64),
    Gauge32(u32),
    TimeTicks(u32),
    Null,
    NoSuchObject,
    NoSuchInstance,
    EndOfMibView,
}

impl SnmpValue {
    pub fn as_string(&self) -> String {
        match self {
            SnmpValue::Integer(v) => v.to_string(),
            SnmpValue::String(v) => v.clone(),
            SnmpValue::OctetString(v) => String::from_utf8_lossy(v).to_string(),
            SnmpValue::ObjectId(v) => v.clone(),
            SnmpValue::IpAddress(v) => v.clone(),
            SnmpValue::Counter32(v) => v.to_string(),
            SnmpValue::Counter64(v) => v.to_string(),
            SnmpValue::Gauge32(v) => v.to_string(),
            SnmpValue::TimeTicks(v) => format!("{} ({:.2} hours)", v, *v as f64 / 360000.0),
            SnmpValue::Null => "NULL".to_string(),
            SnmpValue::NoSuchObject => "noSuchObject".to_string(),
            SnmpValue::NoSuchInstance => "noSuchInstance".to_string(),
            SnmpValue::EndOfMibView => "endOfMibView".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnmpVarBind {
    pub oid: String,
    pub value: SnmpValue,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnmpQueryResult {
    pub target: String,
    pub bindings: Vec<SnmpVarBind>,
    pub request_time_ms: f64,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterfaceStatus {
    Up,
    Down,
    Testing,
    Unknown,
    Dormant,
    NotPresent,
    LowerLayerDown,
}

impl InterfaceStatus {
    pub fn from_u32(v: u32) -> Self {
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceStats {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub if_type: u32,
    pub mtu: u32,
    pub speed: u64,
    pub phys_address: String,
    pub admin_status: InterfaceStatus,
    pub oper_status: InterfaceStatus,
    pub in_octets: u64,
    pub in_errors: u64,
    pub out_octets: u64,
    pub out_errors: u64,
    pub polled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MibTreeNode {
    pub oid: String,
    pub name: String,
    pub full_name: String,
    pub children: Vec<MibTreeNode>,
    pub is_table: bool,
    pub is_scalar: bool,
}

// ============================================================================
// CALCULATOR TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubnetInfo {
    pub network: String,
    pub broadcast: String,
    pub first_host: String,
    pub last_host: String,
    pub netmask: String,
    pub wildcard: String,
    pub prefix_length: u8,
    pub total_hosts: u64,
    pub usable_hosts: u64,
    pub network_class: String,
    pub is_private: bool,
    pub binary_netmask: String,
    pub hex_netmask: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VlsmSubnet {
    pub name: String,
    pub required_hosts: u32,
    pub allocated_hosts: u32,
    pub network: String,
    pub broadcast: String,
    pub first_host: String,
    pub last_host: String,
    pub prefix_length: u8,
    pub netmask: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VlsmResult {
    pub base_network: String,
    pub subnets: Vec<VlsmSubnet>,
    pub total_addresses: u64,
    pub used_addresses: u64,
    pub wasted_addresses: u64,
    pub efficiency_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupernetResult {
    pub networks: Vec<String>,
    pub supernet: String,
    pub supernet_prefix: u8,
    pub can_aggregate: bool,
    pub aggregation_details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacInfo {
    pub address: String,
    pub normalized: String,
    pub vendor: Option<String>,
    pub oui: String,
    pub is_unicast: bool,
    pub is_local: bool,
    pub binary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthConversion {
    pub bits_per_second: f64,
    pub bytes_per_second: f64,
    pub kilobits_per_second: f64,
    pub kilobytes_per_second: f64,
    pub megabits_per_second: f64,
    pub megabytes_per_second: f64,
    pub gigabits_per_second: f64,
    pub gigabytes_per_second: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TcpCalculation {
    pub bandwidth_mbps: f64,
    pub rtt_ms: f64,
    pub bdp_bytes: u64,
    pub bdp_bits: u64,
    pub recommended_window_size: u64,
    pub max_throughput_mbps: f64,
}
