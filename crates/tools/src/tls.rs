//! What a TLS service offers: its certificates, whether they are trusted, and
//! which versions and ciphers it still accepts.
//!
//! The versions are found out with hello messages written by hand, because no
//! current library is willing to propose the old ones.

use crate::certificate::{CertificateInfo, Remark, Weight, describe};
use crate::{Result, ToolError, joined};
use jiff::Timestamp;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use ts_rs::TS;
use vertex_panos::crypto_provider;

const WAIT: Duration = Duration::from_secs(6);

fn platform() -> Result<rustls_platform_verifier::Verifier, String> {
    rustls_platform_verifier::Verifier::new(crypto_provider()).map_err(|e| e.to_string())
}

fn config(verifier: Arc<dyn ServerCertVerifier>) -> Result<ClientConfig, String> {
    Ok(ClientConfig::builder_with_provider(crypto_provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth())
}

/// Trusts what the operating system trusts.
pub(crate) fn trusting_config() -> Result<Arc<ClientConfig>, String> {
    config(Arc::new(platform()?)).map(Arc::new)
}

/// Accepts everything and remembers what it saw. Only used to look: nothing
/// is ever sent over such a connection.
#[derive(Debug)]
struct Look {
    chain: Mutex<Vec<Vec<u8>>>,
    /// What the operating system thinks of it.
    verdict: Mutex<Option<String>>,
    platform: Option<rustls_platform_verifier::Verifier>,
}

impl ServerCertVerifier for Look {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Ok(mut chain) = self.chain.lock() {
            *chain = std::iter::once(end_entity).chain(intermediates).map(|c| c.as_ref().to_vec()).collect();
        }
        let checked = self.platform.as_ref().map(|p| {
            p.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now).map(|_| ())
        });
        if let (Ok(mut verdict), Some(Err(e))) = (self.verdict.lock(), checked) {
            *verdict = Some(reason(&e));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = crypto_provider().signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, &known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = crypto_provider().signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, &known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        crypto_provider().signature_verification_algorithms.supported_schemes()
    }
}

fn reason(e: &rustls::Error) -> String {
    use rustls::CertificateError as C;
    let rustls::Error::InvalidCertificate(c) = e else { return e.to_string() };
    match c {
        C::Expired | C::ExpiredContext { .. } => "It has expired".into(),
        C::NotValidYet | C::NotValidYetContext { .. } => "It is not valid yet".into(),
        C::Revoked => "It was revoked".into(),
        C::UnknownIssuer => "This computer does not know who issued it".into(),
        C::NotValidForName | C::NotValidForNameContext { .. } => "It is for another name".into(),
        C::BadSignature => "Its signature is wrong".into(),
        C::InvalidPurpose | C::InvalidPurposeContext { .. } => "It is not meant for servers".into(),
        other => format!("{other:?}"),
    }
}

