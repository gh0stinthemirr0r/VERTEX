//! One packet: the few numbers kept for every packet, and the full reading
//! made when somebody opens one.

use super::file::Raw;
use etherparse::{LaxNetSlice, LaxSlicedPacket, TransportSlice};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use ts_rs::TS;

pub(super) const FIN: u8 = 1;
pub(super) const SYN: u8 = 2;
pub(super) const RST: u8 = 4;
pub(super) const PSH: u8 = 8;
pub(super) const ACK: u8 = 16;

/// What every packet is reduced to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Packet {
    pub raw: Raw,
    pub source: Option<IpAddr>,
    pub target: Option<IpAddr>,
    /// IP protocol. ARP and others without IP have none.
    pub protocol: u8,
    pub source_port: u16,
    pub target_port: u16,
    pub flags: u8,
    pub sequence: u32,
    pub acknowledged: u32,
    pub window: u16,
    pub payload: u32,
    /// Where the payload starts in the file.
    pub payload_at: usize,
    pub id: u16,
    pub ttl: u8,
    /// Same for the same payload, whatever the addresses were changed to.
    pub digest: u64,
    pub vlan: u16,
    /// ICMP type and code.
    pub kind: (u8, u8),
}

fn digest(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

fn slice<'a>(link: u16, data: &'a [u8]) -> Option<LaxSlicedPacket<'a>> {
    let typed = |at: usize, body: usize| {
        let kind = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?);
        Some(LaxSlicedPacket::from_ether_type(kind.into(), data.get(body..)?))
    };
    match link {
        1 => LaxSlicedPacket::from_ethernet(data).ok(),
        // BSD loopback: four bytes, then IP.
        0 | 108 => LaxSlicedPacket::from_ip(data.get(4..)?).ok(),
        // Linux "any" device, both versions.
        113 => typed(14, 16),
        276 => typed(0, 20),
        12 | 14 | 101 | 228 | 229 => LaxSlicedPacket::from_ip(data).ok(),
        _ => None,
    }
}

impl Packet {
    pub fn read(raw: Raw, file: &[u8]) -> Self {
        let mut p = Self {
            raw,
            source: None,
            target: None,
            protocol: 0,
            source_port: 0,
            target_port: 0,
            flags: 0,
            sequence: 0,
            acknowledged: 0,
            window: 0,
            payload: 0,
            payload_at: raw.start,
            id: 0,
            ttl: 0,
            digest: 0,
            vlan: 0,
            kind: (0, 0),
        };
        let data = p.bytes(file);
        let Some(s) = slice(raw.link, data) else { return p };
        p.vlan = s.vlan_ids().last().map_or(0, |v| v.value());
        let mut length = 0;
        match &s.net {
            Some(LaxNetSlice::Ipv4(ip)) => {
                let h = ip.header();
                p.source = Some(h.source_addr().into());
                p.target = Some(h.destination_addr().into());
                (p.id, p.ttl) = (h.identification(), h.ttl());
                p.protocol = ip.payload_ip_number().0;
                length = usize::from(h.total_len()).saturating_sub(usize::from(h.ihl()) * 4);
            }
            Some(LaxNetSlice::Ipv6(ip)) => {
                let h = ip.header();
                p.source = Some(h.source_addr().into());
                p.target = Some(h.destination_addr().into());
                p.ttl = h.hop_limit();
                p.protocol = ip.payload().ip_number.0;
                length = usize::from(h.payload_length());
            }
            _ => {}
        }
        let payload: &[u8] = match &s.transport {
            Some(TransportSlice::Tcp(t)) => {
                (p.source_port, p.target_port) = (t.source_port(), t.destination_port());
                let bits = [(t.fin(), FIN), (t.syn(), SYN), (t.rst(), RST), (t.psh(), PSH), (t.ack(), ACK)];
                p.flags = bits.iter().filter(|b| b.0).map(|b| b.1).sum();
                (p.sequence, p.acknowledged) = (t.sequence_number(), t.acknowledgment_number());
                p.window = t.window_size();
                p.payload = length.saturating_sub(usize::from(t.data_offset()) * 4) as u32;
                t.payload()
            }
            Some(TransportSlice::Udp(u)) => {
                (p.source_port, p.target_port) = (u.source_port(), u.destination_port());
                p.payload = u32::from(u.length()).saturating_sub(8);
                u.payload()
            }
            Some(TransportSlice::Icmpv4(i)) => {
                p.kind = (i.type_u8(), i.code_u8());
                p.payload = length.saturating_sub(8) as u32;
                i.payload()
            }
            Some(TransportSlice::Icmpv6(i)) => {
                p.kind = (i.type_u8(), i.code_u8());
                p.payload = length.saturating_sub(8) as u32;
                i.payload()
            }
            _ => s.net.as_ref().and_then(|n| n.ip_payload_ref()).map_or(&[], |x| x.payload),
        };
        // Padding of short frames is not part of the packet.
        let payload = &payload[..payload.len().min(p.payload.max(u32::from(s.transport.is_none())) as usize)];
        p.payload_at = raw.start + (payload.as_ptr() as usize).saturating_sub(data.as_ptr() as usize);
        if payload.is_empty() {
            p.payload_at = raw.start + data.len();
        }
        p.digest = digest(payload);
        p
    }

