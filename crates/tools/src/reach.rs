//! Whether something can be reached, how fast, and over which path.

use crate::{Result, ToolError, dns, joined};
use ping_async::{IcmpEchoRequestor, IcmpEchoStatus};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;
use ts_rs::TS;

const WAIT: Duration = Duration::from_secs(2);

/// Every address of a host, IPv4 first.
pub async fn resolve(host: &str) -> Result<Vec<IpAddr>> {
    let host = host.trim().trim_matches(['[', ']']);
    if let Ok(ip) = host.parse() {
        return Ok(vec![ip]);
    }
    if host.is_empty() {
        return Err(ToolError::Input("Enter a name or an address".into()));
    }
    let found =
        tokio::net::lookup_host((host, 0)).await.map_err(|_| ToolError::Unresolved(host.to_owned()))?;
    let mut all: Vec<IpAddr> = found.map(|a| a.ip()).collect();
    all.sort();
    all.dedup();
    if all.is_empty() { Err(ToolError::Unresolved(host.to_owned())) } else { Ok(all) }
}

async fn first(host: &str) -> Result<IpAddr> {
    resolve(host).await.map(|a| a[0])
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub number: u32,
    pub from: String,
    /// `None` when nothing came back.
    pub milliseconds: Option<f64>,
    pub note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Reachability {
    pub address: String,
    pub sent: u32,
    pub received: u32,
    pub loss: f64,
    pub fastest: Option<f64>,
    pub median: Option<f64>,
    pub slowest: Option<f64>,
    /// Mean difference between one answer and the next.
    pub jitter: Option<f64>,
}

impl Reachability {
    fn of(address: IpAddr, replies: &[Reply]) -> Self {
        let times: Vec<f64> = replies.iter().filter_map(|r| r.milliseconds).collect();
        let mut sorted = times.clone();
        sorted.sort_by(f64::total_cmp);
        let steps: Vec<f64> = times.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        let sent = replies.len() as u32;
        Self {
            address: address.to_string(),
            sent,
            received: times.len() as u32,
            loss: 100.0 * (1.0 - times.len() as f64 / f64::from(sent.max(1))),
            fastest: sorted.first().copied(),
            median: sorted.get(sorted.len() / 2).copied(),
            slowest: sorted.last().copied(),
            jitter: (!steps.is_empty()).then(|| steps.iter().sum::<f64>() / steps.len() as f64),
        }
    }
}

async fn echo(target: IpAddr, ttl: Option<u8>) -> std::io::Result<(IpAddr, IcmpEchoStatus, f64)> {
    let request = IcmpEchoRequestor::new(target, None, ttl, Some(WAIT))?;
    let started = Instant::now();
    let reply = request.send().await?;
    // The system rounds to whole milliseconds, which hides everything nearby.
    let measured = started.elapsed().as_secs_f64() * 1000.0;
    Ok((reply.destination(), reply.status(), measured))
}

/// Why no echo request was sent. On Linux, a setting decides who may.
fn unsent(target: IpAddr, e: &std::io::Error) -> ToolError {
    if cfg!(target_os = "linux") && e.kind() == std::io::ErrorKind::PermissionDenied {
        let why = "this system does not let programs send echo requests. An administrator can allow it with \
                   the setting net.ipv4.ping_group_range. With a port, it works without";
        return ToolError::failed(target, why);
    }
    ToolError::failed(target, e)
}

/// Sends echo requests one after the other.
pub async fn ping(host: &str, count: u32, mut each: impl FnMut(&Reply)) -> Result<Reachability> {
    let target = first(host).await?;
    let mut replies = Vec::new();
    for number in 1..=count.clamp(1, 10_000) {
        let started = Instant::now();
        let (from, status, ms) = echo(target, None).await.map_err(|e| unsent(target, &e))?;
        let reply = Reply {
            number,
            from: from.to_string(),
            milliseconds: (status == IcmpEchoStatus::Success).then_some(ms),
            note: match status {
                IcmpEchoStatus::Success => String::new(),
                IcmpEchoStatus::TimedOut if from != target => "Time to live expired on the way".into(),
                IcmpEchoStatus::TimedOut => "No answer".into(),
                IcmpEchoStatus::Unreachable => "Cannot be reached".into(),
                IcmpEchoStatus::Unknown => "Unknown error".into(),
            },
        };
        each(&reply);
        replies.push(reply);
        if number < count {
            tokio::time::sleep(Duration::from_secs(1).saturating_sub(started.elapsed())).await;
        }
    }
    Ok(Reachability::of(target, &replies))
}

/// Opens connections to a port. Works where echo requests are blocked.
pub async fn connect(
    host: &str,
    port: u16,
    count: u32,
    mut each: impl FnMut(&Reply),
) -> Result<Reachability> {
    let target = first(host).await?;
    let mut replies = Vec::new();
    for number in 1..=count.clamp(1, 1000) {
        let started = Instant::now();
        let tried = timeout(WAIT, TcpStream::connect(SocketAddr::new(target, port))).await;
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        let (milliseconds, note) = match tried {
            Ok(Ok(_)) => (Some(ms), String::new()),
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
                (None, format!("Refused after {ms:.1} ms: the host answers, but not on this port"))
            }
            Ok(Err(e)) => (None, e.to_string()),
            Err(_) => (None, "No answer: something on the way may drop it".into()),
        };
        let reply = Reply { number, from: joined(&target.to_string(), port), milliseconds, note };
        each(&reply);
        replies.push(reply);
        if number < count {
            tokio::time::sleep(Duration::from_millis(500).saturating_sub(started.elapsed())).await;
        }
    }
    Ok(Reachability::of(target, &replies))
}