/// A protocol version, and the ciphers accepted with it in the server's order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub name: String,
    pub accepted: bool,
    pub ciphers: Vec<CipherInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CipherInfo {
    pub name: String,
    /// Why it should be turned off. Empty when there is no reason.
    pub weakness: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TlsReport {
    pub address: String,
    pub name: String,
    pub milliseconds: f64,
    pub version: String,
    pub cipher: String,
    pub key_exchange: String,
    /// As sent by the server.
    pub chain: Vec<CertificateInfo>,
    pub chain_pem: String,
    pub trusted: bool,
    /// Why this computer does not trust it.
    pub distrust: String,
    pub versions: Vec<VersionInfo>,
    pub remarks: Vec<Remark>,
}

/// Suites that servers still offer, with their registered number.
const SUITES: &[(u16, &str)] = &[
    (0xc02b, "ECDHE-ECDSA-AES128-GCM-SHA256"),
    (0xc02c, "ECDHE-ECDSA-AES256-GCM-SHA384"),
    (0xc02f, "ECDHE-RSA-AES128-GCM-SHA256"),
    (0xc030, "ECDHE-RSA-AES256-GCM-SHA384"),
    (0xcca8, "ECDHE-RSA-CHACHA20-POLY1305"),
    (0xcca9, "ECDHE-ECDSA-CHACHA20-POLY1305"),
    (0x009e, "DHE-RSA-AES128-GCM-SHA256"),
    (0x009f, "DHE-RSA-AES256-GCM-SHA384"),
    (0xccaa, "DHE-RSA-CHACHA20-POLY1305"),
    (0xc023, "ECDHE-ECDSA-AES128-CBC-SHA256"),
    (0xc024, "ECDHE-ECDSA-AES256-CBC-SHA384"),
    (0xc027, "ECDHE-RSA-AES128-CBC-SHA256"),
    (0xc028, "ECDHE-RSA-AES256-CBC-SHA384"),
    (0xc009, "ECDHE-ECDSA-AES128-CBC-SHA"),
    (0xc00a, "ECDHE-ECDSA-AES256-CBC-SHA"),
    (0xc013, "ECDHE-RSA-AES128-CBC-SHA"),
    (0xc014, "ECDHE-RSA-AES256-CBC-SHA"),
    (0x0067, "DHE-RSA-AES128-CBC-SHA256"),
    (0x006b, "DHE-RSA-AES256-CBC-SHA256"),
    (0x0033, "DHE-RSA-AES128-CBC-SHA"),
    (0x0039, "DHE-RSA-AES256-CBC-SHA"),
    (0x009c, "RSA-AES128-GCM-SHA256"),
    (0x009d, "RSA-AES256-GCM-SHA384"),
    (0x003c, "RSA-AES128-CBC-SHA256"),
    (0x003d, "RSA-AES256-CBC-SHA256"),
    (0x002f, "RSA-AES128-CBC-SHA"),
    (0x0035, "RSA-AES256-CBC-SHA"),
    (0x0041, "RSA-CAMELLIA128-CBC-SHA"),
    (0x0084, "RSA-CAMELLIA256-CBC-SHA"),
    (0x0016, "DHE-RSA-3DES-CBC-SHA"),
    (0xc012, "ECDHE-RSA-3DES-CBC-SHA"),
    (0xc008, "ECDHE-ECDSA-3DES-CBC-SHA"),
    (0x000a, "RSA-3DES-CBC-SHA"),
    (0xc011, "ECDHE-RSA-RC4-SHA"),
    (0xc007, "ECDHE-ECDSA-RC4-SHA"),
    (0x0005, "RSA-RC4-SHA"),
    (0x0004, "RSA-RC4-MD5"),
    (0x0009, "RSA-DES-CBC-SHA"),
    (0x0003, "EXPORT-RC4-MD5"),
    (0x0008, "EXPORT-DES-CBC-SHA"),
    (0x0018, "DH-anon-RC4-MD5"),
    (0x0034, "DH-anon-AES128-CBC-SHA"),
    (0x003a, "DH-anon-AES256-CBC-SHA"),
    (0x0001, "NULL-MD5"),
    (0x0002, "NULL-SHA"),
    (0x003b, "NULL-SHA256"),
];

const SUITES_13: &[(u16, &str)] = &[
    (0x1301, "AES128-GCM-SHA256"),
    (0x1302, "AES256-GCM-SHA384"),
    (0x1303, "CHACHA20-POLY1305-SHA256"),
    (0x1304, "AES128-CCM-SHA256"),
    (0x1305, "AES128-CCM8-SHA256"),
];

fn weakness(name: &str) -> &'static str {
    let has = |s| name.contains(s);
    match () {
        () if has("NULL") => "Does not encrypt",
        () if has("EXPORT") || has("-DES-") => "Broken in hours",
        () if has("anon") => "Does not prove who the server is",
        () if has("RC4") => "RC4 leaks the content",
        () if has("3DES") => "Too few bits per block (Sweet32)",
        () if name.starts_with("RSA-") => "Recorded traffic can be read once the key is known",
        () if has("CBC") => "Older mode with known attacks",
        () => "",
    }
}

const VERSIONS: &[(u16, &str)] = &[
    (0x0300, "SSL 3.0"),
    (0x0301, "TLS 1.0"),
    (0x0302, "TLS 1.1"),
    (0x0303, "TLS 1.2"),
    (0x0304, "TLS 1.3"),
];

fn sized(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u16).to_be_bytes());
    out.extend(bytes);
}

