//! Packets as a firewall writes them down, at each of its four stages.
//!
//! The connections are those of the traffic model, so a capture shows the same
//! addresses, rules and translations as the logs. Some of them go wrong, each
//! in its own way.

use crate::noise::{hash, key, unit};
use crate::traffic::{Crossing, Flow, sample};
use etherparse::{IpHeaders, Ipv4Header, PacketBuilder, ip_number};
use std::net::{IpAddr, Ipv4Addr};

/// The files, in the order of the stages.
pub const FILES: [&str; 4] = ["rx.pcap", "fw.pcap", "tx.pcap", "drop.pcap"];

const RECEIVE: u8 = 1;
const FIREWALL: u8 = 2;
const TRANSMIT: u8 = 4;
const DROP: u8 = 8;
const PASSED: u8 = RECEIVE | FIREWALL | TRANSMIT;

/// What becomes of a connection.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Story {
    Fine,
    /// Packets are lost on the way and sent again.
    Lossy,
    /// The server is reached but never answers.
    Silent,
    Refused,
    Denied,
}

type End = (Ipv4Addr, u16);

struct Talk<'t> {
    /// Seconds since the capture began.
    at: f64,
    /// Client and server as they are, and as they are on the other side of
    /// the firewall.
    inside: [End; 2],
    outside: [End; 2],
    protocol: u8,
    /// Next sequence number of each side.
    next: [u32; 2],
    id: u16,
    stages: &'t mut [Vec<(f64, Vec<u8>)>; 4],
}

impl Talk<'_> {
    /// Writes a packet down at `stages`. Side 0 is the client.
    fn send(&mut self, side: usize, flags: &str, data: &[u8], stages: u8) {
        self.id = self.id.wrapping_add(1);
        let other = 1 - side;
        // Requests arrive with inside addresses and leave with outside ones.
        let (came, left) = if side == 0 { (self.inside, self.outside) } else { (self.outside, self.inside) };
        for (i, file) in self.stages.iter_mut().enumerate() {
            if stages & (1 << i) == 0 {
                continue;
            }
            let ends = if 1 << i == TRANSMIT { left } else { came };
            let (from, to) = (ends[side], ends[other]);
            let number = match self.protocol {
                1 => ip_number::ICMP,
                17 => ip_number::UDP,
                _ => ip_number::TCP,
            };
            let hops = 63 - u8::from(1 << i == TRANSMIT);
            let Ok(mut ip) = Ipv4Header::new(0, hops, number, from.0.octets(), to.0.octets()) else {
                continue;
            };
            ip.identification = self.id;
            ip.dont_fragment = true;
            let mac = |n: u64| {
                let h = hash(&[key("mac"), n]);
                [0x02, 0x1b, 0x17, (h >> 16) as u8, (h >> 8) as u8, h as u8]
            };
            let link =
                PacketBuilder::ethernet2(mac(side as u64 + 2 * i as u64), mac(other as u64 + 2 * i as u64));
            let packet = link.ip(IpHeaders::Ipv4(ip, Default::default()));
            let mut out = Vec::with_capacity(60 + data.len());
            let written = match self.protocol {
                1 if side == 0 => {
                    packet.icmpv4_echo_request(from.1, self.next[0] as u16).write(&mut out, data)
                }
                1 => packet.icmpv4_echo_reply(to.1, self.next[0] as u16).write(&mut out, data),
                17 => packet.udp(from.1, to.1).write(&mut out, data),
                _ => {
                    let mut tcp = packet.tcp(from.1, to.1, self.next[side], 64_240);
                    if flags.contains('S') {
                        tcp = tcp.syn();
                    }
                    if flags.contains('F') {
                        tcp = tcp.fin();
                    }
                    if flags.contains('R') {
                        tcp = tcp.rst();
                    }
                    if flags.contains('P') {
                        tcp = tcp.psh();
                    }
                    if flags.contains('A') {
                        tcp = tcp.ack(self.next[other]);
                    }
                    tcp.write(&mut out, data)
                }
            };
            if written.is_ok() {
                file.push((self.at + [0.0, 0.000_006, 0.000_021, 0.000_009][i], out));
            }
        }
    }

    fn advance(&mut self, side: usize, by: usize) {
        self.next[side] = self.next[side].wrapping_add(by as u32);
    }

    /// The same, and the side goes on from there.
    fn say(&mut self, side: usize, flags: &str, data: &[u8]) {
        self.send(side, flags, data, PASSED);
        self.advance(side, data.len() + usize::from(flags.contains(['S', 'F'])));
    }
}

