//! Reading devices over SNMP.

use crate::{Result, ToolError, joined};
use serde::{Deserialize, Serialize};
use snmp2::v3::{Auth, AuthProtocol, Cipher, KeyExtension, Security};
use snmp2::{AsyncSession, Oid, Value};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::time::timeout;
use ts_rs::TS;

const WAIT: Duration = Duration::from_secs(3);
/// Most values in one walk.
const MOST: usize = 50_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Digest {
    #[default]
    None,
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Privacy {
    #[default]
    None,
    Des,
    Aes128,
    Aes192,
    Aes256,
}

/// How to ask a device. An empty user means version 2c with a community.
#[derive(Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct SnmpTarget {
    pub host: String,
    /// 0 is 161.
    pub port: u16,
    /// Only for old devices that do not know version 2c.
    pub version_1: bool,
    pub community: String,
    pub user: String,
    pub digest: Digest,
    pub password: String,
    pub privacy: Privacy,
    pub privacy_password: String,
}

// Neither the community nor the passwords may end up in a log.
impl std::fmt::Debug for SnmpTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SnmpTarget")
            .field("host", &self.host)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SnmpValue {
    pub oid: String,
    /// A name for what is commonly known.
    pub name: String,
    pub kind: String,
    pub value: String,
}

const NAMES: &[(&str, &str)] = &[
    ("1.3.6.1.2.1.1.1", "sysDescr"),
    ("1.3.6.1.2.1.1.2", "sysObjectID"),
    ("1.3.6.1.2.1.1.3", "sysUpTime"),
    ("1.3.6.1.2.1.1.4", "sysContact"),
    ("1.3.6.1.2.1.1.5", "sysName"),
    ("1.3.6.1.2.1.1.6", "sysLocation"),
    ("1.3.6.1.2.1.2.2.1.1", "ifIndex"),
    ("1.3.6.1.2.1.2.2.1.2", "ifDescr"),
    ("1.3.6.1.2.1.2.2.1.4", "ifMtu"),
    ("1.3.6.1.2.1.2.2.1.6", "ifPhysAddress"),
    ("1.3.6.1.2.1.2.2.1.7", "ifAdminStatus"),
    ("1.3.6.1.2.1.2.2.1.8", "ifOperStatus"),
    ("1.3.6.1.2.1.2.2.1.10", "ifInOctets"),
    ("1.3.6.1.2.1.2.2.1.13", "ifInDiscards"),
    ("1.3.6.1.2.1.2.2.1.14", "ifInErrors"),
    ("1.3.6.1.2.1.2.2.1.16", "ifOutOctets"),
    ("1.3.6.1.2.1.2.2.1.19", "ifOutDiscards"),
    ("1.3.6.1.2.1.2.2.1.20", "ifOutErrors"),
    ("1.3.6.1.2.1.4.20.1.1", "ipAdEntAddr"),
    ("1.3.6.1.2.1.25.3.3.1.2", "hrProcessorLoad"),
    ("1.3.6.1.2.1.31.1.1.1.1", "ifName"),
    ("1.3.6.1.2.1.31.1.1.1.6", "ifHCInOctets"),
    ("1.3.6.1.2.1.31.1.1.1.10", "ifHCOutOctets"),
    ("1.3.6.1.2.1.31.1.1.1.15", "ifHighSpeed"),
    ("1.3.6.1.2.1.31.1.1.1.18", "ifAlias"),
    ("1.3.6.1.4.1.25461.2.1.2.1.1", "panSysSwVersion"),
    ("1.3.6.1.4.1.25461.2.1.2.1.2", "panSysHwVersion"),
    ("1.3.6.1.4.1.25461.2.1.2.1.3", "panSysSerialNumber"),
    ("1.3.6.1.4.1.25461.2.1.2.1.7", "panSysAppVersion"),
    ("1.3.6.1.4.1.25461.2.1.2.1.8", "panSysAvVersion"),
    ("1.3.6.1.4.1.25461.2.1.2.1.9", "panSysThreatVersion"),
    ("1.3.6.1.4.1.25461.2.1.2.1.11", "panSysHAState"),
    ("1.3.6.1.4.1.25461.2.1.2.1.12", "panSysHAPeerState"),
    ("1.3.6.1.4.1.25461.2.1.2.1.13", "panSysHAMode"),
    ("1.3.6.1.4.1.25461.2.1.2.3.1", "panSessionUtilization"),
    ("1.3.6.1.4.1.25461.2.1.2.3.2", "panSessionMax"),
    ("1.3.6.1.4.1.25461.2.1.2.3.3", "panSessionActive"),
    ("1.3.6.1.4.1.25461.2.1.2.3.4", "panSessionActiveTcp"),
    ("1.3.6.1.4.1.25461.2.1.2.3.5", "panSessionActiveUdp"),
    ("1.3.6.1.4.1.25461.2.1.2.3.6", "panSessionActiveICMP"),
    ("1.3.6.1.4.1.25461.2.1.2.5.1.1", "panGPGWUtilizationPct"),
    ("1.3.6.1.4.1.25461.2.1.2.5.1.2", "panGPGWUtilizationMaxTunnels"),
    ("1.3.6.1.4.1.25461.2.1.2.5.1.3", "panGPGWUtilizationActiveTunnels"),
];

