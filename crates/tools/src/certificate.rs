//! What certificates say, and what is wrong with them before a firewall,
//! browser or client finds out.

use crate::{Result, ToolError};
use jiff::Timestamp;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, CertificateSigningRequestDer, PrivateKeyDer};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_net::plural;
use vertex_panos::{Certificate, Fingerprint};
use x509_parser::prelude::*;
use x509_parser::public_key::PublicKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Weight {
    Note,
    Warning,
    Problem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Remark {
    pub weight: Weight,
    pub text: String,
}

impl Remark {
    pub(crate) fn new(weight: Weight, text: impl Into<String>) -> Self {
        Self { weight, text: text.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CertificateInfo {
    pub subject: String,
    pub common_name: String,
    pub issuer: String,
    pub serial: String,
    pub names: Vec<String>,
    pub not_before: String,
    pub not_after: String,
    /// Negative once it has expired.
    pub days_left: i64,
    /// `RSA 2048`, `ECDSA P-256` and so on.
    pub key: String,
    pub signature: String,
    /// May sign other certificates.
    pub authority: bool,
    pub self_signed: bool,
    pub usages: Vec<String>,
    pub sha256: String,
    pub remarks: Vec<Remark>,
}

fn key_of(cert: &X509Certificate<'_>) -> (String, Option<Remark>) {
    let weak = |bits| {
        (bits < 2048)
            .then(|| Remark::new(Weight::Problem, format!("An RSA key of {bits} bits can be broken")))
    };
    match cert.public_key().parsed() {
        Ok(PublicKey::RSA(k)) => {
            // `key_size` rounds a leading zero byte in, so ask for the bits that count.
            let bits = k.modulus.iter().skip_while(|b| **b == 0).count() * 8;
            (format!("RSA {bits}"), weak(bits))
        }
        Ok(PublicKey::EC(k)) => {
            let bits = match k.key_size() {
                528 => 521,
                n => n,
            };
            (format!("ECDSA P-{bits}"), None)
        }
        Ok(PublicKey::DSA(_)) => {
            ("DSA".into(), Some(Remark::new(Weight::Problem, "DSA keys are no longer accepted anywhere")))
        }
        _ => (algorithm(&cert.public_key().algorithm.algorithm.to_id_string()), None),
    }
}

fn algorithm(oid: &str) -> String {
    match oid {
        "1.2.840.113549.1.1.4" => "MD5 with RSA",
        "1.2.840.113549.1.1.5" => "SHA-1 with RSA",
        "1.2.840.113549.1.1.10" => "RSA-PSS",
        "1.2.840.113549.1.1.11" => "SHA-256 with RSA",
        "1.2.840.113549.1.1.12" => "SHA-384 with RSA",
        "1.2.840.113549.1.1.13" => "SHA-512 with RSA",
        "1.2.840.10045.4.1" => "SHA-1 with ECDSA",
        "1.2.840.10045.4.3.2" => "SHA-256 with ECDSA",
        "1.2.840.10045.4.3.3" => "SHA-384 with ECDSA",
        "1.2.840.10045.4.3.4" => "SHA-512 with ECDSA",
        "1.3.101.112" => "Ed25519",
        "1.3.101.113" => "Ed448",
        "2.16.840.1.101.3.4.3.17" => "ML-DSA-44",
        "2.16.840.1.101.3.4.3.18" => "ML-DSA-65",
        "2.16.840.1.101.3.4.3.19" => "ML-DSA-87",
        other => other,
    }
    .to_owned()
}

fn usages(cert: &X509Certificate<'_>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Ok(Some(u)) = cert.key_usage() {
        out.extend(u.value.to_string().split(", ").filter(|s| !s.is_empty()).map(str::to_owned));
    }
    if let Ok(Some(e)) = cert.extended_key_usage() {
        let e = e.value;
        let known = [
            (e.any, "Any purpose"),
            (e.server_auth, "Server"),
            (e.client_auth, "Client"),
            (e.code_signing, "Code signing"),
            (e.email_protection, "Email"),
            (e.time_stamping, "Time stamping"),
            (e.ocsp_signing, "OCSP signing"),
        ];
        out.extend(known.into_iter().filter(|(set, _)| *set).map(|(_, name)| name.to_owned()));
        out.extend(e.other.iter().map(asn1_oid));
    }
    out
}

fn asn1_oid(oid: &x509_parser::der_parser::oid::Oid<'_>) -> String {
    match oid.to_id_string().as_str() {
        "1.3.6.1.5.5.7.3.17" => "IPsec".into(),
        "1.3.6.1.5.5.8.2.2" => "IKE".into(),
        "1.3.6.1.4.1.311.20.2.2" => "Smart card".into(),
        other => other.to_owned(),
    }
}

pub fn describe(der: &[u8], now: Timestamp) -> Result<CertificateInfo> {
    let bad = |e: &dyn std::fmt::Display| ToolError::Input(format!("This is not a certificate: {e}"));
    let (_, cert) = X509Certificate::from_der(der).map_err(|e| bad(&e))?;
    let base = Certificate::parse(der).map_err(|e| bad(&e))?;
    let end = cert.validity().not_after.timestamp();
    let begin = cert.validity().not_before.timestamp();
    let days_left = (end - now.as_second()).div_euclid(86_400);
    let authority = cert.is_ca();
    let signature = algorithm(&cert.signature_algorithm.algorithm.to_id_string());
    let (key, weak_key) = key_of(&cert);

    let mut remarks: Vec<Remark> = Vec::new();
    let mut remark = |w, t: String| remarks.push(Remark::new(w, t));
    let days = plural(days_left.unsigned_abs() as usize, "day", "days");
    if days_left < 0 {
        remark(Weight::Problem, format!("Expired {days} ago"));
    } else if days_left <= 30 {
        remark(Weight::Warning, format!("Expires in {days}"));
    }
    if begin > now.as_second() {
        remark(Weight::Problem, format!("Not valid before {}", base.not_before));
    }
    if !base.self_signed && (signature.starts_with("SHA-1") || signature.starts_with("MD5")) {
        remark(Weight::Problem, format!("Signed with {signature}, which is refused today"));
    }
    if !authority && base.names.is_empty() {
        remark(Weight::Warning, "Has no alternative names. Clients ignore the common name.".into());
    }
    let days = (end - begin) / 86_400;
    if !authority && !base.self_signed && days > 398 {
        remark(
            Weight::Note,
            format!("Valid for {days} days. Browsers refuse public certificates over 398 days."),
        );
    }
    remarks.extend(weak_key);
    remarks.sort_by_key(|r| std::cmp::Reverse(r.weight));

    let common_name = cert.subject().iter_common_name().find_map(|c| c.as_str().ok()).unwrap_or_default();
    Ok(CertificateInfo {
        common_name: common_name.to_owned(),
        subject: base.subject,
        issuer: base.issuer,
        serial: cert.raw_serial_as_string().to_uppercase(),
        names: base.names,
        not_before: base.not_before,
        not_after: base.not_after,
        days_left,
        key,
        signature,
        authority,
        self_signed: base.self_signed,
        usages: usages(&cert),
        sha256: Fingerprint::of(der).to_string(),
        remarks,
    })
}

/// A file with certificates, as it would be imported into a firewall.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    /// In the order of the file.
    pub certificates: Vec<CertificateInfo>,
    pub keys: u32,
    pub requests: u32,
    /// Whether each certificate is followed by its issuer.
    pub ordered: bool,
    pub remarks: Vec<Remark>,
    /// The same certificates in the right order.
    pub sorted: Option<String>,
}

/// Server first, then each issuer. Certificates that fit nowhere come last.
fn order(all: &[Vec<u8>]) -> Vec<usize> {
    let parsed: Vec<_> = all.iter().map(|d| X509Certificate::from_der(d).map(|(_, c)| c).ok()).collect();
    let signs = |a: usize, b: usize| {
        let (Some(a), Some(b)) =
            (parsed.get(a).and_then(Option::as_ref), parsed.get(b).and_then(Option::as_ref))
        else {
            return false;
        };
        a.subject() == b.issuer() && a.subject() != b.subject()
    };
    let any = 0..all.len();
    // The one at the end signs nothing else.
    let leaf = any.clone().find(|i| !any.clone().any(|j| signs(*i, j)));
    let mut out: Vec<usize> = leaf.into_iter().collect();
    while let Some(next) = out.last().and_then(|l| any.clone().find(|i| !out.contains(i) && signs(*i, *l))) {
        out.push(next);
    }
    let rest: Vec<usize> = any.filter(|i| !out.contains(i)).collect();
    out.extend(rest);
    out
}

pub(crate) fn pem(der: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(der.len() * 4 / 3 + 8);
    for c in der.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            let digit = SET[(n >> (18 - 6 * i) & 63) as usize];
            text.push(if i > c.len() { '=' } else { char::from(digit) });
        }
    }
    let lines: Vec<&str> = (0..text.len()).step_by(64).map(|i| &text[i..text.len().min(i + 64)]).collect();
    format!("-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n", lines.join("\n"))
}

