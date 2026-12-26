//! Questions to any name server, with everything the answer says.

use crate::{Result, ToolError, joined, tls};
use hickory_proto::op::{Message, OpCode, Query};
use hickory_proto::rr::{Name, Record, RecordType};
use rustls::pki_types::ServerName;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};
use tokio::time::timeout;
use ts_rs::TS;

const WAIT: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Transport {
    #[default]
    Udp,
    Tcp,
    /// Encrypted, on port 853.
    Tls,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(rename = "DnsQuestion")]
pub struct Question {
    /// A name, or an address to find its name.
    pub name: String,
    /// `A`, `MX` and so on. Empty asks for what fits the name.
    pub kind: String,
    /// Empty uses the first server of this machine.
    pub server: String,
    pub transport: Transport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DnsRecord {
    pub name: String,
    pub kind: String,
    pub ttl: u32,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DnsAnswer {
    pub server: String,
    pub question: String,
    pub kind: String,
    /// `No Error`, `Non-Existent Domain` and so on.
    pub status: String,
    pub success: bool,
    pub authoritative: bool,
    pub recursion: bool,
    /// The answer did not fit and was asked for again over TCP.
    pub repeated: bool,
    pub milliseconds: f64,
    pub size: u32,
    pub answers: Vec<DnsRecord>,
    pub authorities: Vec<DnsRecord>,
    pub additionals: Vec<DnsRecord>,
}

/// The servers this machine uses.
pub fn system_servers() -> Vec<IpAddr> {
    let Ok((config, _)) = hickory_resolver::system_conf::read_system_conf() else { return Vec::new() };
    let mut out: Vec<IpAddr> = Vec::new();
    for s in config.name_servers() {
        if !out.contains(&s.ip) {
            out.push(s.ip);
        }
    }
    out
}

fn records(list: &[Record]) -> Vec<DnsRecord> {
    let line = |r: &Record| DnsRecord {
        name: r.name.to_string(),
        kind: r.record_type().to_string(),
        ttl: r.ttl,
        value: r.data.to_string(),
    };
    list.iter().map(line).collect()
}

async fn over_udp(server: &str, port: u16, query: &[u8], id: u16) -> std::io::Result<Vec<u8>> {
    let target = tokio::net::lookup_host((server, port)).await?.next();
    let target = target.ok_or(std::io::ErrorKind::AddrNotAvailable)?;
    let own: IpAddr =
        if target.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let socket = UdpSocket::bind((own, 0)).await?;
    socket.connect(target).await?;
    let mut buffer = vec![0u8; 8192];
    for _ in 0..2 {
        socket.send(query).await?;
        let answer = timeout(WAIT / 2, async {
            loop {
                let n = socket.recv(&mut buffer).await?;
                // Anything with another number answers somebody else's question.
                if n >= 12 && buffer[..2] == id.to_be_bytes() {
                    return std::io::Result::Ok(n);
                }
            }
        });
        if let Ok(n) = answer.await {
            buffer.truncate(n?);
            return Ok(buffer);
        }
    }
    Err(std::io::ErrorKind::TimedOut.into())
}

async fn over_stream(mut s: impl AsyncRead + AsyncWrite + Unpin, query: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut framed = (query.len() as u16).to_be_bytes().to_vec();
    framed.extend_from_slice(query);
    s.write_all(&framed).await?;
    let size = s.read_u16().await?;
    let mut out = vec![0; size.into()];
    s.read_exact(&mut out).await?;
    Ok(out)
}

pub async fn ask(q: &Question) -> Result<DnsAnswer> {
    let name = q.name.trim();
    if name.is_empty() {
        return Err(ToolError::Input("Enter a name or an address".into()));
    }
    let server = match q.server.trim() {
        "" => system_servers().first().map(IpAddr::to_string),
        s => Some(s.to_owned()),
    };
    let server = server.ok_or_else(|| ToolError::Input("This machine has no name server".into()))?;
    let bad = |e: &dyn std::fmt::Display| ToolError::Input(format!("\"{name}\": {e}"));
    let address: Option<IpAddr> = name.parse().ok();
    let kind = match (q.kind.trim(), address) {
        (_, Some(_)) => RecordType::PTR,
        ("", None) => RecordType::A,
        (k, None) => RecordType::from_str(&k.to_uppercase()).map_err(|e| bad(&e))?,
    };
    let mut asked = match address {
        Some(ip) => Name::from(ip),
        None => Name::from_utf8(name).map_err(|e| bad(&e))?,
    };
    asked.set_fqdn(true);

    let mut message = Message::query();
    message.metadata.op_code = OpCode::Query;
    message.metadata.recursion_desired = true;
    message.add_query(Query::query(asked.clone(), kind));
    let id = message.metadata.id;
    let wire = message.to_vec().map_err(|e| bad(&e))?;

    let failed = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::TimedOut => ToolError::Timeout { host: server.clone(), seconds: WAIT.as_secs() },
        _ => ToolError::failed(&server, e),
    };
    let late = |_| ToolError::Timeout { host: server.clone(), seconds: WAIT.as_secs() };
    let tcp = || async {
        let s = TcpStream::connect(joined(&server, 53)).await?;
        over_stream(s, &wire).await
    };
    let started = Instant::now();
    let (raw, repeated) = match q.transport {
        Transport::Udp => {
            let raw = over_udp(&server, 53, &wire, id).await.map_err(failed)?;
            // Bit 1 of the third byte: the answer was cut off.
            if raw.get(2).is_some_and(|b| b & 2 != 0) {
                (timeout(WAIT, tcp()).await.map_err(late)?.map_err(failed)?, true)
            } else {
                (raw, false)
            }
        }
        Transport::Tcp => (timeout(WAIT, tcp()).await.map_err(late)?.map_err(failed)?, false),
        Transport::Tls => {
            let secure = async {
                let s = TcpStream::connect(joined(&server, 853)).await?;
                let host = ServerName::try_from(server.clone()).map_err(std::io::Error::other)?;
                let config = tls::trusting_config().map_err(std::io::Error::other)?;
                let s = tokio_rustls::TlsConnector::from(config).connect(host, s).await?;
                over_stream(s, &wire).await
            };
            (timeout(WAIT, secure).await.map_err(late)?.map_err(failed)?, false)
        }
    };
    let milliseconds = started.elapsed().as_secs_f64() * 1000.0;
    let reply = Message::from_vec(&raw).map_err(|e| ToolError::failed(&server, e))?;
    let status = reply.metadata.response_code;
    Ok(DnsAnswer {
        question: asked.to_string(),
        kind: kind.to_string(),
        status: status.to_string(),
        success: status == hickory_proto::op::ResponseCode::NoError,
        authoritative: reply.metadata.authoritative,
        recursion: reply.metadata.recursion_available,
        repeated,
        milliseconds,
        size: raw.len() as u32,
        answers: records(&reply.answers),
        authorities: records(&reply.authorities),
        additionals: records(&reply.additionals),
        server,
    })
}

/// The name of an address, if somebody registered one.
pub async fn name_of(ip: IpAddr) -> Option<String> {
    let q = Question { name: ip.to_string(), ..Question::default() };
    let a = timeout(Duration::from_millis(1500), ask(&q)).await.ok()?.ok()?;
    a.answers.into_iter().find(|r| r.kind == "PTR").map(|r| r.value.trim_end_matches('.').to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::{MessageType, ResponseCode};
    use hickory_proto::rr::RData;
    use hickory_proto::rr::rdata::A;

    /// Answers one question over UDP, first with a stray packet.
    async fn server(answer: impl Fn(&Message) -> Message + Send + 'static) -> u16 {
        let s = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let port = s.local_addr().unwrap().port();
        tokio::spawn(async move {
            let mut b = [0; 1024];
            let (n, from) = s.recv_from(&mut b).await.unwrap();
            let q = Message::from_vec(&b[..n]).unwrap();
            s.send_to(&[0; 20], from).await.unwrap();
            s.send_to(&answer(&q).to_vec().unwrap(), from).await.unwrap();
        });
        port
    }

    #[tokio::test]
    async fn stray_answers_are_ignored() {
        let port = server(|q| {
            let mut a = Message::response(q.metadata.id, OpCode::Query);
            a.metadata.message_type = MessageType::Response;
            a.metadata.response_code = ResponseCode::NoError;
            a.add_query(q.queries[0].clone());
            a.add_answer(Record::from_rdata(q.queries[0].name().clone(), 60, RData::A(A::new(192, 0, 2, 7))));
            a
        })
        .await;
        let mut m = Message::query();
        m.metadata.id = 4711;
        m.add_query(Query::query(Name::from_ascii("www.example.com.").unwrap(), RecordType::A));
        let raw = over_udp("127.0.0.1", port, &m.to_vec().unwrap(), 4711).await.unwrap();
        let r = records(&Message::from_vec(&raw).unwrap().answers);
        assert_eq!((r[0].value.as_str(), r[0].kind.as_str(), r[0].ttl), ("192.0.2.7", "A", 60));
    }

    #[tokio::test]
    async fn unusable_questions_are_refused() {
        for (name, kind) in [("", ""), ("example.com", "NONSENSE")] {
            let q = Question {
                name: name.into(),
                kind: kind.into(),
                server: "127.0.0.1".into(),
                ..Question::default()
            };
            assert!(matches!(ask(&q).await, Err(ToolError::Input(_))), "{name} {kind}");
        }
    }
}