/// Numbers of an OID, given as numbers or as a known name.
fn numbers(text: &str) -> Result<Vec<u64>> {
    let text = text.trim().trim_start_matches('.');
    let bad = || ToolError::Input(format!("\"{text}\" is neither an object identifier nor a known name"));
    let (head, tail) = text.split_once('.').unwrap_or((text, ""));
    let known = NAMES.iter().find(|(_, n)| n.eq_ignore_ascii_case(head)).map(|(o, _)| *o);
    let full = match known {
        Some(o) if tail.is_empty() => o.to_owned(),
        Some(o) => format!("{o}.{tail}"),
        None => text.to_owned(),
    };
    let out = full.split('.').map(|n| n.parse().map_err(|_| bad())).collect::<Result<Vec<u64>>>()?;
    if out.len() < 2 || out[0] > 2 || out[1] > 39 { Err(bad()) } else { Ok(out) }
}

fn name_of(oid: &str) -> String {
    let fits =
        |(o, _): &&(&str, &str)| oid.strip_prefix(o).is_some_and(|r| r.is_empty() || r.starts_with('.'));
    let best = NAMES.iter().filter(fits).max_by_key(|(o, _)| o.len());
    best.map(|(o, n)| format!("{n}{}", &oid[o.len()..])).unwrap_or_default()
}

fn show(v: &Value<'_>) -> Option<(&'static str, String)> {
    Some(match v {
        Value::Boolean(b) => ("Boolean", b.to_string()),
        Value::Null => ("Null", String::new()),
        Value::Integer(n) => ("Integer", n.to_string()),
        Value::OctetString(b) => match std::str::from_utf8(b) {
            Ok(s) if s.chars().all(|c| !c.is_control() || c.is_whitespace()) => ("Text", s.to_owned()),
            _ => ("Bytes", b.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":")),
        },
        Value::ObjectIdentifier(o) => ("Object", o.to_id_string()),
        Value::IpAddress(a) => ("Address", std::net::Ipv4Addr::from(*a).to_string()),
        Value::Counter32(n) => ("Counter", n.to_string()),
        Value::Unsigned32(n) => ("Gauge", n.to_string()),
        Value::Timeticks(n) => ("Time", duration(u64::from(*n) / 100)),
        Value::Counter64(n) => ("Counter", n.to_string()),
        Value::Opaque(b) => ("Opaque", format!("{} bytes", b.len())),
        _ => return None,
    })
}

fn duration(s: u64) -> String {
    let (d, h, m, s) = (s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60);
    format!("{d} d {h:02}:{m:02}:{s:02}")
}

struct Session {
    inner: Box<AsyncSession>,
    host: String,
    bulk: bool,
    /// Whether it is certain how the device lengthens its key, if it has to.
    proven: bool,
}

