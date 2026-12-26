use crate::error::Error;
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;

/// Where a device's management interface listens.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl FromStr for Endpoint {
    type Err = Error;

    /// Accepts `fw.example.com`, `10.0.0.1:4443`, `[2001:db8::1]` or a pasted URL.
    fn from_str(text: &str) -> Result<Self, Error> {
        let bad = || Error::Endpoint(text.trim().to_owned());
        let t = text.trim();
        let t = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")).unwrap_or(t);
        let t = t.split(['/', '?', '#']).next().unwrap_or_default();
        if t.parse::<std::net::Ipv6Addr>().is_ok() {
            return Ok(Self { host: t.to_owned(), port: 443 });
        }
        let (host, port) = match t.strip_prefix('[') {
            Some(rest) => {
                let (host, tail) = rest.split_once(']').ok_or_else(bad)?;
                host.parse::<std::net::Ipv6Addr>().map_err(|_| bad())?;
                (host, tail.strip_prefix(':'))
            }
            None => match t.rsplit_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (t, None),
            },
        };
        let port = match port {
            Some(p) => p.parse().ok().filter(|p| *p != 0).ok_or_else(bad)?,
            None => 443,
        };
        let name = |h: &str| {
            !h.is_empty()
                && h.len() <= 253
                && h.split('.').all(|l| {
                    !l.is_empty()
                        && l.len() <= 63
                        && l.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                })
        };
        if host.parse::<IpAddr>().is_err() && !name(host) {
            return Err(bad());
        }
        Ok(Self { host: host.to_ascii_lowercase(), port })
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v6 = self.host.contains(':');
        match (v6, self.port) {
            (false, 443) => f.write_str(&self.host),
            (false, p) => write!(f, "{}:{p}", self.host),
            (true, 443) => write!(f, "[{}]", self.host),
            (true, p) => write!(f, "[{}]:{p}", self.host),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_people_paste() {
        for (text, shown, port) in [
            ("fw.example.com", "fw.example.com", 443),
            (" https://FW.example.com/php/login.php ", "fw.example.com", 443),
            ("10.0.0.1:4443", "10.0.0.1:4443", 4443),
            ("2001:db8::1", "[2001:db8::1]", 443),
            ("[2001:db8::1]:8443", "[2001:db8::1]:8443", 8443),
        ] {
            let e: Endpoint = text.parse().unwrap();
            assert_eq!((e.to_string().as_str(), e.port), (shown, port), "{text}");
        }
        for text in ["", "a b", "10.0.0.1:0", "10.0.0.1:99999", "fw..example", "user@fw"] {
            assert!(text.parse::<Endpoint>().is_err(), "{text}");
        }
    }
}