    pub fn bytes<'a>(&self, file: &'a [u8]) -> &'a [u8] {
        file.get(self.raw.start..self.raw.start + self.raw.captured as usize).unwrap_or_default()
    }

    pub fn payload<'a>(&self, file: &'a [u8]) -> &'a [u8] {
        let end = self.raw.start + self.raw.captured as usize;
        file.get(self.payload_at..end.min(self.payload_at + self.payload as usize)).unwrap_or_default()
    }

    pub fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }

    pub fn protocol_name(&self) -> String {
        match (self.source, self.protocol) {
            (None, _) => "other".into(),
            (_, 58) => "icmpv6".into(),
            (_, n) => vertex_net::proto_name(n),
        }
    }

    pub fn flag_names(&self) -> String {
        let all = [(SYN, "SYN"), (FIN, "FIN"), (RST, "RST"), (PSH, "PSH"), (ACK, "ACK")];
        let set: Vec<&str> = all.iter().filter(|(f, _)| self.has(*f)).map(|(_, n)| *n).collect();
        set.join(", ")
    }

    /// The packet in one line.
    pub fn summary(&self, file: &[u8]) -> String {
        match self.protocol {
            _ if self.source.is_none() => arp(self, file).unwrap_or_else(|| "Not an IP packet".into()),
            6 => {
                let inside = content(self.payload(file)).map(|c| format!("{c}  ")).unwrap_or_default();
                let ack = if self.has(ACK) { format!(" ack={}", self.acknowledged) } else { String::new() };
                format!(
                    "{inside}[{}] seq={}{ack} win={} len={}",
                    self.flag_names(),
                    self.sequence,
                    self.window,
                    self.payload
                )
            }
            17 => dns(self, file).unwrap_or_else(|| format!("{} bytes", self.payload)),
            1 | 58 => icmp(self.protocol == 58, self.kind),
            _ => format!("{} bytes", self.payload),
        }
    }
}

fn arp(p: &Packet, file: &[u8]) -> Option<String> {
    let LaxNetSlice::Arp(a) = slice(p.raw.link, p.bytes(file))?.net? else { return None };
    let ip = |b: &[u8]| <[u8; 4]>::try_from(b).map(|b| IpAddr::from(b).to_string()).ok();
    let (from, to) = (ip(a.sender_protocol_addr())?, ip(a.target_protocol_addr())?);
    match a.operation().0 {
        1 if from == to => Some(format!("ARP: {from} announces itself")),
        1 => Some(format!("ARP: who has {to}? Tell {from}")),
        2 => Some(format!("ARP: {from} is at {}", mac(a.sender_hw_addr()))),
        n => Some(format!("ARP operation {n}")),
    }
}

fn mac(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":")
}

fn icmp(v6: bool, (kind, code): (u8, u8)) -> String {
    let text = match (v6, kind, code) {
        (false, 0, _) | (true, 129, _) => "Echo reply",
        (false, 8, _) | (true, 128, _) => "Echo request",
        (false, 3, 0) | (true, 1, 0) => "Unreachable: no route to the network",
        (false, 3, 1) | (true, 1, 3) => "Unreachable: the host does not answer",
        (false, 3, 3) | (true, 1, 4) => "Unreachable: nothing listens on this port",
        (false, 3, 4) | (true, 2, _) => "Too big: must be fragmented",
        (false, 3, 9 | 10 | 13) | (true, 1, 1) => "Unreachable: forbidden by a filter",
        (false, 3, _) | (true, 1, _) => "Unreachable",
        (false, 5, _) | (true, 137, _) => "Redirect: use another router",
        (false, 11, _) | (true, 3, _) => "Time to live expired",
        (true, 133, _) => "Router solicitation",
        (true, 134, _) => "Router advertisement",
        (true, 135, _) => "Neighbour solicitation",
        (true, 136, _) => "Neighbour advertisement",
        _ => return format!("ICMP type {kind} code {code}"),
    };
    text.into()
}