/// Whether the chain in `all` proves itself, signature by signature.
fn broken_links(all: &[Vec<u8>]) -> Vec<String> {
    let mut out = Vec::new();
    for pair in all.windows(2) {
        let (Ok((_, child)), Ok((_, parent))) =
            (X509Certificate::from_der(&pair[0]), X509Certificate::from_der(&pair[1]))
        else {
            continue;
        };
        if child.issuer() != parent.subject() {
            out.push(format!("\"{}\" was not issued by \"{}\"", child.subject(), parent.subject()));
        } else if !parent.is_ca() {
            out.push(format!("\"{}\" may not issue certificates", parent.subject()));
        }
    }
    out
}

/// Reads PEM text, or a single certificate in DER.
pub fn read_bundle(data: &[u8], now: Timestamp) -> Result<Bundle> {
    let text = String::from_utf8_lossy(data);
    let mut ders: Vec<Vec<u8>> =
        CertificateDer::pem_slice_iter(data).filter_map(|c| c.ok()).map(|c| c.as_ref().to_vec()).collect();
    if ders.is_empty() && !text.contains("-----BEGIN") && X509Certificate::from_der(data).is_ok() {
        ders.push(data.to_vec());
    }
    let keys = PrivateKeyDer::pem_slice_iter(data).filter(Result::is_ok).count() as u32
        + text.matches("-----BEGIN ENCRYPTED PRIVATE KEY").count() as u32;
    let requests = CertificateSigningRequestDer::pem_slice_iter(data).filter(Result::is_ok).count() as u32;
    if ders.is_empty() && keys + requests == 0 {
        return Err(ToolError::Input("There is no certificate, request or key in here".into()));
    }
    let certificates = ders.iter().map(|d| describe(d, now)).collect::<Result<Vec<_>>>()?;
    let right = order(&ders);
    let ordered = right.iter().enumerate().all(|(i, n)| i == *n);
    let sorted: Vec<Vec<u8>> = right.iter().map(|i| ders[*i].clone()).collect();

    let mut remarks = Vec::new();
    if !ordered {
        let text = "The certificates are not in order. Clients expect the server's certificate first, then each issuer.";
        remarks.push(Remark::new(Weight::Problem, text));
    }
    remarks.extend(broken_links(&sorted).into_iter().map(|t| Remark::new(Weight::Problem, t)));
    if let Some(last) = right.last().and_then(|i| certificates.get(*i)) {
        if last.self_signed && certificates.len() > 1 {
            let text =
                "The root is included. Clients already have it, so it only makes every connection longer.";
            remarks.push(Remark::new(Weight::Note, text));
        } else if !last.self_signed && !last.authority {
            let text = format!(
                "The issuer \"{}\" is missing. Clients that do not know it will refuse.",
                last.issuer
            );
            remarks.push(Remark::new(Weight::Warning, text));
        }
    }
    if keys > 0 {
        let text = "The file contains a private key. Whoever has the file can pose as this server.";
        remarks.push(Remark::new(Weight::Note, text));
    }
    remarks.sort_by_key(|r| std::cmp::Reverse(r.weight));
    let sorted = (!ordered).then(|| sorted.iter().map(|d| pem(d)).collect());
    Ok(Bundle { certificates, keys, requests, ordered, remarks, sorted })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};

    /// A root, an intermediate and a server certificate, with the server's key.
    pub(crate) fn chain(names: &[&str]) -> (Vec<Vec<u8>>, Vec<u8>) {
        let authority = |name: &str| {
            let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
            p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
            p.distinguished_name.push(DnType::CommonName, name);
            p
        };
        let root =
            CertifiedIssuer::self_signed(authority("Test Root"), KeyPair::generate().unwrap()).unwrap();
        let middle =
            CertifiedIssuer::signed_by(authority("Test Issuing"), KeyPair::generate().unwrap(), &root)
                .unwrap();
        let key = KeyPair::generate().unwrap();
        let mut p =
            CertificateParams::new(names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).unwrap();
        p.distinguished_name.push(DnType::CommonName, names.first().copied().unwrap_or("nameless"));
        let leaf = p.signed_by(&key, &middle).unwrap();
        let all = vec![leaf.der().to_vec(), middle.der().to_vec(), root.der().to_vec()];
        (all, key.serialize_der())
    }

    #[test]
    fn chains_are_put_in_order() {
        let (all, _) = chain(&["www.example.com"]);
        let now = Timestamp::now();
        let good = read_bundle([pem(&all[0]), pem(&all[1])].concat().as_bytes(), now).unwrap();
        assert!(good.ordered && good.sorted.is_none(), "{:?}", good.remarks);
        assert_eq!(good.certificates[0].common_name, "www.example.com");
        assert_eq!(
            (good.certificates[0].key.as_str(), good.certificates[1].authority),
            ("ECDSA P-384", true)
        );

        let mixed = read_bundle([pem(&all[2]), pem(&all[0]), pem(&all[1])].concat().as_bytes(), now).unwrap();
        assert!(!mixed.ordered && mixed.remarks[0].weight == Weight::Problem);
        let again = read_bundle(mixed.sorted.unwrap().as_bytes(), now).unwrap();
        assert!(again.ordered && again.certificates[0].common_name == "www.example.com");

        let gap = read_bundle([pem(&all[0]), pem(&all[2])].concat().as_bytes(), now).unwrap();
        assert!(gap.remarks.iter().any(|r| r.text.contains("was not issued by")), "{:?}", gap.remarks);
        let alone = read_bundle(&all[0], now).unwrap();
        assert!(alone.remarks.iter().any(|r| r.text.contains("is missing")), "{:?}", alone.remarks);
        assert!(read_bundle(b"nothing", now).is_err());
    }

    #[test]
    fn expiry_and_weakness_are_told() {
        let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
        p.not_before = rcgen::date_time_ymd(2020, 1, 1);
        p.not_after = rcgen::date_time_ymd(2022, 1, 1);
        let c = p.self_signed(&KeyPair::generate().unwrap()).unwrap();
        let at = |t: &str| describe(c.der(), t.parse().unwrap()).unwrap();
        let old = at("2022-01-11T00:00:00Z");
        assert_eq!((old.days_left, old.remarks[0].text.as_str()), (-10, "Expired 10 days ago"));
        assert!(at("2021-12-22T00:00:00Z").remarks[0].text.contains("10 days"));
        assert!(at("2019-01-01T00:00:00Z").remarks[0].text.starts_with("Not valid before"));
        assert!(old.remarks.iter().any(|r| r.text.contains("no alternative names")));
    }
}
