//! Deciding whether to trust a management interface.
//!
//! Most firewalls present a certificate they signed themselves. Accepting any
//! certificate would hand administrator credentials to whoever is in the
//! middle, so an unknown one is shown to the user once, and then pinned.

use crate::endpoint::Endpoint;
use crate::error::{Error, Result};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime, pem::PemObject};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use ts_rs::TS;

/// SHA-256 of a certificate.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint(pub [u8; 32]);

impl Fingerprint {
    pub fn of(certificate: &[u8]) -> Self {
        Self(Sha256::digest(certificate).into())
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, b) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(":")?;
            }
            write!(f, "{b:02X}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Fingerprint {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let text: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        let bytes = hex::decode(text).ok().and_then(|b| b.try_into().ok());
        bytes.map(Self).ok_or_else(|| Error::Malformed("not a SHA-256 fingerprint".into()))
    }
}

/// Which certificates to accept from a device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// Whatever the operating system trusts, company authorities included.
    System,
    /// Exactly this certificate.
    Pinned(Fingerprint),
    /// Certificates issued by these authorities, in PEM.
    Authority(String),
}

/// One cryptography provider for the whole process.
pub fn crypto_provider() -> Arc<CryptoProvider> {
    static PROVIDER: OnceLock<Arc<CryptoProvider>> = OnceLock::new();
    PROVIDER.get_or_init(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider())).clone()
}

/// Remembers what was presented, so that a refusal can say what it refused.
#[derive(Debug, Default)]
pub(crate) struct Presented(Mutex<Option<Vec<u8>>>);

impl Presented {
    fn set(&self, der: &[u8]) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(der.to_vec());
        }
    }

    pub fn get(&self) -> Option<Vec<u8>> {
        self.0.lock().ok()?.clone()
    }
}

#[derive(Debug)]
enum Rule {
    Exactly(Fingerprint),
    /// Only to look at a certificate; nothing is sent over such a connection.
    Anything,
    Verify(Arc<dyn ServerCertVerifier>),
}

#[derive(Debug)]
struct Verifier {
    rule: Rule,
    seen: Arc<Presented>,
    provider: Arc<CryptoProvider>,
}

/// Some appliances present version 1 certificates, which the usual code does
/// not read at all.
fn old_format(certificate: &CertificateDer<'_>) -> bool {
    rustls::server::ParsedCertificate::try_from(certificate).is_err()
}

impl Verifier {
    /// Checks a handshake with nothing but the key in the certificate.
    fn verify_with_key(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        use rustls::CertificateError::{BadEncoding, BadSignature};
        let (_, cert) = x509_parser::parse_x509_certificate(cert).map_err(|_| BadEncoding)?;
        let key = &cert.public_key().subject_public_key.data;
        let known = self.provider.signature_verification_algorithms.mapping;
        let mut suitable = known.iter().filter(|(scheme, _)| *scheme == dss.scheme).flat_map(|(_, a)| *a);
        if suitable.any(|a| a.verify_signature(key, message, dss.signature()).is_ok()) {
            return Ok(HandshakeSignatureValid::assertion());
        }
        Err(BadSignature.into())
    }
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        self.seen.set(end_entity);
        match &self.rule {
            Rule::Anything => Ok(ServerCertVerified::assertion()),
            Rule::Exactly(pin) if Fingerprint::of(end_entity) == *pin => Ok(ServerCertVerified::assertion()),
            Rule::Exactly(_) => Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            )),
            Rule::Verify(v) => {
                v.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
            }
        }
    }

    // The handshake is always verified: a pinned certificate proves nothing
    // unless the other side also holds its key.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        if old_format(cert) {
            return self.verify_with_key(message, cert, dss);
        }
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        if old_format(cert) {
            return self.verify_with_key(message, cert, dss);
        }
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

fn setup(e: impl fmt::Display) -> Error {
    Error::Malformed(format!("TLS could not be set up: {e}"))
}

fn config(rule: Rule, seen: &Arc<Presented>) -> Result<ClientConfig> {
    let provider = crypto_provider();
    let verifier = Verifier { rule, seen: seen.clone(), provider: provider.clone() };
    let mut out = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(setup)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    // PAN-OS management speaks HTTP/1.1.
    out.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(out)
}

