//! Which ports of which hosts accept connections. A plain connection is
//! opened and closed again, so nothing but what any client does is sent.

use crate::address::read_set;
use crate::{Result, ToolError, reach};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::time::timeout;
use ts_rs::TS;

const MOST_HOSTS: usize = 4096;
const MOST_PROBES: usize = 1 << 20;
const AT_ONCE: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
    /// Names, addresses, networks and ranges.
    pub hosts: String,
    /// `22, 80, 8000-8100`. Empty checks the common ones.
    pub ports: String,
    pub timeout_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenPort {
    pub address: String,
    pub port: u16,
    pub service: String,
    pub milliseconds: f64,
    /// What the service says on its own, such as its version.
    pub greeting: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub hosts: u32,
    pub probes: u32,
    pub open: Vec<OpenPort>,
    /// Refused, which proves that the host is there.
    pub closed: u32,
    /// Nothing came back, as when a firewall drops the packets.
    pub silent: u32,
    pub seconds: f64,
}

/// Ports worth a look, with the service usually found there.
const SERVICES: &[(u16, &str)] = &[
    (21, "ftp"),
    (22, "ssh"),
    (23, "telnet"),
    (25, "smtp"),
    (53, "dns"),
    (80, "http"),
    (88, "kerberos"),
    (110, "pop3"),
    (111, "rpcbind"),
    (135, "msrpc"),
    (139, "netbios"),
    (143, "imap"),
    (179, "bgp"),
    (389, "ldap"),
    (443, "https"),
    (445, "smb"),
    (465, "smtps"),
    (514, "syslog"),
    (587, "submission"),
    (593, "rpc over http"),
    (636, "ldaps"),
    (853, "dns over tls"),
    (993, "imaps"),
    (995, "pop3s"),
    (1433, "ms-sql"),
    (1521, "oracle"),
    (2049, "nfs"),
    (3128, "proxy"),
    (3268, "global catalog"),
    (3306, "mysql"),
    (3389, "rdp"),
    (3978, "panorama"),
    (5007, "user-id agent"),
    (5060, "sip"),
    (5432, "postgresql"),
    (5900, "vnc"),
    (5985, "winrm"),
    (5986, "winrm tls"),
    (6379, "redis"),
    (6514, "syslog tls"),
    (8000, "http"),
    (8080, "http"),
    (8443, "https"),
    (9100, "printer"),
    (9200, "elasticsearch"),
    (10_443, "https"),
    (27_017, "mongodb"),
    (28_443, "panorama software"),
];

pub fn service_name(port: u16) -> &'static str {
    SERVICES.iter().find(|(p, _)| *p == port).map_or("", |(_, n)| n)
}