/// The hello of a client that knows only `version` and `suites`.
fn hello(version: u16, suites: &[u16], name: Option<&str>) -> Vec<u8> {
    let modern = version == 0x0304;
    let mut ext: Vec<u8> = Vec::new();
    let mut add = |kind: u16, body: &[u8]| {
        ext.extend(kind.to_be_bytes());
        sized(&mut ext, body);
    };
    if let Some(name) = name {
        let mut entry = vec![0];
        sized(&mut entry, name.as_bytes());
        let mut list = Vec::new();
        sized(&mut list, &entry);
        add(0, &list);
    }
    if version > 0x0300 {
        let groups: Vec<u8> =
            [0x001du16, 0x0017, 0x0018, 0x0019, 0x0100].iter().flat_map(|g| g.to_be_bytes()).collect();
        let mut body = Vec::new();
        sized(&mut body, &groups);
        add(10, &body);
        add(11, &[1, 0]);
        let schemes: Vec<u8> = [
            0x0403u16, 0x0503, 0x0603, 0x0807, 0x0804, 0x0805, 0x0806, 0x0809, 0x080a, 0x080b, 0x0401,
            0x0501, 0x0601, 0x0203, 0x0201,
        ]
        .iter()
        .flat_map(|s| s.to_be_bytes())
        .collect();
        let mut body = Vec::new();
        sized(&mut body, &schemes);
        add(13, &body);
    }
    if modern {
        add(43, &[2, 3, 4]);
        // Any 32 bytes are a valid X25519 share. Nobody will complete this handshake.
        let mut share = 0x001du16.to_be_bytes().to_vec();
        sized(&mut share, &[9; 32]);
        let mut body = Vec::new();
        sized(&mut body, &share);
        add(51, &body);
    }
    let mut body = Vec::new();
    body.extend(version.min(0x0303).to_be_bytes());
    body.extend((0u8..32).map(|i| i.wrapping_mul(37).wrapping_add(11)));
    body.push(if modern { 32 } else { 0 });
    body.extend(std::iter::repeat_n(7u8, if modern { 32 } else { 0 }));
    let list: Vec<u8> = suites.iter().flat_map(|s| s.to_be_bytes()).collect();
    sized(&mut body, &list);
    body.extend([1, 0]);
    if !ext.is_empty() {
        sized(&mut body, &ext);
    }
    let mut message = vec![1];
    message.extend(&(body.len() as u32).to_be_bytes()[1..]);
    message.extend(body);
    let mut record = vec![22];
    record.extend(version.min(0x0301).to_be_bytes());
    sized(&mut record, &message);
    record
}

/// The version and suite in a server's hello.
fn read_hello(message: &[u8]) -> Option<(u16, u16)> {
    let two = |at: usize| Some(u16::from_be_bytes([*message.get(at)?, *message.get(at + 1)?]));
    if *message.first()? != 2 {
        return None;
    }
    let mut version = two(4)?;
    let mut at = 38 + 1 + usize::from(*message.get(38)?);
    let suite = two(at)?;
    at += 3;
    let end = at + 2 + usize::from(two(at).unwrap_or(0));
    at += 2;
    while at + 4 <= end.min(message.len()) {
        let (kind, size) = (two(at)?, usize::from(two(at + 2)?));
        if kind == 43 {
            version = two(at + 4)?;
        }
        at += 4 + size;
    }
    Some((version, suite))
}

/// Which suite the server picks. `None` when it refuses.
async fn offer(
    address: &str,
    version: u16,
    suites: &[u16],
    name: Option<&str>,
) -> std::io::Result<Option<u16>> {
    let work = async {
        let mut s = TcpStream::connect(address).await?;
        s.write_all(&hello(version, suites, name)).await?;
        let mut head = [0; 5];
        // A server that does not like the hello often just hangs up.
        if s.read_exact(&mut head).await.is_err() || head[0] != 22 {
            return Ok(None);
        }
        let mut body = vec![0; usize::from(u16::from_be_bytes([head[3], head[4]]))];
        if s.read_exact(&mut body).await.is_err() {
            return Ok(None);
        }
        Ok(read_hello(&body).filter(|(v, s)| *v == version && suites.contains(s)).map(|(_, s)| s))
    };
    timeout(WAIT, work).await.map_err(|_| std::io::ErrorKind::TimedOut)?
}

async fn version(
    address: &str,
    number: u16,
    label: &str,
    name: Option<&str>,
) -> std::io::Result<VersionInfo> {
    let table = if number == 0x0304 { SUITES_13 } else { SUITES };
    let mut left: Vec<u16> = table.iter().map(|s| s.0).collect();
    let mut ciphers = Vec::new();
    while !left.is_empty() {
        let Some(suite) = offer(address, number, &left, name).await? else { break };
        left.retain(|s| *s != suite);
        let label = table.iter().find(|s| s.0 == suite).map_or("", |s| s.1);
        ciphers.push(CipherInfo { name: label.to_owned(), weakness: weakness(label).to_owned() });
    }
    Ok(VersionInfo { name: label.to_owned(), accepted: !ciphers.is_empty(), ciphers })
}