/// One router on the way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Hop {
    pub number: u8,
    pub address: Option<String>,
    pub name: Option<String>,
    /// One per try. `null` where nothing came back.
    pub milliseconds: Vec<Option<f64>>,
    pub target: bool,
}

/// Follows the path to a host. Hops are asked in groups, but reported in order.
pub async fn trace(host: &str, longest: u8, mut each: impl FnMut(&Hop)) -> Result<Vec<Hop>> {
    let target = first(host).await?;
    // Elsewhere, the answers of routers do not get through to us. To call them
    // silent would be wrong.
    if !cfg!(windows) {
        let why = "the routers on the way can only be seen on Windows. In a terminal, traceroute shows them";
        return Err(ToolError::failed(target, why));
    }
    let mut hops: Vec<Hop> = Vec::new();
    let numbers: Vec<u8> = (1..=longest.clamp(1, 64)).collect();
    let mut silent = 0;
    for group in numbers.chunks(6) {
        let probes = group.iter().map(|n| async move {
            let tries = futures::future::join_all((0..3).map(|_| echo(target, Some(*n)))).await;
            let answers: Vec<Option<(IpAddr, f64)>> = tries
                .into_iter()
                .map(|t| {
                    t.ok().filter(|(from, status, _)| *status == IcmpEchoStatus::Success || *from != target)
                })
                .map(|t| t.map(|(from, _, ms)| (from, ms)))
                .collect();
            let address = answers.iter().flatten().map(|(ip, _)| *ip).next();
            let name = match address {
                Some(ip) => dns::name_of(ip).await,
                None => None,
            };
            Hop {
                number: *n,
                address: address.map(|a| a.to_string()),
                name,
                milliseconds: answers.iter().map(|a| a.map(|(_, ms)| ms)).collect(),
                target: address == Some(target),
            }
        });
        for hop in futures::future::join_all(probes).await {
            each(&hop);
            silent = if hop.address.is_none() { silent + 1 } else { 0 };
            let end = hop.target;
            hops.push(hop);
            // After ten hops without an answer none will follow.
            if end || silent == 10 {
                return Ok(hops);
            }
        }
    }
    Ok(hops)
}

/// Wakes a sleeping computer by its hardware address.
pub fn wake(mac: &str, broadcast: &str) -> Result<()> {
    let digits: String = mac.chars().filter(char::is_ascii_hexdigit).collect();
    let bad = || ToolError::Input(format!("\"{mac}\" is not a hardware address"));
    if digits.len() != 12
        || mac.chars().any(|c| !c.is_ascii_hexdigit() && !matches!(c, ':' | '-' | '.' | ' '))
    {
        return Err(bad());
    }
    let bytes: Vec<u8> =
        (0..6).filter_map(|i| u8::from_str_radix(&digits[i * 2..i * 2 + 2], 16).ok()).collect();
    let target: IpAddr = match broadcast.trim() {
        "" => IpAddr::from([255, 255, 255, 255]),
        b => b.parse().map_err(|_| ToolError::Input(format!("\"{b}\" is not an address")))?,
    };
    let mut packet = vec![0xff; 6];
    packet.extend(bytes.iter().copied().cycle().take(96));
    let send = || -> std::io::Result<usize> {
        let s = UdpSocket::bind(("0.0.0.0", 0))?;
        s.set_broadcast(true)?;
        s.send_to(&packet, (target, 9))
    };
    send().map(|_| ()).map_err(|e| ToolError::failed(target, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn this_machine_answers() {
        let path = trace("127.0.0.1", 5, |_| {}).await;
        if cfg!(windows) {
            assert!(path.is_ok_and(|p| p.len() == 1 && p[0].target));
        } else {
            assert!(path.unwrap_err().to_string().contains("traceroute"));
        }
        let mut seen = 0;
        let r = match ping("127.0.0.1", 2, |_| seen += 1).await {
            // Not every Linux allows it.
            Err(e) if cfg!(target_os = "linux") => {
                return assert!(e.to_string().contains("ping_group_range"), "{e}");
            }
            r => r.unwrap(),
        };
        assert_eq!((r.sent, r.received, seen, r.loss), (2, 2, 2, 0.0));
        assert!(r.median.is_some_and(|m| m < 500.0));
    }

    #[tokio::test]
    async fn open_and_closed_ports_are_told_apart() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        assert_eq!(connect("127.0.0.1", port, 1, |_| {}).await.unwrap().received, 1);
        drop(l);
        let mut note = String::new();
        let r = connect("127.0.0.1", port, 1, |r| note.clone_from(&r.note)).await.unwrap();
        assert!(r.received == 0 && !note.is_empty(), "{note}");
    }

    #[test]
    fn hardware_addresses_are_checked() {
        for bad in ["", "02:00:00:00:00", "02:00:00:00:00:0g", "0200000000001", "02_00_00_00_00_01"] {
            assert!(matches!(wake(bad, ""), Err(ToolError::Input(_))), "{bad}");
        }
        for good in ["02:00:00:00:00:01", "0200.0000.0001", "02-00-00-00-00-01"] {
            assert!(wake(good, "127.0.0.1").is_ok(), "{good}");
        }
    }
}