impl Session {
    async fn open(t: &SnmpTarget) -> Result<Self> {
        let host = t.host.trim().trim_matches(['[', ']']);
        if host.is_empty() {
            return Err(ToolError::Input("Enter a name or an address".into()));
        }
        let address = joined(host, if t.port == 0 { 161 } else { t.port });
        let failed = |e: std::io::Error| ToolError::failed(&address, e);
        let inner = if t.user.is_empty() {
            let community = if t.community.is_empty() { "public" } else { &t.community };
            let community = community.as_bytes();
            if t.version_1 {
                AsyncSession::new_v1(&address, community, 1).await.map_err(failed)?
            } else {
                AsyncSession::new_v2c(&address, community, 1).await.map_err(failed)?
            }
        } else {
            let protocol = match t.digest {
                Digest::Md5 => AuthProtocol::Md5,
                Digest::None | Digest::Sha1 => AuthProtocol::Sha1,
                Digest::Sha256 => AuthProtocol::Sha256,
                Digest::Sha384 => AuthProtocol::Sha384,
                Digest::Sha512 => AuthProtocol::Sha512,
            };
            let cipher = match t.privacy {
                Privacy::None => None,
                Privacy::Des => Some(Cipher::Des),
                Privacy::Aes128 => Some(Cipher::Aes128),
                Privacy::Aes192 => Some(Cipher::Aes192),
                Privacy::Aes256 => Some(Cipher::Aes256),
            };
            let auth = match (t.digest, cipher) {
                (Digest::None, None) => Auth::NoAuthNoPriv,
                (Digest::None, Some(_)) => {
                    return Err(ToolError::Input("Encryption needs an authentication password too".into()));
                }
                (_, None) => Auth::AuthNoPriv,
                (_, Some(cipher)) => {
                    Auth::AuthPriv { cipher, privacy_password: t.privacy_password.as_bytes().to_vec() }
                }
            };
            let security = Security::new(t.user.as_bytes(), t.password.as_bytes())
                .with_auth_protocol(protocol)
                .with_auth(auth)
                // How most devices lengthen a key that the digest makes too short.
                .with_key_extension_method(KeyExtension::Blumenthal);
            AsyncSession::new_v3(&address, 1, security).await.map_err(failed)?
        };
        let mut out =
            Self { inner: Box::new(inner), host: address, bulk: !t.version_1, proven: t.user.is_empty() };
        if !t.user.is_empty() {
            let started = timeout(WAIT, out.inner.init()).await;
            started.map_err(|_| out.late())?.map_err(|e| out.failed(&e))?;
        }
        Ok(out)
    }

    fn late(&self) -> ToolError {
        ToolError::Timeout { host: self.host.clone(), seconds: WAIT.as_secs() }
    }

    /// What went wrong, in words that say where to look.
    fn failed(&self, e: &snmp2::Error) -> ToolError {
        let text = match e {
            snmp2::Error::Send | snmp2::Error::Receive => "Nothing listens for SNMP there",
            snmp2::Error::AuthFailure(_) => {
                "The device does not accept this. Compare user, both passwords and both methods with what is \
                 set on it"
            }
            e => return ToolError::failed(&self.host, e),
        };
        ToolError::failed(&self.host, text)
    }

    /// Turns to the other way to lengthen a key. Whether there is one that
    /// was not tried yet.
    async fn other_key(&mut self) -> bool {
        if std::mem::replace(&mut self.proven, true) {
            return false;
        }
        let other = timeout(WAIT, self.inner.try_another_key_extension_method()).await;
        matches!(other, Ok(Ok(Some(_))))
    }

