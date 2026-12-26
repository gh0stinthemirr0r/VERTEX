//! Comparing the four stages a PAN-OS firewall captures at.
//!
//! `receive` is what arrived, `firewall` what reached the session, `transmit`
//! what left and `drop` what was thrown away. The stages are separate files,
//! and address translation changes the packets between them, so packets are
//! recognised by what stays the same: sequence numbers, payload, IP id.

use super::packet::{ACK, Packet, RST, SYN};
use super::{Capture, End, end_name, ends};
use crate::certificate::Weight;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "CaptureStage")]
pub enum Stage {
    Receive,
    Firewall,
    Transmit,
    Drop,
}

/// Packets of one flow, towards the server and back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StageCount {
    pub there: u32,
    pub back: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StageFlow {
    pub protocol: String,
    pub client: String,
    pub server: String,
    /// The same flow after address translation, when it differs.
    pub translated: Option<String>,
    pub receive: StageCount,
    pub firewall: StageCount,
    pub transmit: StageCount,
    pub drop: StageCount,
    pub weight: Weight,
    pub verdict: String,
    /// What to look at next.
    pub advice: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StageReport {
    pub stages: Vec<Stage>,
    pub flows: Vec<StageFlow>,
    pub notes: Vec<String>,
}

/// What a packet keeps while it passes the firewall.
fn mark(p: &Packet) -> (u8, u32, u32, u16, u32, u64) {
    let tcp = p.protocol == 6;
    let (seq, ack) = if tcp { (p.sequence, p.acknowledged) } else { (u32::from(p.id), 0) };
    let kind = if tcp { u16::from(p.flags) } else { u16::from_be_bytes([p.kind.0, p.kind.1]) };
    (p.protocol, seq, ack, kind, p.payload, p.digest)
}

/// Both directions of a connection have the same key.
type Key = (u8, End, End);

fn key(p: &Packet) -> Key {
    let (a, b) = ends(p);
    if a <= b { (p.protocol, a, b) } else { (p.protocol, b, a) }
}

struct Flow {
    client: End,
    server: End,
    protocol: String,
    tcp: bool,
    counts: BTreeMap<Stage, StageCount>,
    /// Resets that left without having arrived.
    own_resets: u32,
    refused: bool,
    outside: Option<(End, End)>,
}

/// Who opened the connection, for every pair of addresses.
fn clients<'a>(packets: impl Iterator<Item = &'a Packet>) -> HashMap<Key, End> {
    let mut out: HashMap<Key, (End, bool)> = HashMap::new();
    for p in packets {
        let (from, to) = ends(p);
        let opening = p.protocol == 6 && p.has(SYN);
        let client = if opening && p.has(ACK) { to } else { from };
        let known = out.entry(key(p)).or_insert((client, opening));
        // A SYN is sure, the first packet seen is only likely.
        if opening && !known.1 {
            *known = (client, true);
        }
    }
    out.into_iter().map(|(k, (c, _))| (k, c)).collect()
}