fn dns(p: &Packet, file: &[u8]) -> Option<String> {
    if ![53, 5353, 5355].iter().any(|n| p.source_port == *n || p.target_port == *n) {
        return None;
    }
    let m = hickory_proto::op::Message::from_vec(p.payload(file)).ok()?;
    let q = m.queries.first()?;
    let name = q.name().to_string();
    let ask = format!("DNS {} {}", q.query_type(), name.trim_end_matches('.'));
    if m.metadata.message_type == hickory_proto::op::MessageType::Query {
        return Some(format!("{ask}?"));
    }
    let values: Vec<String> = m.answers.iter().take(4).map(|r| r.data.to_string()).collect();
    let code = m.metadata.response_code;
    Some(match (values.is_empty(), code == hickory_proto::op::ResponseCode::NoError) {
        (_, false) => format!("{ask}: {code}"),
        (true, true) => format!("{ask}: no such record"),
        _ => format!("{ask}: {}", values.join(", ")),
    })
}

/// What the first bytes of a stream give away.
pub(super) fn content(payload: &[u8]) -> Option<String> {
    if let Some(name) = server_name(payload) {
        return Some(format!("TLS hello for {name}"));
    }
    match payload {
        [22, 3, _, _, _, 1, ..] => Some("TLS hello".into()),
        [22, 3, _, _, _, 2, ..] => Some("TLS server hello".into()),
        [21, 3, _, _, 2, 2, code, ..] => Some(format!("TLS alert: {}", alert(*code))),
        [21, 3, ..] => Some("TLS alert".into()),
        [23, 3, ..] => Some("TLS data".into()),
        _ => {
            let line = payload.split(|b| *b == b'\r' || *b == b'\n').next().filter(|l| l.len() > 3)?;
            let line = std::str::from_utf8(&line[..line.len().min(120)]).ok()?;
            let first = line.split(' ').next()?;
            let http =
                ["GET", "POST", "PUT", "HEAD", "DELETE", "OPTIONS", "CONNECT", "PATCH"].contains(&first);
            (http || line.starts_with("HTTP/") || line.starts_with("SSH-")).then(|| line.to_owned())
        }
    }
}

fn alert(code: u8) -> &'static str {
    match code {
        0 => "closing",
        10 => "unexpected message",
        20 => "bad record",
        40 => "nothing in common (version or cipher)",
        42 => "bad certificate",
        43 => "unsupported certificate",
        44 => "certificate revoked",
        45 => "certificate expired",
        46 => "certificate not accepted",
        47 => "illegal parameter",
        48 => "unknown issuer",
        50 => "message not understood",
        51 => "decryption failed",
        70 => "version not supported",
        71 => "not secure enough",
        80 => "internal error",
        86 => "inappropriate fallback",
        112 => "unknown server name",
        116 => "client certificate required",
        120 => "no common protocol",
        _ => "other",
    }
}

/// The name in a TLS client's hello.
pub(super) fn server_name(payload: &[u8]) -> Option<String> {
    let [22, 3, _, _, _, 1, ..] = payload else { return None };
    let two = |at: usize| Some(usize::from(u16::from_be_bytes(payload.get(at..at + 2)?.try_into().ok()?)));
    let mut at = 43;
    at += 1 + usize::from(*payload.get(at)?);
    at += 2 + two(at)?;
    at += 1 + usize::from(*payload.get(at)?);
    let end = at + 2 + two(at)?;
    at += 2;
    while at + 4 <= end {
        let (kind, size) = (two(at)?, two(at + 2)?);
        if kind == 0 {
            let length = two(at + 7)?;
            return String::from_utf8(payload.get(at + 9..at + 9 + length)?.to_vec()).ok();
        }
        at += 4 + size;
    }
    None
}

/// A header or payload, and which bytes it is made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub name: String,
    pub start: u32,
    pub end: u32,
    pub fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PacketDetail {
    pub number: u32,
    /// Microseconds since 1970.
    pub at: i64,
    pub length: u32,
    pub captured: u32,
    pub summary: String,
    pub layers: Vec<Layer>,
    /// Hexadecimal, two digits per byte.
    pub bytes: String,
}

