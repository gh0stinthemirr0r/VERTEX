//! Opening a TCP connection to a name that has several addresses.

use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::timeout;

/// How long an address may take before the next one is tried as well.
const HEAD_START: Duration = Duration::from_millis(250);

/// Connects to whichever address of a host answers first. Names often have an
/// IPv6 address that leads nowhere, and trying one address after the other
/// would spend all the time there is on it.
pub async fn dial(host: &str, port: u16) -> io::Result<TcpStream> {
    race(in_turn(tokio::net::lookup_host((host, port)).await?.collect())).await
}

async fn race(addresses: Vec<SocketAddr>) -> io::Result<TcpStream> {
    let mut left = addresses.into_iter();
    let mut tries = JoinSet::new();
    let mut problem = io::Error::new(io::ErrorKind::NotFound, "the name has no address");
    loop {
        let begun = left.next().map(|address| tries.spawn(TcpStream::connect(address))).is_some();
        let answer = if begun && left.len() > 0 {
            match timeout(HEAD_START, tries.join_next()).await {
                Ok(answer) => answer,
                Err(_) => continue,
            }
        } else {
            tries.join_next().await
        };
        match answer {
            Some(Ok(Ok(stream))) => return Ok(stream),
            Some(Ok(Err(e))) => problem = e,
            Some(Err(_)) => {}
            None => return Err(problem),
        }
    }
}

/// Both kinds of address in turn, beginning with the one the system prefers.
fn in_turn(all: Vec<SocketAddr>) -> Vec<SocketAddr> {
    let Some(first) = all.first().copied() else { return all };
    let (mut kind, mut other): (VecDeque<_>, VecDeque<_>) =
        all.into_iter().partition(|a| a.is_ipv6() == first.is_ipv6());
    let mut out = Vec::with_capacity(kind.len() + other.len());
    while let Some(a) = kind.pop_front() {
        out.push(a);
        out.extend(other.pop_front());
    }
    out.extend(other);
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::time::Instant;

    fn addresses(list: &[&str]) -> Vec<SocketAddr> {
        list.iter().map(|a| a.parse().unwrap()).collect()
    }

    #[test]
    fn kinds_of_address_take_turns() {
        let all = addresses(&["[::1]:1", "[::2]:1", "10.0.0.1:1", "10.0.0.2:1", "10.0.0.3:1"]);
        let expected = addresses(&["[::1]:1", "10.0.0.1:1", "[::2]:1", "10.0.0.2:1", "10.0.0.3:1"]);
        assert_eq!(in_turn(all), expected);
        assert!(in_turn(Vec::new()).is_empty());
    }

    /// A port nobody listens on. Windows asks three times before it believes
    /// that, which takes two seconds.
    async fn closed() -> SocketAddr {
        tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap()
    }

    #[tokio::test]
    async fn an_address_that_leads_nowhere_does_not_hold_the_others_up() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let there = listener.local_addr().unwrap();
        let begun = Instant::now();
        assert_eq!(race(vec![closed().await, there]).await.unwrap().peer_addr().unwrap(), there);
        assert!(begun.elapsed() < Duration::from_secs(1), "{:?}", begun.elapsed());
    }

    #[tokio::test]
    async fn the_last_problem_is_told_when_nothing_answers() {
        assert_eq!(race(vec![closed().await]).await.unwrap_err().kind(), io::ErrorKind::ConnectionRefused);
        assert_eq!(race(Vec::new()).await.unwrap_err().kind(), io::ErrorKind::NotFound);
    }
}
