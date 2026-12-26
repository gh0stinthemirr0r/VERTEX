//! Packet captures: who talked to whom, how it went, and, for the four
//! stages a firewall can capture at, where packets went missing.

mod file;
mod packet;
mod stages;

pub use packet::{Layer, PacketDetail};
pub use stages::{Stage, StageCount, StageFlow, StageReport, compare_stages};

use crate::certificate::{Remark, Weight};
use crate::{Result, ToolError};
use packet::{ACK, FIN, Packet, RST, SYN};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;
use ts_rs::TS;
use vertex_net::{IpSet, plural};

/// The capture files of firewalls end at 200 MB.
const LARGEST: usize = 512 << 20;

/// A capture in memory. Cheap to clone.
#[derive(Clone)]
pub struct Capture {
    file: Arc<[u8]>,
    packets: Arc<[Packet]>,
    conversations: Arc<[Conversation]>,
    /// For every packet the conversation it belongs to.
    owner: Arc<[u32]>,
    /// Packets that repeat what was already sent.
    repeated: Arc<[bool]>,
}

/// One side of a conversation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Side {
    pub address: String,
    pub port: u16,
    pub packets: u32,
    pub bytes: f64,
    /// Without headers.
    pub payload: f64,
    pub repeated: u32,
    pub resets: u32,
    /// Times this side said that it cannot take any more.
    pub full: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: u32,
    pub protocol: String,
    pub client: Side,
    pub server: Side,
    /// Where the answers go to or come from, if that is another address.
    pub translated: Option<String>,
    /// Microseconds since 1970.
    pub first: i64,
    pub last: i64,
    /// Time from the first SYN to its answer.
    pub handshake: Option<f64>,
    /// Time from the first request to the first answer.
    pub response: Option<f64>,
    /// `Refused`, `No answer`, `Closed`, `Reset by the server`...
    pub outcome: String,
    pub weight: Weight,
    /// Name in a TLS hello, HTTP request line or DNS question.
    pub about: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSummary {
    pub packets: u32,
    pub bytes: f64,
    pub first: i64,
    pub last: i64,
    pub conversations: u32,
    /// Bytes per protocol, largest first.
    pub protocols: Vec<(String, f64)>,
    /// Bytes per address, largest first.
    pub talkers: Vec<(String, f64)>,
    pub remarks: Vec<Remark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PacketLine {
    pub number: u32,
    /// Seconds since the first packet.
    pub time: f64,
    pub source: String,
    pub target: String,
    pub protocol: String,
    pub length: u32,
    pub summary: String,
    pub conversation: u32,
    pub repeated: bool,
    pub weight: Option<Weight>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PacketPage {
    pub total: u32,
    pub lines: Vec<PacketLine>,
}

type End = (Option<IpAddr>, u16);

fn ends(p: &Packet) -> (End, End) {
    ((p.source, p.source_port), (p.target, p.target_port))
}

/// Sequence numbers wrap around, so "later" means "less than half way round".
fn later(a: u32, b: u32) -> bool {
    a != b && a.wrapping_sub(b) < 1 << 31
}

fn end_name((ip, port): End) -> String {
    match (ip, port) {
        (None, _) => String::new(),
        (Some(ip), 0) => ip.to_string(),
        (Some(ip), port) => crate::joined(&ip.to_string(), port),
    }
}

/// What is known about a conversation while its packets are read.
#[derive(Default)]
struct Track {
    client: Option<End>,
    server: End,
    protocol: u8,
    name: String,
    sides: [Side; 2],
    first: i64,
    last: i64,
    syn: Option<i64>,
    answered: Option<i64>,
    established: bool,
    asked: Option<i64>,
    replied: Option<i64>,
    /// Highest sequence number sent, per side.
    sent: [Option<u32>; 2],
    fin: [bool; 2],
    /// Which side reset first.
    reset: Option<usize>,
    about: String,
    unreachable: String,
    /// Which packet was the first.
    start: usize,
    /// How often the client tried to connect.
    tries: u32,
    /// The client continued after its SYN, so it has seen an answer.
    went_on: bool,
    /// A number that the answer has to repeat, and the one that was repeated.
    call: Option<u32>,
    reply: Option<u32>,
    translated: Option<String>,
}

/// Address translation splits a conversation in two for a capture at one side
/// of the firewall: requests carry one address, answers another. The numbers of
/// the handshake, or of the question, still tell what belongs together. Returns
/// the half with the answers and the one with the requests.
fn halves(tracks: &[Track]) -> Vec<(usize, usize)> {
    let only = |t: &Track, side: usize| t.sides[side].packets > 0 && t.sides[1 - side].packets == 0;
    let mut calls: HashMap<(u8, u32), usize> = HashMap::new();
    for (i, t) in tracks.iter().enumerate().filter(|(_, t)| only(t, 0)) {
        if let Some(n) = t.call {
            calls.entry((t.protocol, n)).or_insert(i);
        }
    }
    let answers = tracks.iter().enumerate().filter(|(_, t)| only(t, 1));
    answers
        .filter_map(|(i, t)| {
            let a = calls.remove(&(t.protocol, t.reply?))?;
            let asked = &tracks[a];
            // The numbers of questions are short, so there an address has to agree as well.
            let same = asked.server == t.server || asked.client.map(|c| c.0) == t.client.map(|c| c.0);
            let soon = asked.start < t.start && t.first.saturating_sub(asked.first) < 60_000_000;
            (soon && (same || t.protocol == 6)).then_some((i, a))
        })
        .collect()
}

impl Track {
    fn outcome(&self) -> (String, Weight) {
        let [client, server] = &self.sides;
        let tcp = self.protocol == 6;
        let many = |t: &str, n: u32| if n > 1 { format!("{t} ({n} tries)") } else { t.to_owned() };
        if !self.unreachable.is_empty() {
            return (self.unreachable.clone(), Weight::Problem);
        }
        if tcp && server.packets == 0 && self.syn.is_some() && self.went_on {
            return ("Answers not captured".into(), Weight::Warning);
        }
        if tcp && client.packets == 0 {
            return ("Requests not captured".into(), Weight::Warning);
        }
        let tries = if tcp { self.tries } else { client.packets };
        if server.packets == 0 && self.name != "other" {
            let known = tcp || self.protocol == 17 || self.asked.is_some();
            let one_way = client.packets > 3 && !tcp && self.syn.is_none() && self.protocol != 1;
            return match (known, one_way) {
                (true, false) if tcp && self.syn.is_none() => ("One direction only".into(), Weight::Warning),
                (true, false) => (many("No answer", tries), Weight::Problem),
                _ => ("One direction only".into(), Weight::Note),
            };
        }
        if !tcp {
            return (String::new(), Weight::Note);
        }
        match self.reset {
            Some(1) if self.syn.is_some() && self.answered.is_none() => {
                return (many("Refused", tries), Weight::Problem);
            }
            // A reset after both sides said goodbye is a shortcut, not a fault.
            Some(_) if self.fin == [true, true] => {}
            Some(1) => return ("Reset by the server".into(), Weight::Warning),
            Some(_) => return ("Reset by the client".into(), Weight::Warning),
            None => {}
        }
        if self.syn.is_some() && self.answered.is_some() && !self.established {
            return ("Handshake never finished".into(), Weight::Problem);
        }
        match self.fin {
            [true, true] => ("Closed".into(), Weight::Note),
            [true, false] | [false, true] => ("Half closed".into(), Weight::Note),
            _ => ("Open".into(), Weight::Note),
        }
    }
}

impl Capture {
    pub fn read(data: Vec<u8>) -> Result<Self> {
        if data.len() > LARGEST {
            return Err(ToolError::Input(format!("Captures over {} MB cannot be opened", LARGEST >> 20)));
        }
        let raw = file::read(&data)?;
        let packets: Vec<Packet> = raw.into_iter().map(|r| Packet::read(r, &data)).collect();
        let mut index: HashMap<(u8, End, End), u32> = HashMap::new();
        let mut tracks: Vec<Track> = Vec::new();
        let mut owner = Vec::with_capacity(packets.len());
        let mut repeated = Vec::with_capacity(packets.len());
        for (i, p) in packets.iter().enumerate() {
            let (from, to) = ends(p);
            let key = if from <= to { (p.protocol, from, to) } else { (p.protocol, to, from) };
            let found = index.get(&key).copied();
            // The same ports used again after the end are a new conversation.
            let again = found.is_some_and(|n| {
                let t = &tracks[n as usize];
                p.protocol == 6
                    && p.has(SYN)
                    && !p.has(ACK)
                    && (t.reset.is_some() || t.fin != [false, false])
                    && t.sent.iter().flatten().all(|s| *s != p.sequence.wrapping_add(1))
            });
            let n = match found.filter(|_| !again) {
                Some(n) => n,
                None => {
                    let n = tracks.len() as u32;
                    index.insert(key, n);
                    tracks.push(Track {
                        first: p.raw.at,
                        protocol: p.protocol,
                        name: p.protocol_name(),
                        start: i,
                        ..Track::default()
                    });
                    n
                }
            };
            owner.push(n);
            repeated.push(tracks[n as usize].add(p, &data));
        }
        let halves = halves(&tracks);
        if !halves.is_empty() {
            // Once more from the start, now with both halves as one.
            let answers: HashSet<usize> = halves.iter().map(|h| h.0).collect();
            let mut number: Vec<u32> = vec![0; tracks.len()];
            let mut count = 0;
            for (i, n) in number.iter_mut().enumerate() {
                if !answers.contains(&i) {
                    *n = count;
                    count += 1;
                }
            }
            for (answers, requests) in &halves {
                number[*answers] = number[*requests];
            }
            let mut joined: Vec<Track> = (0..count).map(|_| Track::default()).collect();
            for (i, p) in packets.iter().enumerate() {
                let n = number[owner[i] as usize];
                let t = &mut joined[n as usize];
                if t.client.is_none() {
                    (t.first, t.protocol, t.name, t.start) = (p.raw.at, p.protocol, p.protocol_name(), i);
                }
                owner[i] = n;
                repeated[i] = t.add(p, &data);
            }
            for (answers, requests) in &halves {
                let (a, r) = (&tracks[*answers], &tracks[*requests]);
                let (to, from) = (end_name(a.client.unwrap_or_default()), end_name(a.server));
                let text = if a.server == r.server {
                    format!("answers go to {to}")
                } else if a.client == r.client {
                    format!("answers come from {from}")
                } else {
                    format!("answers go from {from} to {to}")
                };
                joined[number[*requests] as usize].translated = Some(text);
            }
            index.values_mut().for_each(|n| *n = number[*n as usize]);
            tracks = joined;
        }
        // ICMP errors carry the start of the packet they are about.
        for p in packets.iter().filter(|p| matches!((p.protocol, p.kind.0), (1, 3 | 11) | (58, 1 | 3))) {
            let Some(inner) = quoted(p.payload(&data), p.protocol == 58) else { continue };
            let (a, b) = ((Some(inner.1), inner.3), (Some(inner.2), inner.4));
            let key = if a <= b { (inner.0, a, b) } else { (inner.0, b, a) };
            if let Some(n) = index.get(&key) {
                let who = p.source.map(|s| s.to_string()).unwrap_or_default();
                tracks[*n as usize].unreachable = format!("{} (from {who})", p.summary(&data));
            }
        }
        let conversations = tracks.iter().enumerate().map(|(i, t)| t.finish(i as u32)).collect();
        Ok(Self {
            file: data.into(),
            packets: packets.into(),
            conversations,
            owner: owner.into(),
            repeated: repeated.into(),
        })
    }

    pub fn conversations(&self) -> &[Conversation] {
        &self.conversations
    }

    pub fn summary(&self) -> CaptureSummary {
        let mut protocols: BTreeMap<String, f64> = BTreeMap::new();
        let mut talkers: HashMap<IpAddr, f64> = HashMap::new();
        let mut bytes = 0.0;
        for p in self.packets.iter() {
            let n = f64::from(p.raw.length);
            bytes += n;
            *protocols.entry(p.protocol_name()).or_default() += n;
            for ip in [p.source, p.target].into_iter().flatten() {
                *talkers.entry(ip).or_default() += n;
            }
        }
        let ranked = |mut v: Vec<(String, f64)>, n| {
            v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            v.truncate(n);
            v
        };
        CaptureSummary {
            packets: self.packets.len() as u32,
            bytes,
            first: self.packets.iter().map(|p| p.raw.at).min().unwrap_or(0),
            last: self.packets.iter().map(|p| p.raw.at).max().unwrap_or(0),
            conversations: self.conversations.len() as u32,
            protocols: ranked(protocols.into_iter().collect(), 12),
            talkers: ranked(talkers.into_iter().map(|(k, v)| (k.to_string(), v)).collect(), 20),
            remarks: self.remarks(),
        }
    }

    fn remarks(&self) -> Vec<Remark> {
        let mut out = Vec::new();
        // The same trouble with one service is one remark, however often it happened.
        let mut groups: BTreeMap<(String, String), u32> = BTreeMap::new();
        for c in self.conversations.iter().filter(|c| c.weight == Weight::Problem) {
            let kind = c.outcome.split(" (").next().unwrap_or_default().to_owned();
            let service =
                format!("{} {}", c.protocol, end_name((c.server.address.parse().ok(), c.server.port)));
            *groups.entry((kind, service)).or_default() += 1;
        }
        for ((kind, service), n) in groups {
            let times = if n > 1 { format!(", {n} times") } else { String::new() };
            out.push(Remark::new(Weight::Problem, format!("{kind}: {service}{times}")));
        }
        for c in self.conversations.iter().filter(|c| c.protocol == "tcp") {
            let data = c.client.packets + c.server.packets;
            let again = c.client.repeated + c.server.repeated;
            if data >= 50 && again * 50 > data {
                let part = 100.0 * f64::from(again) / f64::from(data);
                let who = if c.server.repeated > c.client.repeated { "server" } else { "client" };
                let text = format!(
                    "{}: {part:.1}% of the packets were sent again, mostly by the {who}",
                    end_name((c.server.address.parse().ok(), c.server.port))
                );
                out.push(Remark::new(Weight::Warning, text));
            }
            for (side, who) in [(&c.client, "client"), (&c.server, "server")] {
                if side.full > 0 {
                    let text = format!(
                        "The {who} {} could not take more data {} times. It is too slow, not the network.",
                        side.address, side.full
                    );
                    out.push(Remark::new(Weight::Warning, text));
                }
            }
        }
        let big = self.packets.iter().filter(|p| matches!((p.protocol, p.kind), (1, (3, 4)) | (58, (2, _))));
        let who: std::collections::BTreeSet<String> =
            big.filter_map(|p| p.source).map(|s| s.to_string()).collect();
        if !who.is_empty() {
            let more = who.len().saturating_sub(3);
            let mut who = who.into_iter().take(3).collect::<Vec<_>>().join(", ");
            if more > 0 {
                who.push_str(&format!(" and {more} more"));
            }
            let text = format!("Packets are too big for a link on the way, says {who}. Look at the MTU.");
            out.push(Remark::new(Weight::Problem, text));
        }
        let cut = self.packets.iter().filter(|p| p.raw.captured < p.raw.length).count();
        if cut > 0 {
            let text = plural(cut, "packet was not captured in full", "packets were not captured in full");
            out.push(Remark::new(Weight::Note, text));
        }
        out.sort_by_key(|r| std::cmp::Reverse(r.weight));
        let more = out.len().saturating_sub(60);
        if more > 0 {
            out.truncate(60);
            let text = plural(more, "more remark is not listed", "more remarks are not listed");
            out.push(Remark::new(Weight::Note, text));
        }
        out
    }

    /// Packets that match `filter`. See [`Filter`].
    pub fn packets(&self, filter: &str, offset: usize, limit: usize) -> Result<PacketPage> {
        let filter = Filter::parse(filter)?;
        let start = self.packets.first().map_or(0, |p| p.raw.at);
        let matching: Vec<usize> = (0..self.packets.len()).filter(|i| filter.matches(self, *i)).collect();
        let lines = matching.iter().skip(offset).take(limit.min(2000)).map(|i| {
            let p = &self.packets[*i];
            let (from, to) = ends(p);
            let error = matches!((p.protocol, p.kind.0), (1, 3 | 11) | (58, 1..=3));
            PacketLine {
                number: *i as u32 + 1,
                time: p.raw.at.saturating_sub(start) as f64 / 1e6,
                source: end_name(from),
                target: end_name(to),
                protocol: p.protocol_name(),
                length: p.raw.length,
                summary: p.summary(&self.file),
                conversation: self.owner[*i],
                repeated: self.repeated[*i],
                weight: if p.has(RST) || error {
                    Some(Weight::Problem)
                } else {
                    self.repeated[*i].then_some(Weight::Warning)
                },
            }
        });
        Ok(PacketPage { lines: lines.collect(), total: matching.len() as u32 })
    }

    pub fn packet(&self, number: u32) -> Option<PacketDetail> {
        let p = self.packets.get((number as usize).checked_sub(1)?)?;
        Some(packet::detail(p, number, &self.file))
    }

    /// What both sides said in a TCP or UDP conversation, in order.
    pub fn stream(&self, conversation: u32, limit: usize) -> Vec<(bool, String)> {
        let Some(c) = self.conversations.get(conversation as usize) else { return Vec::new() };
        let client = (c.client.address.parse().ok(), c.client.port);
        let mut out: Vec<(bool, String)> = Vec::new();
        let mut size = 0;
        let own = self.owner.iter().enumerate().filter(|(i, n)| **n == conversation && !self.repeated[*i]);
        for (i, _) in own {
            let p = &self.packets[i];
            let from_client = ends(p).0 == client;
            let data = p.payload(&self.file);
            let show =
                |b: &u8| if (32..127).contains(b) || matches!(b, 9 | 10 | 13) { char::from(*b) } else { '.' };
            let text: String = data.iter().take(limit.saturating_sub(size)).map(show).collect();
            size += text.len();
            match out.last_mut() {
                Some((who, all)) if *who == from_client => all.push_str(&text),
                _ if text.is_empty() => {}
                _ => out.push((from_client, text)),
            }
            if size >= limit {
                break;
            }
        }
        out
    }
}

/// Protocol, addresses and ports of a packet quoted in an ICMP error.
fn quoted(b: &[u8], v6: bool) -> Option<(u8, IpAddr, IpAddr, u16, u16)> {
    let (protocol, a, z, at) = if v6 {
        let ip = |at: usize| Some(IpAddr::from(<[u8; 16]>::try_from(b.get(at..at + 16)?).ok()?));
        (*b.get(6)?, ip(8)?, ip(24)?, 40)
    } else {
        let ip = |at: usize| Some(IpAddr::from(<[u8; 4]>::try_from(b.get(at..at + 4)?).ok()?));
        (*b.get(9)?, ip(12)?, ip(16)?, usize::from(b.first()? & 15) * 4)
    };
    let port = |at: usize| b.get(at..at + 2).and_then(|b| b.try_into().ok()).map_or(0, u16::from_be_bytes);
    let ports = if matches!(protocol, 6 | 17) { (port(at), port(at + 2)) } else { (0, 0) };
    Some((protocol, a, z, ports.0, ports.1))
}

impl Track {
    /// Takes one more packet. True when it repeats what was sent before.
    fn add(&mut self, p: &Packet, file: &[u8]) -> bool {
        let (from, to) = ends(p);
        let syn = p.protocol == 6 && p.has(SYN);
        if self.client.is_none() {
            // The capture may start in the middle, so the first sender is only
            // the client if nothing says otherwise.
            let looks_like_server = match p.protocol {
                6 => {
                    // Who refuses a connection answers with a reset numbered zero.
                    (syn && p.has(ACK))
                        || (p.has(RST) && p.has(ACK) && p.sequence == 0)
                        || (!syn && p.source_port < 1024 && p.target_port >= 1024)
                }
                17 => p.source_port < 1024 && p.target_port >= 1024,
                1 => p.kind.0 == 0,
                58 => p.kind.0 == 129,
                _ => false,
            };
            let (c, s) = if looks_like_server { (to, from) } else { (from, to) };
            self.client = Some(c);
            self.server = s;
            for (side, end) in self.sides.iter_mut().zip([c, s]) {
                side.address = end.0.map(|a| a.to_string()).unwrap_or_default();
                side.port = end.1;
            }
        }
        let me = usize::from(self.client != Some(from));
        self.last = self.last.max(p.raw.at);
        let side = &mut self.sides[me];
        side.packets += 1;
        side.bytes += f64::from(p.raw.length);
        side.payload += f64::from(p.payload);
        if self.about.is_empty() && p.payload > 0 {
            let text = packet::server_name(p.payload(file));
            let text =
                text.or_else(|| Some(p.summary(file)).filter(|s| p.protocol == 17 && s.starts_with("DNS")));
            let text = text.or_else(|| packet::content(p.payload(file)).filter(|c| !c.starts_with("TLS")));
            self.about = text.unwrap_or_default().trim_end_matches('?').to_owned();
        }
        if me == 0 && (p.payload > 0 || p.protocol != 6) {
            self.asked.get_or_insert(p.raw.at);
        }
        if me == 1 && self.asked.is_some() && (p.payload > 0 || p.protocol != 6) {
            self.replied.get_or_insert(p.raw.at);
        }
        if p.protocol != 6 {
            // Question and answer of a name service carry the same number.
            if p.protocol == 17
                && [p.source_port, p.target_port].contains(&53)
                && let Some(id) = p.payload(file).first_chunk::<2>()
            {
                let place = if me == 0 { &mut self.call } else { &mut self.reply };
                place.get_or_insert(u32::from(u16::from_be_bytes(*id)));
            }
            return false;
        }
        if me == 0 && syn && !p.has(ACK) {
            self.tries += 1;
            self.call.get_or_insert(p.sequence.wrapping_add(1));
        }
        self.went_on |= me == 0 && !syn && p.has(ACK) && !p.has(RST);
        if me == 1 && p.has(ACK) && (syn || p.has(RST)) {
            self.reply.get_or_insert(p.acknowledged);
        }
        if p.has(RST) {
            side.resets += 1;
            self.reset.get_or_insert(me);
        } else if p.window == 0 && !syn {
            side.full += 1;
        }
        if syn && me == 0 {
            self.syn.get_or_insert(p.raw.at);
        }
        if syn && me == 1 && self.syn.is_some() {
            self.answered.get_or_insert(p.raw.at);
        }
        if me == 0 && !syn && !p.has(RST) && self.answered.is_some() {
            self.established = true;
        }
        self.fin[me] |= p.has(FIN);
        // SYN and FIN each count as one byte.
        let length = p.payload + u32::from(syn) + u32::from(p.has(FIN));
        let end = p.sequence.wrapping_add(length);
        let highest = self.sent[me];
        // One byte before the end is how a connection is kept alive.
        let alive = p.payload <= 1 && !syn && !p.has(FIN) && highest == Some(p.sequence.wrapping_add(1));
        let again = length > 0 && !alive && highest.is_some_and(|h| !later(end, h));
        if again {
            self.sides[me].repeated += 1;
        } else if highest.is_none_or(|h| later(end, h)) {
            self.sent[me] = Some(end);
        }
        again
    }

    fn finish(&self, id: u32) -> Conversation {
        let ms = |a: Option<i64>, b: Option<i64>| Some(b?.saturating_sub(a?) as f64 / 1000.0);
        let (outcome, weight) = self.outcome();
        let [client, server] = self.sides.clone();
        Conversation {
            id,
            protocol: self.name.clone(),
            client,
            server,
            translated: self.translated.clone(),
            first: self.first,
            last: self.last,
            handshake: ms(self.syn, self.answered),
            response: ms(self.asked, self.replied),
            outcome,
            weight,
            about: self.about.clone(),
        }
    }
}

/// A search made of words that must all match: an address or network on
/// either side, a port, a protocol, `syn`, `reset`, `repeated`, or any text of
/// the summary. `!` in front of a word turns it round, `#4` is a conversation,
/// and quotes make a text of anything.
#[derive(Debug)]
struct Filter(Vec<(bool, Term)>);

#[derive(Debug)]
enum Term {
    Address(IpSet),
    Port(u16),
    Protocol(u8),
    Flag(u8),
    Repeated,
    Conversation(u32),
    Text(String),
}

impl Filter {
    fn parse(text: &str) -> Result<Self> {
        let mut out = Vec::new();
        for (i, part) in text.split('"').enumerate() {
            // Every second part stood between quotes.
            if i % 2 == 1 && !part.is_empty() {
                out.push((true, Term::Text(part.to_lowercase())));
            }
        }
        for word in text.split('"').step_by(2).flat_map(str::split_whitespace) {
            let (keep, word) = word.strip_prefix('!').map_or((true, word), |w| (false, w));
            let lower = word.to_lowercase();
            let bad = || ToolError::Input(format!("\"{word}\" cannot be searched for"));
            let term = match lower.as_str() {
                "tcp" | "udp" | "icmp" | "icmpv6" | "esp" | "gre" | "ospf" => {
                    Term::Protocol(vertex_net::proto_number(&lower).unwrap_or(58))
                }
                "syn" => Term::Flag(SYN),
                "fin" => Term::Flag(FIN),
                "rst" | "reset" => Term::Flag(RST),
                "repeated" | "retransmission" => Term::Repeated,
                w if w.starts_with('#') => Term::Conversation(w[1..].parse().map_err(|_| bad())?),
                w => match (w.parse::<u16>(), IpSet::parse(w)) {
                    (Ok(port), _) => Term::Port(port),
                    (_, Ok(set)) if w != "any" => Term::Address(set),
                    _ => Term::Text(lower.clone()),
                },
            };
            out.push((keep, term));
        }
        Ok(Self(out))
    }

    fn matches(&self, c: &Capture, i: usize) -> bool {
        let p = &c.packets[i];
        self.0.iter().all(|(keep, term)| {
            let hit = match term {
                Term::Address(set) => [p.source, p.target].into_iter().flatten().any(|ip| set.contains(ip)),
                Term::Port(n) => p.source_port == *n || p.target_port == *n,
                Term::Protocol(n) => p.protocol == *n && p.source.is_some(),
                Term::Flag(f) => p.protocol == 6 && p.has(*f),
                Term::Repeated => c.repeated[i],
                Term::Conversation(n) => c.owner[i] == *n,
                Term::Text(t) => p.summary(&c.file).to_lowercase().contains(t),
            };
            hit == *keep
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use etherparse::PacketBuilder;

    /// Packets with their time in milliseconds, as a pcap file.
    pub(super) fn pcap(packets: &[(i64, Vec<u8>)]) -> Vec<u8> {
        let mut out = [
            0xa1b2_c3d4u32.to_le_bytes(),
            [2, 0, 4, 0],
            [0; 4],
            [0; 4],
            65535u32.to_le_bytes(),
            1u32.to_le_bytes(),
        ]
        .concat();
        for (ms, p) in packets {
            for n in [
                (1_700_000_000 + ms / 1000) as u32,
                (ms % 1000 * 1000) as u32,
                p.len() as u32,
                p.len() as u32,
            ] {
                out.extend(n.to_le_bytes());
            }
            out.extend(p);
        }
        out
    }

    pub(super) type Port = ([u8; 4], u16);

    pub(super) fn tcp(from: Port, to: Port, flags: u8, seq: u32, ack: u32, data: &[u8]) -> Vec<u8> {
        let mut b =
            PacketBuilder::ethernet2([2; 6], [4; 6]).ipv4(from.0, to.0, 64).tcp(from.1, to.1, seq, 1000);
        if flags & SYN != 0 {
            b = b.syn();
        }
        if flags & FIN != 0 {
            b = b.fin();
        }
        if flags & RST != 0 {
            b = b.rst();
        }
        if flags & ACK != 0 {
            b = b.ack(ack);
        }
        let mut out = Vec::new();
        b.write(&mut out, data).unwrap();
        out
    }

    fn udp(from: Port, to: Port, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        PacketBuilder::ethernet2([2; 6], [4; 6])
            .ipv4(from.0, to.0, 64)
            .udp(from.1, to.1)
            .write(&mut out, data)
            .unwrap();
        out
    }

    const C: Port = ([10, 0, 0, 5], 50_000);
    const S: Port = ([192, 0, 2, 1], 80);

    #[test]
    fn times_may_be_anything() {
        use file::tests::block;
        let mut f =
            block(0x0a0d_0d0a, &[0x4d, 0x3c, 0x2b, 0x1a, 1, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255]);
        for offset in [i64::MAX, i64::MIN] {
            let mut body = vec![1, 0, 0, 0, 0, 0, 4, 0, 9, 0, 1, 0, 0, 0, 0, 0, 14, 0, 8, 0];
            body.extend(offset.to_le_bytes());
            f.extend(block(1, &body));
        }
        let other = ([192, 0, 2, 99], 80);
        let packets = [
            (0u32, tcp(C, S, SYN, 100, 0, b"")),
            (1, tcp(other, C, SYN | ACK, 500, 101, b"")),
            (1, tcp(C, S, ACK, 101, 501, b"GET / HTTP/1.1\r\n\r\n")),
            (0, tcp(other, C, ACK, 501, 119, b"HTTP/1.1 200 OK\r\n\r\n")),
        ];
        for (interface, p) in packets {
            let mut body = [interface.to_le_bytes(), [0; 4], [0; 4]].concat();
            body.extend((p.len() as u32).to_le_bytes());
            body.extend((p.len() as u32).to_le_bytes());
            body.extend(p);
            f.extend(block(6, &body));
        }
        let c = Capture::read(f).unwrap();
        assert_eq!((c.summary().packets, c.packets("", 0, 10).unwrap().total), (4, 4));
    }

    #[test]
    fn many_halves_are_joined_in_no_time() {
        let mut packets = Vec::new();
        for n in 0..20_000u32 {
            let client = ([10, 1, (n >> 8) as u8, n as u8], 40_000);
            // The answers come from the address before translation.
            packets.push((i64::from(n), tcp(client, S, SYN, n * 7, 0, b"")));
            packets.push((i64::from(n) + 5, tcp(([10, 9, 9, 9], 80), client, SYN | ACK, 1, n * 7 + 1, b"")));
        }
        packets.sort_by_key(|p| p.0);
        let c = Capture::read(pcap(&packets)).unwrap();
        assert_eq!(c.conversations().len(), 20_000);
    }

    #[test]
    fn conversations_are_judged() {
        let c2 = (C.0, 50_001);
        let c3 = (C.0, 50_002);
        let file = pcap(&[
            (0, tcp(C, S, SYN, 100, 0, b"")),
            (20, tcp(S, C, SYN | ACK, 500, 101, b"")),
            (21, tcp(C, S, ACK, 101, 501, b"")),
            (22, tcp(C, S, ACK, 101, 501, b"GET / HTTP/1.1\r\n\r\n")),
            (90, tcp(S, C, ACK, 501, 119, b"HTTP/1.1 200 OK\r\n\r\n")),
            (300, tcp(S, C, ACK, 501, 119, b"HTTP/1.1 200 OK\r\n\r\n")),
            (310, tcp(C, S, FIN | ACK, 119, 520, b"")),
            (311, tcp(S, C, FIN | ACK, 520, 120, b"")),
            // Refused and never answered.
            (400, tcp(c2, S, SYN, 7, 0, b"")),
            (401, tcp(S, c2, RST | ACK, 0, 8, b"")),
            (500, tcp(c3, S, SYN, 9, 0, b"")),
            (1500, tcp(c3, S, SYN, 9, 0, b"")),
            // The same port again is a new conversation.
            (2000, tcp(C, S, SYN, 90_000, 0, b"")),
        ]);
        let c = Capture::read(file).unwrap();
        let all: Vec<(&str, Weight)> =
            c.conversations().iter().map(|c| (c.outcome.as_str(), c.weight)).collect();
        assert_eq!(
            all,
            [
                ("Closed", Weight::Note),
                ("Refused", Weight::Problem),
                ("No answer (2 tries)", Weight::Problem),
                ("No answer", Weight::Problem)
            ]
        );
        let first = &c.conversations()[0];
        assert_eq!((first.handshake, first.response, first.server.repeated), (Some(20.0), Some(68.0), 1));
        assert_eq!(
            (first.about.as_str(), first.client.port, first.server.port),
            ("GET / HTTP/1.1", 50_000, 80)
        );
        assert_eq!(c.packets("repeated", 0, 10).unwrap().total, 2);
        assert_eq!(c.packets("10.0.0.0/8 80 syn !#0", 0, 10).unwrap().total, 4);
        assert_eq!(c.packets("tcp \"HTTP/1.1 200\"", 0, 1).unwrap().lines[0].number, 5);
        assert!(c.packets("#x", 0, 1).is_err());
        let said = c.stream(0, 1000);
        assert_eq!(said.len(), 2);
        assert!(said[0].0 && said[1].1.starts_with("HTTP/1.1 200 OK"));
        let s = c.summary();
        assert_eq!((s.packets, s.conversations, s.protocols[0].0.as_str()), (13, 4, "tcp"));
        assert!(
            s.remarks.iter().any(|r| r.text == "No answer: tcp 192.0.2.1:80, 2 times"),
            "{:?}",
            s.remarks
        );
    }

    #[test]
    fn translated_halves_are_joined() {
        let n = ([198, 51, 100, 9], 1025);
        let dns = |id: u8| [0, id, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        let c = Capture::read(pcap(&[
            (0, tcp(C, S, SYN, 100, 0, b"")),
            (20, tcp(S, n, SYN | ACK, 500, 101, b"")),
            (21, tcp(C, S, ACK, 101, 501, b"GET / HTTP/1.1\r\n\r\n")),
            (90, tcp(S, n, ACK, 501, 119, b"HTTP/1.1 200 OK\r\n\r\n")),
            // Two clients ask the same server. The numbers tell their answers apart.
            (100, udp(C, (S.0, 53), &dns(7))),
            (101, udp(([10, 0, 0, 6], 5000), (S.0, 53), &dns(8))),
            (110, udp((S.0, 53), (n.0, 2002), &dns(8))),
            (111, udp((S.0, 53), (n.0, 2001), &dns(7))),
            // Somebody goes on although no answer is in the capture.
            (200, tcp((C.0, 6000), S, SYN, 700, 0, b"")),
            (221, tcp((C.0, 6000), S, ACK, 701, 1, b"hello")),
            (300, tcp(S, (n.0, 9), SYN | ACK, 5, 6, b"")),
        ]))
        .unwrap();
        let all: Vec<_> = c
            .conversations()
            .iter()
            .map(|c| (c.client.packets, c.server.packets, c.outcome.as_str(), c.translated.as_deref()))
            .collect();
        assert_eq!(
            all,
            [
                (2, 2, "Open", Some("answers go to 198.51.100.9:1025")),
                (1, 1, "", Some("answers go to 198.51.100.9:2001")),
                (1, 1, "", Some("answers go to 198.51.100.9:2002")),
                (2, 0, "Answers not captured", None),
                (0, 1, "Requests not captured", None),
            ]
        );
        assert_eq!(c.conversations()[0].handshake, Some(20.0));
        assert_eq!(c.packets("#0", 0, 10).unwrap().total, 4);
        assert_eq!(c.stream(0, 1000).len(), 2);
        // An answer from another address than the one that was asked.
        let real = ([10, 9, 9, 9], 8080);
        let c = Capture::read(pcap(&[
            (0, tcp(C, S, SYN, 100, 0, b"")),
            (5, tcp(real, C, RST | ACK, 0, 101, b"")),
        ]))
        .unwrap();
        assert_eq!(c.conversations().len(), 1);
        let one = &c.conversations()[0];
        assert_eq!((one.outcome.as_str(), one.weight), ("Refused", Weight::Problem));
        assert_eq!(one.translated.as_deref(), Some("answers come from 10.9.9.9:8080"));
    }

    #[test]
    fn unreachable_services_are_named() {
        let ask = udp(C, (S.0, 53), b"question");
        let mut answer = Vec::new();
        PacketBuilder::ethernet2([2; 6], [4; 6])
            .ipv4([10, 0, 0, 1], C.0, 64)
            .icmpv4_raw(3, 13, [0; 4])
            .write(&mut answer, &ask[14..42])
            .unwrap();
        let c = Capture::read(pcap(&[(0, ask), (1, answer)])).unwrap();
        assert_eq!(c.conversations()[0].outcome, "Unreachable: forbidden by a filter (from 10.0.0.1)");
    }

    #[test]
    fn a_packet_is_taken_apart() {
        let c = Capture::read(pcap(&[(0, tcp(C, S, ACK, 5, 6, b"SSH-2.0-x\r\n"))])).unwrap();
        let d = c.packet(1).unwrap();
        let names: Vec<(&str, u32, u32)> =
            d.layers.iter().map(|l| (l.name.as_str(), l.start, l.end)).collect();
        assert_eq!(names, [("Ethernet", 0, 14), ("IPv4", 14, 34), ("TCP", 34, 54), ("Payload", 54, 65)]);
        assert_eq!(d.layers[3].fields[1].1, "SSH-2.0-x");
        assert!(c.packet(0).is_none() && c.packet(2).is_none());
    }

    #[test]
    fn damaged_packets_do_no_harm() {
        let whole = tcp(C, S, ACK, 5, 6, b"\x16\x03\x01\x00\xff\x01\x00\x00\xfb");
        let mut seed = 1u32;
        let mut packets = Vec::new();
        for n in 0..whole.len() {
            packets.push((n as i64, whole[..n].to_vec()));
            let mut bent = whole.clone();
            for _ in 0..4 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = seed as usize % bent.len();
                bent[at] = (seed >> 16) as u8;
            }
            packets.push((n as i64, bent));
        }
        let c = Capture::read(pcap(&packets)).unwrap();
        assert_eq!(c.packets("", 0, 2000).unwrap().lines.len(), packets.len());
        for n in 1..=packets.len() as u32 {
            assert!(c.packet(n).is_some());
        }
    }
}