pub(super) fn detail(p: &Packet, number: u32, file: &[u8]) -> PacketDetail {
    let data = p.bytes(file);
    let mut layers: Vec<Layer> = Vec::new();
    let mut add = |name: &str, part: &[u8], fields: Vec<(&str, String)>| {
        let start = (part.as_ptr() as usize).saturating_sub(data.as_ptr() as usize) as u32;
        let fields = fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        layers.push(Layer { name: name.to_owned(), start, end: start + part.len() as u32, fields });
    };
    if let Some(s) = slice(p.raw.link, data) {
        if let Some(etherparse::LinkSlice::Ethernet2(e)) = &s.link {
            let fields = vec![
                ("From", mac(&e.source())),
                ("To", mac(&e.destination())),
                ("Type", format!("0x{:04x}", e.ether_type().0)),
            ];
            add("Ethernet", e.header_slice(), fields);
        }
        for v in s.vlan_ids() {
            add("VLAN", &data[..0], vec![("Number", v.value().to_string())]);
        }
        match &s.net {
            Some(LaxNetSlice::Ipv4(ip)) => {
                let h = ip.header();
                let raw = usize::from(h.ihl()) * 4;
                let at = data.len() - ip.payload().payload.len();
                let part = &data[at.saturating_sub(raw)..at];
                let mut fields = vec![
                    ("From", h.source_addr().to_string()),
                    ("To", h.destination_addr().to_string()),
                    ("Protocol", format!("{} ({})", p.protocol, p.protocol_name())),
                    ("Time to live", h.ttl().to_string()),
                    ("Identification", h.identification().to_string()),
                    ("Total length", h.total_len().to_string()),
                    ("DSCP", h.dcp().value().to_string()),
                    ("Do not fragment", yes(h.dont_fragment())),
                ];
                if h.is_fragmenting_payload() {
                    let more = if h.more_fragments() { ", more follow" } else { ", last" };
                    fields.push(("Fragment", format!("at {}{more}", h.fragments_offset().value() * 8)));
                }
                add("IPv4", part, fields);
            }
            Some(LaxNetSlice::Ipv6(ip)) => {
                let h = ip.header();
                let fields = vec![
                    ("From", h.source_addr().to_string()),
                    ("To", h.destination_addr().to_string()),
                    ("Next header", format!("{} ({})", p.protocol, p.protocol_name())),
                    ("Hop limit", h.hop_limit().to_string()),
                    ("Payload length", h.payload_length().to_string()),
                ];
                add("IPv6", h.slice(), fields);
            }
            Some(LaxNetSlice::Arp(a)) => add("ARP", a.slice(), vec![("Message", p.summary(file))]),
            None => {}
        }
        match &s.transport {
            Some(TransportSlice::Tcp(t)) => {
                let mut fields = vec![
                    ("From port", p.source_port.to_string()),
                    ("To port", p.target_port.to_string()),
                    ("Flags", p.flag_names()),
                    ("Sequence", p.sequence.to_string()),
                    ("Acknowledged", p.acknowledged.to_string()),
                    ("Window", p.window.to_string()),
                ];
                for o in t.options_iterator().flatten() {
                    use etherparse::TcpOptionElement as O;
                    match o {
                        O::MaximumSegmentSize(n) => fields.push(("Largest segment", n.to_string())),
                        O::WindowScale(n) => fields.push(("Window scale", format!("x{}", 1u32 << n.min(14)))),
                        O::SelectiveAcknowledgementPermitted => {
                            fields.push(("Selective ACK", "allowed".into()))
                        }
                        O::SelectiveAcknowledgement(a, _) => {
                            fields.push(("Received beyond a gap", format!("{}-{}", a.0, a.1)));
                        }
                        O::Timestamp(a, b) => fields.push(("Timestamps", format!("{a}, {b}"))),
                        O::Noop => {}
                    }
                }
                add("TCP", t.header_slice(), fields);
            }
            Some(TransportSlice::Udp(u)) => add(
                "UDP",
                u.header_slice(),
                vec![
                    ("From port", p.source_port.to_string()),
                    ("To port", p.target_port.to_string()),
                    ("Length", u.length().to_string()),
                ],
            ),
            Some(TransportSlice::Icmpv4(_) | TransportSlice::Icmpv6(_)) => {
                let at = data.len()
                    - s.net.as_ref().and_then(|n| n.ip_payload_ref()).map_or(0, |x| x.payload.len());
                let fields = vec![
                    ("Message", icmp(p.protocol == 58, p.kind)),
                    ("Type and code", format!("{}, {}", p.kind.0, p.kind.1)),
                ];
                add("ICMP", &data[at..data.len().min(at + 8)], fields);
            }
            _ => {}
        }
    }
    let payload = p.payload(file);
    if !payload.is_empty() && p.source.is_some() {
        let mut fields = vec![("Length", payload.len().to_string())];
        if let Some(c) = dns(p, file).or_else(|| content(payload)) {
            fields.push(("Content", c));
        }
        add("Payload", payload, fields);
    }
    PacketDetail {
        number,
        at: p.raw.at,
        length: p.raw.length,
        captured: p.raw.captured,
        summary: p.summary(file),
        layers,
        bytes: data.iter().map(|b| format!("{b:02x}")).collect(),
    }
}

fn yes(b: bool) -> String {
    if b { "yes" } else { "no" }.into()
}