pub(crate) fn client_config(trust: &Trust) -> Result<(ClientConfig, Arc<Presented>)> {
    let seen = Arc::new(Presented::default());
    let rule = match trust {
        Trust::Pinned(pin) => Rule::Exactly(*pin),
        Trust::System => {
            let platform = rustls_platform_verifier::Verifier::new(crypto_provider()).map_err(setup)?;
            Rule::Verify(Arc::new(platform))
        }
        Trust::Authority(pem) => {
            let mut roots = RootCertStore::empty();
            for cert in CertificateDer::pem_slice_iter(pem.as_bytes()) {
                roots.add(cert.map_err(setup)?).map_err(setup)?;
            }
            if roots.is_empty() {
                return Err(Error::Malformed("the file contains no certificate".into()));
            }
            let builder = rustls::client::WebPkiServerVerifier::builder_with_provider(
                Arc::new(roots),
                crypto_provider(),
            );
            Rule::Verify(builder.build().map_err(setup)?)
        }
    };
    Ok((config(rule, &seen)?, seen))
}

/// What a device presented, for somebody to compare with the device's console.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Certificate {
    pub fingerprint: String,
    pub subject: String,
    pub issuer: String,
    pub names: Vec<String>,
    pub not_before: String,
    pub not_after: String,
    pub self_signed: bool,
    /// The operating system already trusts it for this host.
    pub trusted: bool,
}

impl Certificate {
    pub fn parse(der: &[u8]) -> Result<Self> {
        use x509_parser::prelude::*;
        let (_, cert) = X509Certificate::from_der(der).map_err(|e| Error::Malformed(e.to_string()))?;
        let san = cert.subject_alternative_name().ok().flatten();
        let names = san.iter().flat_map(|s| &s.value.general_names).filter_map(|n| match n {
            GeneralName::DNSName(d) => Some((*d).to_owned()),
            GeneralName::IPAddress(b) => match b.len() {
                4 => <[u8; 4]>::try_from(*b).ok().map(|b| std::net::IpAddr::from(b).to_string()),
                16 => <[u8; 16]>::try_from(*b).ok().map(|b| std::net::IpAddr::from(b).to_string()),
                _ => None,
            },
            _ => None,
        });
        let time = |t: ASN1Time| {
            jiff::Timestamp::from_second(t.timestamp())
                .map_or_else(|_| t.to_string(), |t| t.strftime("%Y-%m-%d").to_string())
        };
        Ok(Self {
            fingerprint: Fingerprint::of(der).to_string(),
            subject: cert.subject().to_string(),
            issuer: cert.issuer().to_string(),
            names: names.collect(),
            not_before: time(cert.validity().not_before),
            not_after: time(cert.validity().not_after),
            self_signed: cert.subject() == cert.issuer(),
            trusted: false,
        })
    }
}

/// Reads the certificate a device presents, without sending it anything.
pub async fn inspect_certificate(endpoint: &Endpoint, timeout: Duration) -> Result<Certificate> {
    let host = endpoint.to_string();
    let name = ServerName::try_from(endpoint.host.clone()).map_err(|_| Error::Endpoint(host.clone()))?;
    let shake = async |rule: Rule| -> Result<Vec<u8>> {
        let seen = Arc::new(Presented::default());
        let connector = tokio_rustls::TlsConnector::from(Arc::new(config(rule, &seen)?));
        let unreachable =
            |e: std::io::Error| Error::Unreachable { host: host.clone(), reason: crate::error::why(&e) };
        let work = async {
            let tcp = vertex_net::dial(&endpoint.host, endpoint.port).await?;
            connector.connect(name.clone(), tcp).await.map(drop)
        };
        match tokio::time::timeout(timeout, work).await {
            Err(_) => Err(Error::Timeout { host: host.clone(), seconds: timeout.as_secs() }),
            Ok(Err(e)) => Err(unreachable(e)),
            Ok(Ok(())) => seen.get().ok_or_else(|| Error::Malformed("no certificate was presented".into())),
        }
    };
    let der = shake(Rule::Anything).await?;
    let mut out = Certificate::parse(&der)?;
    if let Ok(platform) = rustls_platform_verifier::Verifier::new(crypto_provider()) {
        out.trusted = shake(Rule::Verify(Arc::new(platform))).await.is_ok();
    }
    Ok(out)
}