/// `files` are the captures, each with the stage it was made at.
pub fn compare_stages(files: &[(Stage, &Capture)]) -> StageReport {
    let mut stages: Vec<Stage> = files.iter().map(|f| f.0).collect();
    stages.sort_unstable();
    stages.dedup();
    let mut all: Vec<(Stage, &Packet)> = files
        .iter()
        .flat_map(|(s, c)| c.packets.iter().map(|p| (*s, p)))
        .filter(|(_, p)| p.source.is_some())
        .collect();
    all.sort_by_key(|(s, p)| (p.raw.at, *s));

    let clients = clients(all.iter().map(|(_, p)| *p));
    let forward = |p: &Packet| clients.get(&key(p)) == Some(&ends(p).0);
    let before: HashMap<_, &Packet> =
        all.iter().filter(|(s, _)| *s != Stage::Transmit).map(|(_, p)| (mark(p), *p)).collect();

    // A packet that leaves with other addresses than it came with joins two
    // pairs of addresses into one flow. Requests show the original addresses
    // where they arrive, answers where they leave.
    let mut inside: HashMap<Key, (Key, bool)> = HashMap::new();
    for (_, p) in all.iter().filter(|(s, _)| *s == Stage::Transmit) {
        if let Some(came) = before.get(&mark(p)).filter(|came| key(came) != key(p)) {
            let (home, other) = if forward(came) { (key(came), key(p)) } else { (key(p), key(came)) };
            if !inside.contains_key(&home) {
                inside.entry(other).or_insert((home, forward(came) == forward(p)));
            }
        }
    }

    let mut order: Vec<Key> = Vec::new();
    let mut flows: HashMap<Key, Flow> = HashMap::new();
    for (stage, p) in &all {
        let (home, straight) = inside.get(&key(p)).copied().unwrap_or((key(p), true));
        let there = forward(p) == straight;
        let f = flows.entry(home).or_insert_with(|| {
            order.push(home);
            let client = clients.get(&home).copied().unwrap_or(home.1);
            let server = if client == home.1 { home.2 } else { home.1 };
            Flow {
                client,
                server,
                protocol: p.protocol_name(),
                tcp: p.protocol == 6,
                counts: BTreeMap::new(),
                own_resets: 0,
                refused: false,
                outside: None,
            }
        });
        if home != key(p) {
            let (from, to) = ends(p);
            f.outside = Some(if there { (from, to) } else { (to, from) });
        }
        let c = f.counts.entry(*stage).or_default();
        *(if there { &mut c.there } else { &mut c.back }) += 1;
        if p.protocol == 6 && p.has(RST) {
            f.refused |= !there && *stage == Stage::Receive;
            let arrived = !stages.contains(&Stage::Receive) || before.contains_key(&mark(p));
            f.own_resets += u32::from(*stage == Stage::Transmit && !arrived);
        }
    }
    let has = |s| stages.contains(&s);
    let mut out: Vec<StageFlow> = order.iter().filter_map(|k| flows.get(k)).map(|f| judge(f, &has)).collect();
    out.sort_by_key(|f| (std::cmp::Reverse(f.weight), std::cmp::Reverse(f.receive.there + f.receive.back)));

    let mut notes = Vec::new();
    for (s, why) in [
        (Stage::Receive, "Without the receive stage it is unknown what arrived at all."),
        (Stage::Transmit, "Without the transmit stage it is unknown what left the firewall."),
        (Stage::Drop, "Without the drop stage it is unknown what the firewall threw away."),
    ] {
        if !has(s) {
            notes.push(why.to_owned());
        }
    }
    if out
        .iter()
        .any(|f| f.translated.is_none() && f.receive.there > 0 && f.transmit == StageCount::default())
    {
        notes.push(
            "A capture filter must also contain the translated addresses, or packets after translation are missed."
                .to_owned(),
        );
    }
    notes.push(
        "Sessions in hardware are captured only in part. Turn session offload off while capturing."
            .to_owned(),
    );
    StageReport { stages, flows: out, notes }
}

