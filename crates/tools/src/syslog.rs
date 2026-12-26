//! Receives the logs that firewalls send, without a server in between.

use crate::{Result, ToolError};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::{Semaphore, broadcast};
use tokio::task::JoinSet;
use ts_rs::TS;
use vertex_panos::logs::LogEntry;

/// Senders over TCP at the same time, and how many of them from one address.
const SENDERS: usize = 64;
const EACH: usize = 8;
/// A sender over TCP that is silent for so long makes room for others.
const SILENCE: Duration = Duration::from_secs(30 * 60);
/// Longer messages are cut. Firewalls send far shorter ones.
const LONGEST: usize = 16 * 1024;
/// Memory that kept messages may take, whatever their number.
const MEMORY: usize = 512 << 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyslogMessage {
    pub number: u32,
    /// Milliseconds since 1970, by this computer's clock.
    pub at: i64,
    pub from: String,
    /// 0 is an emergency, 7 is for debugging.
    pub severity: u8,
    pub facility: u8,
    pub host: String,
    /// `traffic`, `threat` and so on. Empty for what no firewall sent.
    pub kind: String,
    pub text: String,
    /// The same names as in the log viewer.
    pub fields: LogEntry,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyslogStatus {
    pub address: String,
    pub received: u32,
    pub kept: u32,
    pub senders: Vec<(String, u32)>,
    pub kinds: Vec<(String, u32)>,
}

const TRAFFIC: &str = "receive_time serial type subtype - time_generated src dst natsrc natdst rule srcuser dstuser app \
    vsys from to inbound_if outbound_if logset - sessionid repeatcnt sport dport natsport natdport flags proto action";
const TRAFFIC_END: &str = "bytes bytes_sent bytes_received packets start elapsed category - seqno actionflags srcloc \
    dstloc - pkts_sent pkts_received session_end_reason - - - - vsys_name device_name action_source";
const THREAT_END: &str = "misc threatid category severity direction seqno actionflags srcloc dstloc - contenttype \
    pcap_id filedigest cloud url_idx user_agent filetype xff referer sender subject recipient reportid - - - - \
    vsys_name device_name";
const SYSTEM: &str = "receive_time serial type subtype - time_generated vsys eventid object - - module severity opaque \
    seqno actionflags - - - - vsys_name device_name";
const CONFIG: &str = "receive_time serial type subtype - time_generated host vsys cmd admin client result path \
    before-change-detail after-change-detail seqno actionflags";
const USERID: &str = "receive_time serial type subtype - time_generated vsys ip user datasourcename eventid repeatcnt \
    timeout beginport endport datasource datasourcetype seqno actionflags";
const GLOBALPROTECT: &str = "receive_time serial type subtype - time_generated vsys eventid stage auth_method \
    tunnel_type srcuser srcregion machinename public_ip public_ipv6 private_ip private_ipv6 hostid serialnumber \
    client_ver client_os client_os_ver repeatcnt reason error opaque status location login_duration connect_method \
    error_code portal seqno actionflags";
const DECRYPTION: &str = "- - - tls_version tls_keyxchg tls_enc tls_auth policy_name ec_curve err_index root_status \
    chain_status proxy_type cert_serial fingerprint - - cert_ver cert_size cn_len issuer_len rootcn_len sni_len \
    cert_flags cn issuer_cn root_cn sni error";

/// Splits a line of comma-separated values. Quotes inside quotes are doubled.
fn split(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    out.push(field);
    out
}

/// Names the fields of a log in the default format of PAN-OS.
fn fields(text: &str) -> Option<(String, LogEntry)> {
    let values = split(text);
    let kind = values.get(3)?;
    let names: Vec<&str> = match kind.as_str() {
        "TRAFFIC" => vec![TRAFFIC, TRAFFIC_END],
        "THREAT" => vec![TRAFFIC, THREAT_END],
        "DECRYPTION" => vec![TRAFFIC, DECRYPTION],
        "SYSTEM" => vec![SYSTEM],
        "CONFIG" => vec![CONFIG],
        "USERID" => vec![USERID],
        "GLOBALPROTECT" => vec![GLOBALPROTECT],
        // The four fields that every log starts with.
        "HIP-MATCH" | "HIPMATCH" | "CORRELATION" | "GTP" | "SCTP" | "AUTHENTICATION" | "TUNNEL" | "IPTAG" => {
            vec!["receive_time serial type subtype - time_generated"]
        }
        _ => return None,
    };
    // A threat log about an address is an own kind in the viewer.
    let subtype = values.get(4).map(String::as_str);
    let kind = match (kind.as_str(), subtype) {
        ("THREAT", Some("url")) => "url".to_owned(),
        ("THREAT", Some("wildfire")) => "wildfire".to_owned(),
        (k, _) => k.to_lowercase(),
    };
    let names = names.into_iter().flat_map(str::split_whitespace);
    let entries = names.zip(values.iter().skip(1)).filter(|(n, v)| *n != "-" && !v.is_empty());
    Some((kind, LogEntry(entries.map(|(n, v)| (n.to_owned(), v.clone())).collect())))
}

/// Reads one message in the old (RFC 3164) or the new (RFC 5424) form.
pub fn parse(raw: &str, from: IpAddr) -> SyslogMessage {
    let raw = raw.trim_end_matches(['\r', '\n', '\0']);
    let (priority, rest) = raw
        .strip_prefix('<')
        .and_then(|r| r.split_once('>'))
        .and_then(|(p, r)| Some((p.parse::<u8>().ok().filter(|p| *p < 192)?, r)))
        .unwrap_or((13, raw));
    let (host, text) = match rest.strip_prefix("1 ") {
        Some(new) => {
            // time host app process message data text
            let mut parts = new.splitn(6, ' ');
            let host = parts.nth(1).unwrap_or_default();
            let tail = parts.nth(3).unwrap_or_default();
            let tail = tail.strip_prefix("- ").or_else(|| tail.split_once("] ").map(|t| t.1)).unwrap_or(tail);
            (host, tail.trim_start_matches('\u{feff}'))
        }
        // `Dec 22 10:00:00 host text`, 16 characters up to the host.
        None => match rest.get(..16).zip(rest.get(16..)) {
            Some((time, tail)) if time.as_bytes()[3] == b' ' && time.as_bytes()[9] == b':' => {
                tail.split_once(' ').unwrap_or(("", tail))
            }
            _ => ("", rest),
        },
    };
    let (kind, fields) = fields(text).unwrap_or_default();
    SyslogMessage {
        number: 0,
        at: Timestamp::now().as_millisecond(),
        from: from.to_canonical().to_string(),
        severity: priority & 7,
        facility: priority >> 3,
        host: host.to_owned(),
        kind,
        text: text.to_owned(),
        fields,
    }
}

/// Roughly the memory a message takes.
fn weight(m: &SyslogMessage) -> usize {
    let text = |s: &str| size_of::<String>() + s.len();
    let fields: usize = m.fields.0.iter().map(|(k, v)| text(k) + text(v)).sum();
    size_of::<SyslogMessage>() + text(&m.text) + text(&m.host) + text(&m.from) + fields
}

#[derive(Default)]
struct Kept {
    messages: VecDeque<Arc<SyslogMessage>>,
    memory: usize,
    received: u32,
    senders: BTreeMap<String, u32>,
    kinds: BTreeMap<String, u32>,
}

/// Listens on UDP and TCP until it is dropped.
pub struct Listener {
    address: SocketAddr,
    kept: Arc<Mutex<Kept>>,
    news: broadcast::Sender<Arc<SyslogMessage>>,
    _work: JoinSet<()>,
}

struct Shared {
    kept: Arc<Mutex<Kept>>,
    news: broadcast::Sender<Arc<SyslogMessage>>,
    capacity: usize,
    memory: usize,
}

fn lock(kept: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    kept.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads on to the end of a line without keeping any of it.
async fn skip_line(s: &mut (impl AsyncBufRead + Unpin)) -> std::io::Result<()> {
    loop {
        let more = s.fill_buf().await?;
        let end = more.iter().position(|b| *b == b'\n');
        let n = end.map_or(more.len(), |i| i + 1);
        let over = end.is_some() || n == 0;
        s.consume(n);
        if over {
            return Ok(());
        }
    }
}

impl Shared {
    fn take(&self, raw: &str, from: IpAddr) {
        if raw.trim().is_empty() {
            return;
        }
        let end = (0..=raw.len().min(LONGEST)).rev().find(|i| raw.is_char_boundary(*i)).unwrap_or(0);
        let mut m = parse(&raw[..end], from);
        let mut k = lock(&self.kept);
        k.received = k.received.saturating_add(1);
        m.number = k.received;
        // Anybody can send from invented addresses, so the list has an end.
        if k.senders.len() < 1000 || k.senders.contains_key(&m.from) {
            let n = k.senders.entry(m.from.clone()).or_default();
            *n = n.saturating_add(1);
        }
        let kind = if m.kind.is_empty() { "other" } else { &m.kind };
        let n = k.kinds.entry(kind.to_owned()).or_default();
        *n = n.saturating_add(1);
        let m = Arc::new(m);
        k.memory += weight(&m);
        k.messages.push_back(m.clone());
        while k.messages.len() > self.capacity || (k.memory > self.memory && k.messages.len() > 1) {
            let Some(old) = k.messages.pop_front() else { break };
            k.memory -= weight(&old);
        }
        drop(k);
        // Fails only when nobody watches.
        let _ = self.news.send(m);
    }

    /// Messages over TCP are separated by line ends, or start with their length.
    async fn stream(&self, s: TcpStream, from: IpAddr) -> std::io::Result<()> {
        let mut s = BufReader::new(s);
        loop {
            let Ok(more) = tokio::time::timeout(SILENCE, s.fill_buf()).await else { return Ok(()) };
            let Some(first) = more?.first().copied() else { return Ok(()) };
            let mut line = Vec::new();
            if first.is_ascii_digit() {
                (&mut s).take(8).read_until(b' ', &mut line).await?;
                let size = std::str::from_utf8(&line).ok().and_then(|t| t.trim().parse::<usize>().ok());
                let Some(size) = size else { return Ok(()) };
                line.clear();
                (&mut s).take(size.min(LONGEST) as u64).read_to_end(&mut line).await?;
                let rest = size.saturating_sub(LONGEST) as u64;
                tokio::io::copy(&mut (&mut s).take(rest), &mut tokio::io::sink()).await?;
            } else {
                (&mut s).take(LONGEST as u64).read_until(b'\n', &mut line).await?;
                if line.len() == LONGEST && !line.ends_with(b"\n") {
                    skip_line(&mut s).await?;
                }
            }
            self.take(&String::from_utf8_lossy(&line), from);
        }
    }
}

impl Listener {
    /// Port 0 chooses a free one. The newest `capacity` messages are kept.
    pub async fn start(address: SocketAddr, capacity: usize) -> Result<Self> {
        let failed = |e: std::io::Error| {
            let why = match e.kind() {
                std::io::ErrorKind::AddrInUse => "Another program already uses this port".to_owned(),
                std::io::ErrorKind::PermissionDenied => "This port is reserved by the system".to_owned(),
                _ => e.to_string(),
            };
            ToolError::failed(address, why)
        };
        // The number the system picks for UDP can be taken for TCP.
        let mut tries = if address.port() == 0 { 20 } else { 1 };
        let (udp, address, tcp) = loop {
            let udp = UdpSocket::bind(address).await.map_err(failed)?;
            let chosen = udp.local_addr().map_err(failed)?;
            tries -= 1;
            match TcpListener::bind(chosen).await {
                Ok(tcp) => break (udp, chosen, tcp),
                Err(_) if tries > 0 => {}
                Err(e) => return Err(failed(e)),
            }
        };
        let kept = Arc::new(Mutex::new(Kept::default()));
        let news = broadcast::channel(4096).0;
        let shared = Arc::new(Shared {
            kept: kept.clone(),
            news: news.clone(),
            capacity: capacity.max(1),
            memory: MEMORY,
        });
        let mut work = JoinSet::new();
        let s = shared.clone();
        work.spawn(async move {
            let mut buffer = vec![0; 1 << 16];
            loop {
                match udp.recv_from(&mut buffer).await {
                    Ok((n, from)) => s.take(&String::from_utf8_lossy(&buffer[..n]), from.ip()),
                    // Windows reports an earlier unreachable receiver here. It means nothing.
                    Err(_) => tokio::time::sleep(Duration::from_millis(5)).await,
                }
            }
        });
        work.spawn(async move {
            let room = Arc::new(Semaphore::new(SENDERS));
            let mut senders = JoinSet::new();
            // How many connections each address has, by what they hold.
            let mut hosts: BTreeMap<IpAddr, Arc<()>> = BTreeMap::new();
            loop {
                while senders.try_join_next().is_some() {}
                hosts.retain(|_, h| Arc::strong_count(h) > 1);
                let Ok((stream, from)) = tcp.accept().await else {
                    // What is missing now may be there in a moment.
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let host = hosts.entry(from.ip().to_canonical()).or_default().clone();
                if Arc::strong_count(&host) > EACH + 1 {
                    continue;
                }
                let Ok(place) = room.clone().try_acquire_owned() else { continue };
                let s = shared.clone();
                senders.spawn(async move {
                    let _ = s.stream(stream, from.ip()).await;
                    drop((place, host));
                });
            }
        });
        Ok(Self { address, kept, news, _work: work })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Every message from now on.
    pub fn watch(&self) -> broadcast::Receiver<Arc<SyslogMessage>> {
        self.news.subscribe()
    }

    pub fn status(&self) -> SyslogStatus {
        let k = lock(&self.kept);
        let ranked = |m: &BTreeMap<String, u32>| {
            let mut v: Vec<(String, u32)> = m.iter().map(|(a, b)| (a.clone(), *b)).collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            v
        };
        SyslogStatus {
            address: self.address.to_string(),
            received: k.received,
            kept: k.messages.len() as u32,
            senders: ranked(&k.senders),
            kinds: ranked(&k.kinds),
        }
    }

    /// Newest first. All words of `search` must occur in the message.
    pub fn messages(&self, search: &str, kind: &str, limit: usize) -> Vec<Arc<SyslogMessage>> {
        let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
        let fits = |m: &&Arc<SyslogMessage>| {
            if !kind.is_empty() && m.kind != kind {
                return false;
            }
            let text = if words.is_empty() {
                String::new()
            } else {
                format!("{} {} {}", m.from, m.host, m.text).to_lowercase()
            };
            words.iter().all(|w| text.contains(w))
        };
        lock(&self.kept).messages.iter().rev().filter(fits).take(limit).cloned().collect()
    }

    pub fn clear(&self) {
        *lock(&self.kept) = Kept::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    const TRAFFIC_LOG: &str = "1,2026/12/22 10:00:00,0123456789,TRAFFIC,end,2561,2026/12/22 10:00:00,10.1.1.5,\
        8.8.8.8,198.51.100.1,8.8.8.8,\"Web, all\",lab\\ann,,ssl,vsys1,trust,untrust,ethernet1/2,ethernet1/1,default,\
        2026/12/22 10:00:00,4711,1,50000,443,3000,443,0x40001c,tcp,allow,5000,1000,4000,20,2026/12/22 09:59:00,45,\
        business-and-economy,0,7,0x0,10.0.0.0-10.255.255.255,United States,0,12,8,tcp-fin,0,0,0,0,,fw-1,from-policy";

    #[test]
    fn firewall_logs_get_their_names() {
        let m = parse(&format!("<14>Dec 22 10:00:00 fw-1 {TRAFFIC_LOG}"), "192.0.2.1".parse().unwrap());
        assert_eq!((m.severity, m.facility, m.host.as_str(), m.kind.as_str()), (6, 1, "fw-1", "traffic"));
        for (name, value) in [
            ("rule", "Web, all"),
            ("srcuser", "lab\\ann"),
            ("dport", "443"),
            ("action", "allow"),
            ("bytes_received", "4000"),
            ("session_end_reason", "tcp-fin"),
            ("device_name", "fw-1"),
        ] {
            assert_eq!(m.fields.get(name), Some(value), "{name}");
        }
        let new = format!("<134>1 2026-12-22T10:00:00Z fw-2 - - - - {TRAFFIC_LOG}");
        let m = parse(&new, "::ffff:192.0.2.1".parse().unwrap());
        assert_eq!((m.host.as_str(), m.from.as_str(), m.kind.as_str()), ("fw-2", "192.0.2.1", "traffic"));
        let url = TRAFFIC_LOG
            .replace("TRAFFIC,end", "THREAT,url")
            .replace("allow,5000,1000", "alert,\"a.example/x\",(9999)");
        assert_eq!(parse(&url, "192.0.2.1".parse().unwrap()).fields.get("misc"), Some("a.example/x"));
        assert_eq!(parse(&url, "192.0.2.1".parse().unwrap()).kind, "url");
    }

    #[test]
    fn other_messages_are_kept_as_they_are() {
        for raw in [
            "",
            "<",
            "<999>x",
            "<14>",
            "<14>Dec",
            "<14>1 ",
            "hello, world, a, TRAFFIC",
            "<14>Dec 22 é0:00:00 ünï",
        ] {
            let m = parse(raw, "192.0.2.1".parse().unwrap());
            assert!(raw.ends_with(&m.text), "{raw}");
        }
        assert_eq!(
            parse("<11>Dec 22 10:00:00 sw1 link down", "192.0.2.1".parse().unwrap()).text,
            "link down"
        );
    }

    #[tokio::test]
    async fn messages_arrive_over_both_protocols() {
        let l = Listener::start("127.0.0.1:0".parse().unwrap(), 3).await.unwrap();
        let mut news = l.watch();
        let u = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        u.send_to(b"<14>Dec 22 10:00:00 a first", l.address()).await.unwrap();
        news.recv().await.unwrap();
        let mut t = TcpStream::connect(l.address()).await.unwrap();
        t.write_all(
            b"<14>Dec 22 10:00:00 b second\n27 <14>Dec 22 10:00:00 c third<14>Dec 22 10:00:00 d fourth\n",
        )
        .await
        .unwrap();
        for host in ["b", "c", "d"] {
            let m = tokio::time::timeout(Duration::from_secs(5), news.recv()).await.unwrap().unwrap();
            assert_eq!(m.host, host);
        }
        assert_eq!((l.status().received, l.status().kept), (4, 3));
        assert_eq!(l.messages("THIRD", "", 10).len(), 1);
        assert!(l.messages("first", "", 10).is_empty() && l.messages("", "traffic", 10).is_empty());
        assert!(Listener::start(l.address(), 1).await.is_err());
        l.clear();
        assert_eq!(l.status().received, 0);
    }

    #[test]
    fn memory_has_an_end() {
        let s =
            Shared { kept: Arc::default(), news: broadcast::channel(4).0, capacity: 1000, memory: 100_000 };
        let from = "192.0.2.1".parse().unwrap();
        for n in 0..500 {
            s.take(&format!("<14>Dec 22 10:00:00 a {n} {}", "x".repeat(LONGEST * 3)), from);
        }
        let k = lock(&s.kept);
        assert!(k.memory <= 100_000 && k.messages.len() == 6, "{} in {}", k.messages.len(), k.memory);
        assert_eq!(k.memory, k.messages.iter().map(|m| weight(m)).sum::<usize>());
        assert!(k.messages.back().unwrap().text.starts_with("499 "));
    }

    #[tokio::test]
    async fn long_messages_are_cut_and_the_next_one_is_whole() {
        let l = Listener::start("127.0.0.1:0".parse().unwrap(), 10).await.unwrap();
        let mut news = l.watch();
        let mut t = TcpStream::connect(l.address()).await.unwrap();
        let long = format!("<14>Dec 22 10:00:00 a {}", "x".repeat(LONGEST * 2));
        t.write_all(format!("{long}\n<14>Dec 22 10:00:00 b short\n").as_bytes()).await.unwrap();
        t.write_all(format!("{} {long}<14>Dec 22 10:00:00 c short\n", long.len()).as_bytes()).await.unwrap();
        let mut seen = Vec::new();
        for _ in 0..4 {
            let m = tokio::time::timeout(Duration::from_secs(5), news.recv()).await.unwrap().unwrap();
            seen.push((m.host.clone(), m.text.len() > 10_000));
        }
        let want = [("a", true), ("b", false), ("a", true), ("c", false)];
        assert_eq!(seen, want.map(|(h, long)| (h.to_owned(), long)));

        // One address does not take all the places.
        let mut more = Vec::new();
        for _ in 0..EACH + 3 {
            more.push(TcpStream::connect(l.address()).await.unwrap());
        }
        for (n, s) in more.iter_mut().enumerate() {
            // Whoever has no place notices at some point.
            let _ = s.write_all(format!("<14>Dec 22 10:00:00 s{n} x\n").as_bytes()).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(l.status().received as usize, 4 + EACH - 1);
    }
}