/// Connects and reads the certificates.
async fn look(host: &str, port: u16, name: &str, report: &mut TlsReport) -> Result<()> {
    let address = joined(host, port);
    let server = ServerName::try_from(name.to_owned())
        .map_err(|_| ToolError::Input(format!("\"{name}\" cannot be the name of a server")))?;
    let look =
        Arc::new(Look { chain: Mutex::default(), verdict: Mutex::default(), platform: platform().ok() });
    let config = config(look.clone()).map_err(|e| ToolError::failed(&address, e))?;
    let begun = Instant::now();
    let work = async {
        let tcp = vertex_net::dial(host, port).await?;
        report.address = tcp.peer_addr()?.to_string();
        tokio_rustls::TlsConnector::from(Arc::new(config)).connect(server, tcp).await
    };
    let done = timeout(WAIT, work)
        .await
        .map_err(|_| ToolError::Timeout { host: address.clone(), seconds: WAIT.as_secs() })?;
    report.milliseconds = begun.elapsed().as_secs_f64() * 1000.0;
    // A client certificate may be demanded only after ours has been seen.
    let chain = look.chain.lock().map(|c| c.clone()).unwrap_or_default();
    match done {
        Ok(s) => {
            let c = s.get_ref().1;
            let plain =
                |t: String| t.trim_start_matches("TLS13_").trim_start_matches("TLS_").replace('_', "-");
            report.version = match c.protocol_version() {
                Some(rustls::ProtocolVersion::TLSv1_3) => "TLS 1.3".into(),
                Some(rustls::ProtocolVersion::TLSv1_2) => "TLS 1.2".into(),
                other => format!("{other:?}"),
            };
            let suite = c.negotiated_cipher_suite().map(|s| format!("{:?}", s.suite()));
            report.cipher = suite.map(plain).unwrap_or_default();
            let group = c.negotiated_key_exchange_group().map(|g| format!("{:?}", g.name()));
            report.key_exchange = group.unwrap_or_default();
        }
        Err(e) if chain.is_empty() => return Err(ToolError::failed(&address, e)),
        Err(e) => report.remarks.push(Remark::new(Weight::Note, format!("The connection ended early: {e}"))),
    }
    let now = Timestamp::now();
    report.chain = chain.iter().filter_map(|c| describe(c, now).ok()).collect();
    report.chain_pem = chain.iter().map(|c| crate::certificate::pem(c)).collect();
    report.distrust = look.verdict.lock().ok().and_then(|v| v.clone()).unwrap_or_default();
    report.trusted = report.distrust.is_empty() && look.platform.is_some();
    Ok(())
}

/// Everything about a TLS service. `name` is what the client asks for, when
/// it differs from the host. `versions` makes several dozen short connections.
pub async fn inspect(host: &str, port: u16, name: &str, versions: bool) -> Result<TlsReport> {
    let host = host.trim().trim_matches(['[', ']']);
    if host.is_empty() {
        return Err(ToolError::Input("Enter a name or an address".into()));
    }
    let name = if name.trim().is_empty() { host } else { name.trim() };
    let mut report = TlsReport {
        address: joined(host, port),
        name: name.to_owned(),
        milliseconds: 0.0,
        version: String::new(),
        cipher: String::new(),
        key_exchange: String::new(),
        chain: Vec::new(),
        chain_pem: String::new(),
        trusted: false,
        distrust: String::new(),
        versions: Vec::new(),
        remarks: Vec::new(),
    };
    let looked = look(host, port, name, &mut report).await;
    if versions {
        // By now this is the address that answered, if any did.
        let address = report.address.clone();
        // A bare address is never sent as a server name.
        let asked = Some(name).filter(|n| n.parse::<std::net::IpAddr>().is_err());
        let probes = VERSIONS.iter().map(|(n, label)| version(&address, *n, label, asked));
        let found = futures::future::join_all(probes).await;
        report.versions = found.into_iter().filter_map(std::io::Result::ok).collect();
    }
    let spoke = report.versions.iter().any(|v| v.accepted);
    match looked {
        // Old devices only speak versions that this program refuses to use itself.
        Err(e) if spoke => {
            let text = format!("No safe connection is possible, so the certificate could not be read: {e}");
            report.remarks.push(Remark::new(Weight::Problem, text));
        }
        other => other?,
    }
    judge(&mut report);
    Ok(report)
}