    /// The next values after `at`. Empty at the end of what the device knows.
    async fn next(&mut self, at: &[u64], count: u32) -> Result<Vec<(Vec<u64>, &'static str, String)>> {
        let oid = Oid::from(at).map_err(|_| ToolError::Input("The object identifier is not valid".into()))?;
        // A device may start its engine clock anew, which costs one more try.
        let mut attempts = 3;
        while attempts > 0 {
            attempts -= 1;
            let asked = async {
                if self.bulk {
                    self.inner.getbulk(&[&oid], 0, count).await
                } else {
                    self.inner.getnext(&oid).await
                }
            };
            let problem = match timeout(WAIT, asked).await {
                Err(_) if attempts == 2 => continue,
                Err(_) => None,
                Ok(Err(snmp2::Error::AuthUpdated)) => continue,
                Ok(Err(e)) => Some(e),
                Ok(Ok(pdu)) => {
                    let mut out = Vec::new();
                    for (oid, value) in pdu.varbinds {
                        let (Some(oid), Some((kind, text))) = (oid.iter(), show(&value)) else { break };
                        out.push((oid.collect(), kind, text));
                    }
                    self.proven = true;
                    return Ok(out);
                }
            };
            if self.other_key().await {
                attempts = 2;
                continue;
            }
            return Err(problem.map_or_else(|| self.late(), |e| self.failed(&e)));
        }
        Err(self.late())
    }