/// The first message of a TLS client, with the name it asks for.
fn client_hello(name: &str, seed: u64) -> Vec<u8> {
    let long = |n: usize| (n as u16).to_be_bytes();
    let random: Vec<u8> = (0..4).flat_map(|i| hash(&[seed, i]).to_be_bytes()).collect();
    let n = name.len();
    let named = [&long(0)[..], &long(n + 5), &long(n + 3), &[0], &long(n), name.as_bytes()].concat();
    // TLS 1.3 and 1.2.
    let versions = [0, 43, 0, 5, 4, 3, 4, 3, 3];
    let extensions = [&named[..], &versions].concat();
    let ciphers = [0x13, 0x01, 0x13, 0x02, 0xc0, 0x2f, 0xc0, 0x30];
    let body = [
        &[3, 3][..],
        &random,
        &[0],
        &long(ciphers.len()),
        &ciphers,
        &[1, 0],
        &long(extensions.len()),
        &extensions,
    ]
    .concat();
    let message = [&[1, 0][..], &long(body.len()), &body].concat();
    [&[22, 3, 1][..], &long(message.len()), &message].concat()
}

fn record(kind: u8, length: usize, seed: u64) -> Vec<u8> {
    let mut out = vec![kind, 3, 3];
    out.extend((length as u16).to_be_bytes());
    out.extend((0..length as u64).map(|i| hash(&[seed, i / 8]).to_be_bytes()[(i % 8) as usize]));
    out
}

fn question(id: u16, name: &str) -> Vec<u8> {
    let mut out = [&id.to_be_bytes()[..], &[1, 0, 0, 1, 0, 0, 0, 0, 0, 0]].concat();
    for part in name.split('.') {
        out.push(part.len() as u8);
        out.extend(part.as_bytes());
    }
    out.extend([0, 0, 1, 0, 1]);
    out
}

fn answer(question: &[u8], address: Ipv4Addr) -> Vec<u8> {
    let mut out = question.to_vec();
    // An answer without an error, with one record.
    (out[2], out[3], out[7]) = (0x81, 0x80, 1);
    out.extend([0xc0, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4]);
    out.extend(address.octets());
    out
}

fn tell(t: &mut Talk<'_>, story: Story, flow: &Flow, name: &str, seed: u64) {
    let trip = 0.002 + 0.02 * unit(&[seed, 1]);
    match (story, flow.protocol) {
        (Story::Denied, protocol) => {
            let data = if protocol == 17 { question(seed as u16, name) } else { Vec::new() };
            // Nobody answers, so the client tries again, a little later each time.
            for wait in [0.0, 1.0, 2.0] {
                t.at += wait;
                t.send(0, "S", &data, RECEIVE | DROP);
            }
        }
        (Story::Silent, _) => {
            for wait in [0.0, 1.0, 2.0, 4.0] {
                t.at += wait;
                t.send(0, "S", &[], PASSED);
            }
        }
        (Story::Refused, _) => {
            t.say(0, "S", &[]);
            t.at += trip;
            t.send(1, "RA", &[], PASSED);
        }
        (_, 1) => {
            for n in 0..4 {
                t.next[0] = n + 1;
                t.send(0, "", &[0x61; 32], PASSED);
                t.at += trip;
                t.send(1, "", &[0x61; 32], PASSED);
                t.at += 1.0 - trip;
            }
        }
        (_, 17) => {
            let ask = question(seed as u16, name);
            t.send(0, "", &ask, PASSED);
            t.at += trip;
            t.send(1, "", &answer(&ask, Ipv4Addr::new(203, 0, 113, (seed % 200) as u8 + 20)), PASSED);
        }
        (story, _) => {
            t.say(0, "S", &[]);
            t.at += trip;
            t.say(1, "SA", &[]);
            t.at += 0.0004;
            t.say(0, "A", &[]);
            let clear = flow.application == "web-browsing";
            let ask = if clear {
                format!("GET /reports/latest HTTP/1.1\r\nHost: {name}\r\nAccept: */*\r\n\r\n").into_bytes()
            } else {
                client_hello(name, seed)
            };
            t.say(0, "PA", &ask);
            t.at += trip * 1.4;
            let first = if clear {
                b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 48211\r\n\r\n".to_vec()
            } else {
                let mut hello = record(22, 118, seed);
                hello[5] = 2;
                hello
            };
            t.say(1, "PA", &first);
            if !clear {
                t.at += 0.001;
                t.say(0, "PA", &record(23, 74, seed + 1));
                t.at += trip;
            }
            for n in 0..6 + seed % 14 {
                let data = record(23, 1380, seed + 10 + n);
                if story == Story::Lossy && n % 3 == 1 {
                    // It leaves the firewall but is lost behind it.
                    t.send(1, "A", &data, PASSED);
                    t.at += 0.21;
                }
                t.say(1, "A", &data);
                t.at += 0.0003;
                if n % 2 == 1 {
                    t.say(0, "A", &[]);
                    t.at += trip;
                }
            }
            t.say(0, "A", &[]);
            t.at += 0.3 + unit(&[seed, 2]);
            t.say(0, "FA", &[]);
            t.at += trip;
            t.say(1, "FA", &[]);
            t.at += 0.0004;
            t.say(0, "A", &[]);
        }
    }
}