fn judge(r: &mut TlsReport) {
    let mut add = |w, t: String| r.remarks.push(Remark::new(w, t));
    if !r.distrust.is_empty() {
        add(Weight::Problem, format!("The certificate is not trusted here. {}.", r.distrust));
    }
    for v in r.versions.iter().filter(|v| v.accepted) {
        match v.name.as_str() {
            "SSL 3.0" => add(Weight::Problem, "Accepts SSL 3.0, which was broken in 2014".into()),
            "TLS 1.0" | "TLS 1.1" => add(Weight::Warning, format!("Accepts {}, withdrawn in 2021", v.name)),
            _ => {}
        }
        let broken = |c: &&CipherInfo| !c.weakness.is_empty() && !c.name.contains("AES");
        let bad: Vec<&str> = v.ciphers.iter().filter(broken).map(|c| c.name.as_str()).collect();
        if !bad.is_empty() {
            add(Weight::Problem, format!("{} accepts unsafe ciphers: {}", v.name, bad.join(", ")));
        }
    }
    if !r.versions.is_empty() && !r.versions.iter().any(|v| v.accepted && v.name == "TLS 1.3") {
        add(Weight::Note, "Does not speak TLS 1.3".into());
    }
    if let [only] = r.chain.as_slice()
        && !only.self_signed
    {
        add(
            Weight::Warning,
            "Sends no issuer. Clients that do not know it will refuse the certificate.".into(),
        );
    }
    for (i, c) in r.chain.iter().enumerate() {
        let whose = if i == 0 { String::new() } else { format!("Issuer \"{}\": ", c.common_name) };
        r.remarks.extend(c.remarks.iter().map(|m| Remark::new(m.weight, format!("{whose}{}", m.text))));
    }
    r.remarks.sort_by_key(|m| std::cmp::Reverse(m.weight));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::pki_types::PrivateKeyDer;

    async fn server(versions: &'static [&'static rustls::SupportedProtocolVersion], whole: bool) -> u16 {
        let (mut chain, key) = crate::certificate::tests::chain(&["localhost"]);
        chain.truncate(if whole { 2 } else { 1 });
        let config = rustls::ServerConfig::builder_with_provider(crypto_provider())
            .with_protocol_versions(versions)
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                chain.into_iter().map(CertificateDer::from).collect(),
                PrivateKeyDer::try_from(key).unwrap(),
            )
            .unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((s, _)) = l.accept().await {
                let a = acceptor.clone();
                tokio::spawn(async move { a.accept(s).await });
            }
        });
        port
    }

    #[tokio::test]
    async fn versions_ciphers_and_chain_are_found() {
        let port = server(rustls::ALL_VERSIONS, true).await;
        let r = inspect("127.0.0.1", port, "localhost", true).await.unwrap();
        let accepted: Vec<&str> = r.versions.iter().filter(|v| v.accepted).map(|v| v.name.as_str()).collect();
        assert_eq!(accepted, ["TLS 1.2", "TLS 1.3"]);
        // The provider offers three suites for each version with such a key.
        assert_eq!(r.versions[3].ciphers.len(), 3, "{:?}", r.versions[3]);
        assert_eq!(r.versions[4].ciphers.len(), 3, "{:?}", r.versions[4]);
        assert!(r.versions[3].ciphers.iter().all(|c| c.weakness.is_empty()));
        assert_eq!((r.version.as_str(), r.chain.len(), r.trusted), ("TLS 1.3", 2, false));
        assert_eq!(r.distrust, "This computer does not know who issued it");
        assert_eq!(r.remarks[0].weight, Weight::Problem);
        assert_eq!(r.chain_pem.matches("BEGIN").count(), 2);
    }

    #[tokio::test]
    async fn one_version_and_a_lonely_certificate() {
        static OLD: &[&rustls::SupportedProtocolVersion] = &[&rustls::version::TLS12];
        let port = server(OLD, false).await;
        let r = inspect("127.0.0.1", port, "localhost", true).await.unwrap();
        assert_eq!(r.versions.iter().filter(|v| v.accepted).count(), 1);
        assert!(r.remarks.iter().any(|m| m.text.starts_with("Sends no issuer")), "{:?}", r.remarks);
        assert!(r.remarks.iter().any(|m| m.text.contains("TLS 1.3")));
    }

    #[tokio::test]
    async fn something_else_is_not_tls() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let _ = s.write_all(b"220 mail.example.com ready\r\n").await;
            }
        });
        assert!(matches!(inspect("127.0.0.1", port, "", true).await, Err(ToolError::Failed { .. })));
    }

    #[test]
    fn hello_messages_are_read() {
        let mut m = vec![2, 0, 0, 0, 3, 3];
        m.extend([0; 32]);
        m.extend([0, 0x13, 0x01, 0, 0, 6, 0, 43, 0, 2, 3, 4]);
        assert_eq!(read_hello(&m), Some((0x0304, 0x1301)));
        assert_eq!(read_hello(&m[..41]), Some((0x0303, 0x1301)));
        assert_eq!(read_hello(&[2, 0, 0]), None);
    }
}
