//! A session as people write it: `10.1.1.5 -> 8.8.8.8:443 ssl`.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;
use ts_rs::TS;
use vertex_net::{proto_name, proto_number};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Packet {
    pub source: IpAddr,
    pub destination: IpAddr,
    pub protocol: u8,
    /// Zero for protocols without ports.
    pub port: u16,
    #[serde(default)]
    pub application: Option<String>,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    /// Worked out from routing when absent.
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PacketError {
    #[error("write a session as `10.1.1.5 -> 8.8.8.8:443 ssl`")]
    Shape,
    #[error("‘{0}’ is not an IP address")]
    Address(String),
    #[error("‘{0}’ is not a port")]
    Port(String),
    #[error("‘{0}’ is given twice")]
    Twice(&'static str),
}

/// `10.0.0.1`, `10.0.0.1:443`, `10.0.0.1:443/udp`, `[2001:db8::1]:443`, `10.0.0.1/icmp`.
fn endpoint(text: &str) -> Result<(IpAddr, Option<u16>, Option<u8>), PacketError> {
    let bad = || PacketError::Address(text.to_owned());
    let (rest, protocol) = match text.rsplit_once('/') {
        Some((rest, p)) => (rest, Some(proto_number(p).ok_or_else(bad)?)),
        None => (text, None),
    };
    if let Ok(ip) = rest.parse() {
        return Ok((ip, None, protocol));
    }
    let (host, port) = rest.rsplit_once(':').ok_or_else(bad)?;
    let host = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    let port = port.parse().map_err(|_| PacketError::Port(port.to_owned()))?;
    Ok((host.parse().map_err(|_| bad())?, Some(port), protocol))
}

impl FromStr for Packet {
    type Err = PacketError;

    fn from_str(text: &str) -> Result<Self, PacketError> {
        let (left, right) =
            ["->", "→", " to "].iter().find_map(|arrow| text.split_once(arrow)).ok_or(PacketError::Shape)?;
        let mut left = left.split_whitespace();
        let mut right = right.split_whitespace();
        let (source, _, _) = endpoint(left.next().ok_or(PacketError::Shape)?)?;
        let (destination, port, protocol) = endpoint(right.next().ok_or(PacketError::Shape)?)?;
        let mut out = Self {
            source,
            destination,
            protocol: protocol.unwrap_or(6),
            port: port.unwrap_or(0),
            application: None,
            user: None,
            category: None,
            from: None,
            to: None,
        };
        let mut protocol = protocol;
        let mut port = port;
        for word in left.chain(right) {
            let (slot, name, value) = match word.split_once('=') {
                Some(("from", v)) => (&mut out.from, "from", v),
                Some(("to", v)) => (&mut out.to, "to", v),
                Some(("user", v)) => (&mut out.user, "user", v),
                Some(("category" | "url", v)) => (&mut out.category, "category", v),
                Some(("app" | "application", v)) => (&mut out.application, "application", v),
                Some(("port", v)) => {
                    port = Some(v.parse().map_err(|_| PacketError::Port(v.to_owned()))?);
                    continue;
                }
                _ => {
                    // `443`, `tcp`, `udp/53` and `ssl` can each stand alone.
                    if let Some((p, n)) = word.split_once('/')
                        && let Some(number) = proto_number(p)
                    {
                        protocol = Some(number);
                        port = Some(n.parse().map_err(|_| PacketError::Port(n.to_owned()))?);
                        continue;
                    }
                    if let Ok(n) = word.parse() {
                        port = Some(n);
                        continue;
                    }
                    if matches!(word, "tcp" | "udp" | "sctp" | "gre" | "esp" | "icmp6") {
                        protocol = proto_number(word);
                        continue;
                    }
                    (&mut out.application, "application", word)
                }
            };
            if slot.is_some() {
                return Err(PacketError::Twice(name));
            }
            *slot = Some(value.to_owned());
        }
        // Naming ICMP as the application implies the protocol.
        let icmp = matches!(out.application.as_deref(), Some("ping" | "icmp" | "traceroute"));
        let default = if icmp && port.is_none() { if destination.is_ipv6() { 58 } else { 1 } } else { 6 };
        out.protocol = protocol.unwrap_or(default);
        out.port = port.unwrap_or(0);
        Ok(out)
    }
}

impl fmt::Display for Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> ", self.source)?;
        match (self.port, self.destination) {
            (0, ip) => write!(f, "{ip}/{}", proto_name(self.protocol))?,
            (port, IpAddr::V6(ip)) => write!(f, "[{ip}]:{port}/{}", proto_name(self.protocol))?,
            (port, ip) => write!(f, "{ip}:{port}/{}", proto_name(self.protocol))?,
        }
        if let Some(app) = &self.application {
            write!(f, " {app}")?;
        }
        for (key, value) in
            [("from", &self.from), ("to", &self.to), ("user", &self.user), ("category", &self.category)]
        {
            if let Some(v) = value {
                write!(f, " {key}={v}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_ways_people_write_it() {
        let p: Packet = "10.1.1.5 -> 8.8.8.8:443 ssl".parse().unwrap();
        assert_eq!((p.protocol, p.port, p.application.as_deref()), (6, 443, Some("ssl")));
        let p: Packet = "10.1.1.5 to 8.8.8.8 udp/53 dns from=trust user=corp\\amy".parse().unwrap();
        assert_eq!((p.protocol, p.port), (17, 53));
        assert_eq!((p.from.as_deref(), p.user.as_deref()), (Some("trust"), Some("corp\\amy")));
        let p: Packet = "2001:db8::1 -> [2001:db8::2]:22".parse().unwrap();
        assert_eq!((p.port, p.destination.is_ipv6()), (22, true));
        let p: Packet = "10.0.0.1 -> 10.0.0.2 ping".parse().unwrap();
        assert_eq!((p.protocol, p.port), (1, 0));
        let p: Packet = "10.0.0.1 → 10.0.0.2 3389 tcp".parse().unwrap();
        assert_eq!((p.protocol, p.port), (6, 3389));
    }

    #[test]
    fn printing_and_reading_agree() {
        for text in [
            "10.1.1.5 -> 8.8.8.8:443/tcp ssl from=trust to=untrust user=a category=b",
            "2001:db8::1 -> [2001:db8::2]:53/udp dns",
            "10.1.1.5 -> 8.8.8.8/icmp ping",
        ] {
            let p: Packet = text.parse().unwrap();
            assert_eq!(p.to_string(), text);
            assert_eq!(p.to_string().parse::<Packet>().unwrap(), p);
        }
    }

    #[test]
    fn explains_what_is_wrong() {
        let error = |t: &str| t.parse::<Packet>().unwrap_err();
        assert_eq!(error("10.1.1.5 8.8.8.8"), PacketError::Shape);
        assert_eq!(error("10.1.1 -> 8.8.8.8"), PacketError::Address("10.1.1".into()));
        assert_eq!(error("10.1.1.1 -> 8.8.8.8:99999"), PacketError::Port("99999".into()));
        assert_eq!(error("10.1.1.1 -> 8.8.8.8:80 ssl dns"), PacketError::Twice("application"));
    }
}