fn four(ip: IpAddr) -> Option<Ipv4Addr> {
    match ip {
        IpAddr::V4(a) => Some(a),
        IpAddr::V6(_) => None,
    }
}

/// The four files of a capture that began `ago` seconds before `now`.
pub fn captures(
    device: &str,
    flows: &[Flow],
    crossings: &[Crossing],
    now: f64,
) -> Vec<(&'static str, Vec<u8>)> {
    let ago = 90.0;
    // The same capture for as long as somebody may look at it.
    let hour = (now / 3600.0).floor() as u64;
    let start = now - ago;
    let mut stages: [Vec<(f64, Vec<u8>)>; 4] = Default::default();
    let usable = |c: &&Crossing| matches!(flows[c.flow].protocol, 1 | 6) || flows[c.flow].port == 53;
    let mut chosen: Vec<&Crossing> = crossings.iter().filter(usable).collect();
    chosen.sort_by_key(|c| hash(&[key(device), hour, c.flow as u64]));
    // Stories are told by TCP connections, so there are always enough of them,
    // and the first are translated wherever the device translates at all.
    let allowed = || chosen.iter().copied().filter(|c| c.allowed);
    let (translated, plain): (Vec<_>, Vec<_>) = allowed()
        .filter(|c| flows[c.flow].protocol == 6)
        .partition(|c| c.source_nat.is_some() || c.destination_nat.is_some());
    let (first, more) = translated.split_at(translated.len().min(3));
    let connections = first.iter().chain(&plain).chain(more).copied().take(9);
    let others = allowed().filter(|c| flows[c.flow].protocol != 6).take(3);
    let denied = chosen.iter().copied().filter(|c| !c.allowed).take(3);
    for (n, c) in connections.chain(others).chain(denied).enumerate() {
        let flow = &flows[c.flow];
        let seed = hash(&[key(device), hour, n as u64]) >> 32;
        let s = sample(flow, c.flow, seed);
        let port = if flow.protocol == 1 { (seed % 60_000) as u16 } else { s.source_port };
        let shared = c.source_nat.is_some() && flow.protocol != 1;
        let outer = if shared { 1024 + (seed % 60_000) as u16 } else { port };
        let story = match (c.allowed, flow.protocol, n) {
            (false, ..) => Story::Denied,
            (_, 6, 2) => Story::Silent,
            (_, 6, 4) => Story::Refused,
            (_, 6, 1 | 7) => Story::Lossy,
            _ => Story::Fine,
        };
        let name = if flow.category.is_empty() {
            format!("host-{}.example.net", s.destination.octets()[3])
        } else {
            format!("site-{:02}.example.com", seed % 60)
        };
        let mut talk = Talk {
            at: start + n as f64 * 4.1 + unit(&[seed, 3]) * 3.0,
            inside: [(s.source, port), (s.destination, flow.port)],
            outside: [
                (c.source_nat.and_then(four).unwrap_or(s.source), outer),
                (c.destination_nat.and_then(four).unwrap_or(s.destination), flow.port),
            ],
            protocol: flow.protocol,
            next: [hash(&[seed, 4]) as u32, hash(&[seed, 5]) as u32],
            id: seed as u16,
            stages: &mut stages,
        };
        tell(&mut talk, story, flow, &name, seed);
    }
    FILES.into_iter().zip(stages).map(|(name, packets)| (name, pcap(packets))).collect()
}

/// Packets with their time in seconds since 1970, as a pcap file.
fn pcap(mut packets: Vec<(f64, Vec<u8>)>) -> Vec<u8> {
    packets.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    for n in [0xa1b2_c3d4u32, 0x0004_0002, 0, 0, 65_535, 1] {
        out.extend(n.to_le_bytes());
    }
    for (at, packet) in packets {
        let micro = (at.fract() * 1e6) as u32;
        for n in [at as u32, micro, packet.len() as u32, packet.len() as u32] {
            out.extend(n.to_le_bytes());
        }
        out.extend(packet);
    }
    out
}