pub fn read_ports(text: &str) -> Result<Vec<u16>> {
    let mut out = Vec::new();
    for p in text.split([',', ';', ' ', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let bad = || ToolError::Input(format!("\"{p}\" is not a port"));
        let (a, b) = p.split_once('-').unwrap_or((p, p));
        let (a, b): (u16, u16) = (a.trim().parse().map_err(|_| bad())?, b.trim().parse().map_err(|_| bad())?);
        if a == 0 || a > b {
            return Err(bad());
        }
        out.extend(a..=b);
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() { Ok(SERVICES.iter().map(|s| s.0).collect()) } else { Ok(out) }
}

/// The addresses to look at. Names are resolved, networks are counted out.
pub async fn read_hosts(text: &str) -> Result<Vec<IpAddr>> {
    let mut out = Vec::new();
    for word in text.split([',', ';', ' ', '\n', '\t']).map(str::trim).filter(|w| !w.is_empty()) {
        let Ok(set) = read_set(word) else {
            out.push(reach::resolve(word).await?[0]);
            continue;
        };
        if out.len() as f64 + set.count() > MOST_HOSTS as f64 {
            return Err(ToolError::Input(format!("At most {MOST_HOSTS} hosts can be checked at once")));
        }
        for net in set.cidrs() {
            let (first, last) = (net.first(), net.last());
            // Both ends of an IPv4 network are not hosts.
            let ends = net.width() == 32 && net.prefix_len() < 31;
            let mut ip = first;
            loop {
                if !(ends && (ip == first || ip == last)) {
                    out.push(ip);
                }
                if ip == last {
                    break;
                }
                ip = match ip {
                    IpAddr::V4(a) => IpAddr::V4((u32::from(a) + 1).into()),
                    IpAddr::V6(a) => IpAddr::V6((u128::from(a) + 1).into()),
                };
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() { Err(ToolError::Input("Enter at least one host".into())) } else { Ok(out) }
}

/// Printable beginning of what a service says first.
async fn greeting(mut s: TcpStream) -> Option<String> {
    let mut b = [0; 160];
    let n = timeout(Duration::from_millis(400), s.read(&mut b)).await.ok()?.ok()?;
    let text: String = String::from_utf8_lossy(&b[..n]).chars().filter(|c| !c.is_control()).collect();
    Some(text.trim().to_owned()).filter(|t| t.len() > 2)
}

/// Checks every port of every host. Dropping the future stops the scan.
pub async fn scan(
    request: &ScanRequest,
    progress: impl Fn(u32, u32),
    found: impl Fn(&OpenPort),
) -> Result<ScanSummary> {
    let (hosts, ports) = (read_hosts(&request.hosts).await?, read_ports(&request.ports)?);
    let total = hosts.len() * ports.len();
    if total > MOST_PROBES {
        return Err(ToolError::Input("That is too much for one scan. Use fewer hosts or ports.".into()));
    }
    let wait = Duration::from_millis(u64::from(request.timeout_ms.clamp(50, 10_000)));
    let started = Instant::now();
    let (closed, silent, done) = (AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0));
    // Port by port, so that no single host gets everything at once.
    let probes = (0..total).map(|i| (hosts[i % hosts.len()], ports[i / hosts.len()]));
    let results = futures::stream::iter(probes).map(|(address, port)| {
        let (closed, silent) = (&closed, &silent);
        async move {
            let begun = Instant::now();
            match timeout(wait, TcpStream::connect(SocketAddr::new(address, port))).await {
                Ok(Ok(s)) => {
                    let milliseconds = begun.elapsed().as_secs_f64() * 1000.0;
                    let greeting = greeting(s).await;
                    let service = service_name(port).to_owned();
                    return Some(OpenPort {
                        address: address.to_string(),
                        port,
                        service,
                        milliseconds,
                        greeting,
                    });
                }
                Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
                    closed.fetch_add(1, Ordering::Relaxed)
                }
                _ => silent.fetch_add(1, Ordering::Relaxed),
            };
            None
        }
    });
    let mut open = Vec::new();
    let mut results = std::pin::pin!(results.buffer_unordered(AT_ONCE));
    while let Some(r) = results.next().await {
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n % 64 == 0 || n as usize == total {
            progress(n, total as u32);
        }
        if let Some(p) = r {
            found(&p);
            open.push(p);
        }
    }
    open.sort_by_key(|p| (p.address.parse::<IpAddr>().ok(), p.port));
    Ok(ScanSummary {
        hosts: hosts.len() as u32,
        probes: total as u32,
        open,
        closed: closed.load(Ordering::Relaxed),
        silent: silent.load(Ordering::Relaxed),
        seconds: started.elapsed().as_secs_f64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    #[tokio::test]
    async fn finds_open_ports_and_their_greeting() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            s.write_all(b"SSH-2.0-Test\r\n").await.unwrap();
            tokio::time::sleep(Duration::from_secs(1)).await;
        });
        let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
        let request =
            ScanRequest { hosts: "127.0.0.1".into(), ports: format!("{port},{closed}"), timeout_ms: 3000 };
        let r = scan(&request, |_, _| {}, |_| {}).await.unwrap();
        assert_eq!((r.open.len(), r.open[0].port, r.closed + r.silent), (1, port, 1));
        assert_eq!(r.open[0].greeting.as_deref(), Some("SSH-2.0-Test"));
    }

    #[tokio::test]
    async fn requests_are_bounded() {
        assert_eq!(read_hosts("10.0.0.0/30, 10.0.0.9").await.unwrap().len(), 3);
        assert!(read_hosts("10.0.0.0/8").await.is_err() && read_hosts("2001:db8::/32").await.is_err());
        assert!(read_hosts(" ").await.is_err());
        assert_eq!(read_ports("80, 443 8000-8002").unwrap(), [80, 443, 8000, 8001, 8002]);
        assert!(read_ports("0").is_err() && read_ports("9-1").is_err() && read_ports("70000").is_err());
        assert!(read_ports("").unwrap().contains(&443));
    }
}