    async fn walk(&mut self, root: &[u64], limit: usize, mut each: impl FnMut(SnmpValue)) -> Result<bool> {
        let mut at = root.to_vec();
        let mut found = 0;
        loop {
            let values = self.next(&at, 25).await?;
            if values.is_empty() {
                return Ok(false);
            }
            for (oid, kind, value) in values {
                // Leaving the tree, or going back in it, ends the walk.
                if !oid.starts_with(root) || oid <= at {
                    return Ok(false);
                }
                let text = oid.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
                each(SnmpValue { name: name_of(&text), oid: text, kind: kind.to_owned(), value });
                at = oid;
                found += 1;
                if found >= limit {
                    return Ok(true);
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SnmpWalk {
    pub values: Vec<SnmpValue>,
    /// There was more than could be listed.
    pub cut: bool,
}

/// Reads everything below an object.
pub async fn walk(target: &SnmpTarget, root: &str, progress: impl Fn(usize)) -> Result<SnmpWalk> {
    let root = numbers(if root.trim().is_empty() { "1.3.6.1" } else { root })?;
    let mut session = Session::open(target).await?;
    let mut values = Vec::new();
    let cut = session
        .walk(&root, MOST, |v| {
            values.push(v);
            if values.len() % 250 == 0 {
                progress(values.len());
            }
        })
        .await?;
    Ok(SnmpWalk { values, cut })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct SnmpInterface {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub up: bool,
    pub megabits: u32,
    pub mtu: u32,
    pub bytes_in: String,
    pub bytes_out: String,
    pub errors: String,
    pub discards: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct SnmpOverview {
    pub name: String,
    pub description: String,
    pub location: String,
    pub contact: String,
    pub uptime: String,
    /// What a Palo Alto Networks firewall says about itself.
    pub firewall: Vec<(String, String)>,
    pub interfaces: Vec<SnmpInterface>,
}

/// The usual questions, put together.
pub async fn overview(target: &SnmpTarget) -> Result<SnmpOverview> {
    let mut session = Session::open(target).await?;
    let mut out = SnmpOverview::default();
    session
        .walk(&numbers("1.3.6.1.2.1.1")?, 64, |v| match v.name.split('.').next() {
            Some("sysName") => out.name = v.value,
            Some("sysDescr") => out.description = v.value,
            Some("sysLocation") => out.location = v.value,
            Some("sysContact") => out.contact = v.value,
            Some("sysUpTime") => out.uptime = v.value,
            _ => {}
        })
        .await?;
    if out == SnmpOverview::default() {
        return Err(ToolError::failed(&session.host, "It answers, but shows nothing about itself"));
    }
    let mut interfaces: BTreeMap<u32, SnmpInterface> = BTreeMap::new();
    let mut take = |v: SnmpValue| {
        let Some((name, index)) = v.name.split_once('.') else { return };
        let Ok(index) = index.parse() else { return };
        let i = interfaces.entry(index).or_insert_with(|| SnmpInterface { index, ..Default::default() });
        let number = |s: &str| s.parse::<u64>().unwrap_or(0);
        let add = |a: &str, b: &str| number(a).saturating_add(number(b)).to_string();
        match name {
            "ifDescr" if i.name.is_empty() => i.name = v.value,
            "ifName" if !v.value.is_empty() => i.name = v.value,
            "ifAlias" => i.description = v.value,
            "ifAdminStatus" => i.enabled = v.value == "1",
            "ifOperStatus" => i.up = v.value == "1",
            "ifHighSpeed" => i.megabits = v.value.parse().unwrap_or(0),
            "ifMtu" => i.mtu = v.value.parse().unwrap_or(0),
            "ifInOctets" if i.bytes_in.is_empty() => i.bytes_in = v.value,
            "ifOutOctets" if i.bytes_out.is_empty() => i.bytes_out = v.value,
            "ifHCInOctets" => i.bytes_in = v.value,
            "ifHCOutOctets" => i.bytes_out = v.value,
            "ifInErrors" | "ifOutErrors" => i.errors = add(&i.errors, &v.value),
            "ifInDiscards" | "ifOutDiscards" => i.discards = add(&i.discards, &v.value),
            _ => {}
        }
    };
    session.walk(&numbers("1.3.6.1.2.1.2.2.1")?, MOST, &mut take).await?;
    session.walk(&numbers("1.3.6.1.2.1.31.1.1.1")?, MOST, &mut take).await?;
    out.interfaces = interfaces.into_values().collect();
    session
        .walk(&numbers("1.3.6.1.4.1.25461.2.1.2")?, 500, |v| {
            let name = v.name.trim_end_matches(".0").trim_start_matches("panSys").trim_start_matches("pan");
            if !name.is_empty() {
                out.firewall.push((name.to_owned(), v.value));
            }
        })
        .await?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::UdpSocket;

    /// One element as SNMP writes it: kind, length, content.
    fn part(kind: u8, content: &[Vec<u8>]) -> Vec<u8> {
        let content = content.concat();
        let mut out = vec![kind, 0x82];
        out.extend((content.len() as u16).to_be_bytes());
        out.extend(content);
        out
    }

    fn object(numbers: &[u64]) -> Vec<u8> {
        let mut out = vec![(numbers[0] * 40 + numbers[1]) as u8];
        for n in &numbers[2..] {
            let groups =
                (0..5).rev().map(|i| (n >> (7 * i) & 127) as u8).skip_while(|g| *g == 0).collect::<Vec<_>>();
            let last = groups.last().copied().unwrap_or(0);
            out.extend(groups.iter().take(groups.len().saturating_sub(1)).map(|g| g | 128));
            out.push(last);
        }
        part(6, &[out])
    }

    fn value(v: &Value<'_>) -> Vec<u8> {
        match v {
            Value::Integer(n) => part(2, &[n.to_be_bytes().to_vec()]),
            Value::OctetString(s) => part(4, &[s.to_vec()]),
            Value::Timeticks(n) => part(0x43, &[n.to_be_bytes().to_vec()]),
            Value::Counter64(n) => part(0x46, &[n.to_be_bytes().to_vec()]),
            _ => part(5, &[]),
        }
    }

    /// Answers like a device with these objects, in order.
    async fn agent(objects: Vec<(&'static str, Value<'static>)>) -> u16 {
        let s = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let port = s.local_addr().unwrap().port();
        let known: Vec<(Vec<u64>, Value<'static>)> =
            objects.into_iter().map(|(o, v)| (numbers(o).unwrap(), v)).collect();
        tokio::spawn(async move {
            let mut b = [0; 2048];
            loop {
                let (n, from) = s.recv_from(&mut b).await.unwrap();
                let ask = snmp2::Pdu::from_bytes(&b[..n]).unwrap();
                if ask.community != b"secret" {
                    continue;
                }
                let id = ask.req_id;
                let at: Vec<u64> = ask.varbinds.clone().next().unwrap().0.iter().unwrap().collect();
                let after: Vec<_> = known.iter().filter(|(o, _)| *o > at).take(3).collect();
                let mut list: Vec<u8> =
                    after.iter().flat_map(|(o, v)| part(0x30, &[object(o), value(v)])).collect();
                if after.len() < 3 {
                    list.extend(part(0x30, &[object(&[1, 3, 6, 1, 9]), part(0x82, &[])]));
                }
                let zero = || part(2, &[vec![0]]);
                let answer = [part(2, &[id.to_be_bytes().to_vec()]), zero(), zero(), part(0x30, &[list])];
                let out =
                    part(0x30, &[part(2, &[vec![1]]), part(4, &[b"secret".to_vec()]), part(0xa2, &answer)]);
                s.send_to(&out, from).await.unwrap();
            }
        });
        port
    }

    fn device() -> Vec<(&'static str, Value<'static>)> {
        vec![
            ("sysDescr.0", Value::OctetString(b"A firewall")),
            ("sysUpTime.0", Value::Timeticks(9_000_000)),
            ("sysName.0", Value::OctetString(b"fw-1")),
            ("ifDescr.1", Value::OctetString(b"eth 1")),
            ("ifDescr.2", Value::OctetString(b"eth 2")),
            ("ifPhysAddress.1", Value::OctetString(&[0, 27, 23, 0, 1, 255])),
            ("ifAdminStatus.1", Value::Integer(1)),
            ("ifOperStatus.1", Value::Integer(1)),
            ("ifInErrors.1", Value::Integer(4)),
            ("ifOutErrors.1", Value::Integer(5)),
            ("ifName.1", Value::OctetString(b"ethernet1/1")),
            ("ifHCInOctets.1", Value::Counter64(5_000_000_000)),
            ("panSysSwVersion.0", Value::OctetString(b"11.1.4")),
            ("panSessionActive.0", Value::Integer(1234)),
        ]
    }

    fn target(port: u16, community: &str) -> SnmpTarget {
        SnmpTarget { host: "127.0.0.1".into(), port, community: community.into(), ..SnmpTarget::default() }
    }

    #[tokio::test]
    async fn a_device_is_read() {
        let port = agent(device()).await;
        let o = overview(&target(port, "secret")).await.unwrap();
        assert_eq!(
            (o.name.as_str(), o.description.as_str(), o.uptime.as_str()),
            ("fw-1", "A firewall", "1 d 01:00:00")
        );
        assert_eq!(o.interfaces.len(), 2);
        let i = &o.interfaces[0];
        assert_eq!(
            (i.name.as_str(), i.bytes_in.as_str(), i.errors.as_str(), i.up),
            ("ethernet1/1", "5000000000", "9", true)
        );
        assert_eq!(o.firewall[0], ("SwVersion".to_owned(), "11.1.4".to_owned()));
        let w = walk(&target(port, "secret"), "ifDescr", |_| {}).await.unwrap();
        assert_eq!((w.values.len(), w.values[1].name.as_str(), w.cut), (2, "ifDescr.2", false));
        let w = walk(&target(port, "secret"), "ifPhysAddress", |_| {}).await.unwrap();
        assert_eq!((w.values[0].kind.as_str(), w.values[0].value.as_str()), ("Bytes", "00:1b:17:00:01:ff"));
    }

    #[tokio::test]
    async fn a_wrong_community_gets_no_answer() {
        let port = agent(device()).await;
        assert!(matches!(overview(&target(port, "wrong")).await, Err(ToolError::Timeout { .. })));
        assert!(walk(&target(port, "secret"), "noSuchName", |_| {}).await.is_err());
        let t = SnmpTarget { user: "u".into(), privacy: Privacy::Aes128, ..target(port, "") };
        assert!(matches!(overview(&t).await, Err(ToolError::Input(_))));
        assert!(!format!("{:?}", target(1, "secret")).contains("secret"));
    }
}