fn judge(f: &Flow, has: &impl Fn(Stage) -> bool) -> StageFlow {
    let get = |s| f.counts.get(&s).copied().unwrap_or_default();
    let (receive, firewall, transmit, drop) =
        (get(Stage::Receive), get(Stage::Firewall), get(Stage::Transmit), get(Stage::Drop));
    let (rx, tx) = (has(Stage::Receive), has(Stage::Transmit));
    let (weight, verdict, advice) = if drop.there > 0 && transmit.there == 0 {
        (
            Weight::Problem,
            "The firewall drops it",
            "Run \"show counter global filter packet-filter yes delta yes severity drop\" to learn why.",
        )
    } else if f.own_resets > 0 {
        (
            Weight::Problem,
            "The firewall itself resets the connection",
            "A rule or a security profile with a reset action does this. Look in the traffic and threat logs.",
        )
    } else if rx && tx && receive.there > 0 && transmit.there == 0 {
        (
            Weight::Problem,
            "Arrives, but does not leave",
            "It is dropped without a trace in the capture, or leaves with an address that the filter does not know.",
        )
    } else if tx && rx && transmit.there > 0 && receive.back == 0 {
        (
            Weight::Problem,
            "Leaves, but nothing comes back",
            "The firewall did its part. Look at the way back from the server, and at the server itself.",
        )
    } else if rx && tx && receive.back > 0 && transmit.back == 0 {
        (
            Weight::Problem,
            "The answer arrives, but is not passed on",
            "Check that it arrives in the zone the request left through. Asymmetric routing ends here.",
        )
    } else if f.refused {
        (
            Weight::Warning,
            "The server refuses or ends it",
            "The firewall passes both directions. Look at the server.",
        )
    } else if drop.there + drop.back > 0 {
        (
            Weight::Warning,
            "Some packets are dropped",
            "Run \"show counter global filter packet-filter yes delta yes severity drop\" to learn why.",
        )
    } else if rx && receive.there == 0 && receive.back > 0 {
        (
            Weight::Warning,
            "Only the answers pass here",
            "The requests take another way, so sessions cannot be built.",
        )
    } else {
        let lost = receive.there.saturating_sub(transmit.there);
        if rx && tx && f.tcp && lost * 20 > receive.there && lost > 2 {
            (
                Weight::Warning,
                "Some packets do not leave",
                "Decryption also changes packets, which looks the same.",
            )
        } else {
            (Weight::Note, "Passes", "")
        }
    };
    StageFlow {
        protocol: f.protocol.clone(),
        client: end_name(f.client),
        server: end_name(f.server),
        translated: f.outside.map(|(c, s)| format!("{} to {}", end_name(c), end_name(s))),
        receive,
        firewall,
        transmit,
        drop,
        weight,
        verdict: verdict.to_owned(),
        advice: advice.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Port, pcap, tcp};
    use super::*;

    const C: Port = ([10, 0, 0, 5], 50_000);
    const S: Port = ([192, 0, 2, 1], 443);
    /// The client after translation.
    const N: Port = ([198, 51, 100, 9], 1025);

    fn run(files: &[(Stage, Vec<Vec<u8>>)]) -> StageReport {
        let read = |p: &Vec<Vec<u8>>| {
            Capture::read(pcap(&p.iter().map(|p| (0, p.clone())).collect::<Vec<_>>())).unwrap()
        };
        let read: Vec<(Stage, Capture)> = files.iter().map(|(s, p)| (*s, read(p))).collect();
        compare_stages(&read.iter().map(|(s, c)| (*s, c)).collect::<Vec<_>>())
    }

    #[test]
    fn translated_flows_are_followed() {
        let r = run(&[
            (
                Stage::Receive,
                vec![
                    tcp(C, S, SYN, 100, 0, b""),
                    tcp(S, N, SYN | ACK, 500, 101, b""),
                    tcp(C, S, ACK, 101, 501, b""),
                    tcp(C, S, ACK, 101, 501, b"hello"),
                    tcp(S, N, ACK, 501, 106, b"world"),
                ],
            ),
            (
                Stage::Transmit,
                vec![
                    tcp(N, S, SYN, 100, 0, b""),
                    tcp(S, C, SYN | ACK, 500, 101, b""),
                    tcp(N, S, ACK, 101, 501, b""),
                    tcp(N, S, ACK, 101, 501, b"hello"),
                    tcp(S, C, ACK, 501, 106, b"world"),
                ],
            ),
            (Stage::Drop, vec![]),
        ]);
        assert_eq!(r.flows.len(), 1, "{:#?}", r.flows);
        let f = &r.flows[0];
        assert_eq!((f.client.as_str(), f.server.as_str()), ("10.0.0.5:50000", "192.0.2.1:443"));
        assert_eq!(f.translated.as_deref(), Some("198.51.100.9:1025 to 192.0.2.1:443"));
        assert_eq!(
            (f.receive, f.transmit),
            (StageCount { there: 3, back: 2 }, StageCount { there: 3, back: 2 })
        );
        assert_eq!((f.verdict.as_str(), f.weight), ("Passes", Weight::Note));
    }

    #[test]
    fn the_place_of_loss_is_named() {
        let syn = |p| tcp(p, S, SYN, 100, 0, b"");
        let verdict = |files: &[(Stage, Vec<Vec<u8>>)]| {
            let r = run(files);
            assert_eq!(r.flows.len(), 1, "{:#?}", r.flows);
            r.flows[0].verdict.clone()
        };
        let (rx, tx, drop) = (Stage::Receive, Stage::Transmit, Stage::Drop);
        assert_eq!(
            verdict(&[(rx, vec![syn(C)]), (tx, vec![]), (drop, vec![syn(C)])]),
            "The firewall drops it"
        );
        assert_eq!(verdict(&[(rx, vec![syn(C)]), (tx, vec![])]), "Arrives, but does not leave");
        assert_eq!(verdict(&[(rx, vec![syn(C)]), (tx, vec![syn(N)])]), "Leaves, but nothing comes back");
        let back = tcp(S, N, SYN | ACK, 500, 101, b"");
        assert_eq!(
            verdict(&[(rx, vec![syn(C), back]), (tx, vec![syn(N)])]),
            "The answer arrives, but is not passed on"
        );
        // Nobody sent this reset to the firewall.
        let reset = tcp(S, C, RST | ACK, 0, 101, b"");
        assert_eq!(
            verdict(&[(rx, vec![syn(C)]), (tx, vec![reset])]),
            "The firewall itself resets the connection"
        );
        let refused = tcp(S, N, RST | ACK, 0, 101, b"");
        let passed = tcp(S, C, RST | ACK, 0, 101, b"");
        assert_eq!(
            verdict(&[(rx, vec![syn(C), refused]), (tx, vec![syn(N), passed])]),
            "The server refuses or ends it"
        );
    }
}
