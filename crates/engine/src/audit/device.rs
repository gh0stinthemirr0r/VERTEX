//! Checks on device settings.

use super::{Audit, Finding, Machine, Outcome, Severity};
use vertex_estate::{Name, Zone};
use vertex_net::IpSet;
use vertex_xml::NodeRef;

const SYSTEM: &str = "devices/entry/deviceconfig/system";
const MANAGEMENT: &str = "devices/entry/deviceconfig/setting/management";
const HA: &str = "devices/entry/deviceconfig/high-availability";

/// A check of one setting. It is told where that is, if it is anywhere.
fn setting<'a>(
    a: &Audit<'a>,
    path: &str,
    check: impl Fn(&Machine<'a>, Option<NodeRef<'a>>) -> Option<Finding>,
) -> Outcome {
    a.each_with_settings(|m| match m.says(path) {
        true => m.answer(1, check(m, m.settings.node(path)).into_iter().collect(), true),
        false => m.unknown(),
    })
}

pub(super) fn cleartext_management(a: &Audit<'_>, severity: Severity) -> Outcome {
    let keys = [("disable-telnet", "Telnet"), ("disable-http", "HTTP")];
    let path = |key: &str| format!("{SYSTEM}/service/{key}");
    a.each_with_settings(|m| {
        let said: Vec<_> = keys.iter().filter(|(key, _)| m.says(&path(key))).collect();
        let on = said.iter().filter(|(key, _)| m.settings.flag(&path(key)) == Some(false));
        let findings = on.map(|(key, label)| {
            let node = m.settings.node(&path(key));
            let detail = format!("{label} is enabled on the management interface.");
            let command = m.set(node, &format!("deviceconfig system service {key} yes"));
            m.finding(node, "deviceconfig/system/service", severity, detail).with(command)
        });
        m.answer(said.len(), findings.collect(), said.len() == keys.len())
    })
}

/// Whether a list of permitted addresses keeps nobody out. Without entries it
/// does not, and with an entry such as `0.0.0.0/0` neither.
fn admits_all<'a>(permitted: impl IntoIterator<Item = NodeRef<'a>>) -> bool {
    let entries: Vec<IpSet> = permitted
        .into_iter()
        .map(|e| e.name().and_then(|n| IpSet::parse(n).ok()).unwrap_or_default())
        .collect();
    entries.is_empty() || IpSet::union_all(&entries).share_of(&IpSet::any()) >= 0.5
}

pub(super) fn open_management(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{SYSTEM}/permitted-ip");
    setting(a, &path, |m, node| {
        admits_all(m.settings.entries(&path)).then(|| {
            let detail = "The management interface accepts connections from any address.";
            m.finding(node, "deviceconfig/system/permitted-ip", severity, detail)
        })
    })
}

pub(super) fn management_profiles(a: &Audit<'_>, severity: Severity) -> Outcome {
    a.each(|m| {
        let profiles = m.settings.entries("devices/entry/network/profiles/interface-management-profile");
        let mut findings = Vec::new();
        let (mut examined, mut sure) = (0, m.has_network());
        for i in m.of(|n| &n.interfaces, |i| &i.name) {
            let Some(name) = &i.management_profile else { continue };
            let Some(p) = profiles.iter().find(|p| p.name() == Some(name)) else {
                sure = false;
                continue;
            };
            examined += 1;
            let on = |tags: &[(&'static str, &'static str)]| -> Vec<&'static str> {
                tags.iter().filter(|(tag, _)| p.flag(tag)).map(|(_, label)| *label).collect()
            };
            let clear = on(&[("telnet", "Telnet"), ("http", "HTTP")]);
            let admin =
                on(&[("https", "HTTPS"), ("ssh", "SSH"), ("snmp", "SNMP"), ("userid-service", "User-ID")]);
            let limited = !admits_all(p.child("permitted-ip").into_iter().flat_map(|l| l.entries()));
            let zone = i.zone.as_ref().and_then(|z| a.space.zone(z));
            let outside = zone.is_some_and(|z| a.external.contains(z));
            let place = format!("{} in {}", i.name, i.zone.as_deref().unwrap_or("no zone"));
            let path = format!("network/profiles/interface-management-profile/{name}");
            let mut add =
                |severity, detail: String| findings.push(m.finding(Some(*p), &path, severity, detail));
            if !clear.is_empty() {
                let level = if outside { severity } else { Severity::High };
                add(level, format!("{} is enabled on {place}.", clear.join(" and ")));
            }
            if !admin.is_empty() && !limited {
                let level = if outside { severity } else { Severity::Medium };
                add(level, format!("{} on {place} accepts any address.", admin.join(", ")));
            }
        }
        m.answer(examined, findings, sure)
    })
}

pub(super) fn banner(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{SYSTEM}/login-banner");
    setting(a, &path, |m, node| {
        let missing = m.settings.text(&path).is_none();
        missing.then(|| m.finding(node, "deviceconfig/system/login-banner", severity, "No banner is set."))
    })
}

pub(super) fn idle_timeout(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{MANAGEMENT}/idle-timeout");
    setting(a, &path, |m, node| {
        // PAN-OS signs out after an hour unless told otherwise; zero means never.
        let detail = match m.settings.number(&path).unwrap_or(60) {
            0 => "Administrators are never signed out.".to_owned(),
            m if m > 10 => format!("Administrators are signed out after {m} minutes."),
            _ => return None,
        };
        let f = m.finding(node, "deviceconfig/setting/management/idle-timeout", severity, detail);
        Some(f.with(m.set(node, "deviceconfig setting management idle-timeout 10")))
    })
}

pub(super) fn lockout(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{MANAGEMENT}/admin-lockout/failed-attempts");
    setting(a, &path, |m, node| {
        let detail = match m.settings.number(&path).unwrap_or(0) {
            0 => "Failed sign-ins never lock an account.".to_owned(),
            n if n > 10 => format!("An account locks after {n} failed attempts."),
            _ => return None,
        };
        let f = m.finding(node, "deviceconfig/setting/management/admin-lockout", severity, detail);
        let set = |what| m.set(node, &format!("deviceconfig setting management admin-lockout {what}"));
        Some(f.with(set("failed-attempts 5")).with(set("lockout-time 30")))
    })
}

pub(super) fn passwords(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = "mgt-config/password-complexity";
    setting(a, path, |m, node| {
        let enabled = m.settings.flag(&format!("{path}/enabled")) == Some(true);
        let length = m.settings.number(&format!("{path}/minimum-length")).unwrap_or(0);
        let detail = match (enabled, length) {
            (false, _) => "Password rules are off.".to_owned(),
            (true, n) if n < 12 => format!("Passwords may be as short as {} characters.", n.max(1)),
            _ => return None,
        };
        let set = |what| m.set(node, &format!("mgt-config password-complexity {what}"));
        Some(m.finding(node, path, severity, detail).with(set("enabled yes")).with(set("minimum-length 12")))
    })
}

pub(super) fn snmp(a: &Audit<'_>, severity: Severity) -> Outcome {
    setting(a, &format!("{SYSTEM}/snmp-setting/access-setting/version"), |m, node| {
        node.filter(|v| v.child("v2c").is_some())?;
        Some(m.finding(node, "deviceconfig/system/snmp-setting", severity, "SNMP version 2 is enabled."))
    })
}

pub(super) fn tls_versions(a: &Audit<'_>, severity: Severity) -> Outcome {
    a.each_with_settings(|m| {
        let profiles = m.settings.entries("shared/ssl-tls-service-profile");
        let findings = profiles.iter().filter_map(|p| {
            // Without a setting PAN-OS accepts TLS 1.0.
            let min = p.text_at("protocol-settings/min-version").unwrap_or("tls1-0");
            let label = match min {
                "tls1-0" => "1.0",
                "tls1-1" => "1.1",
                _ => return None,
            };
            let name = p.name().unwrap_or_default();
            let path = format!("shared/ssl-tls-service-profile/{name}");
            let name = vertex_estate::quote(name);
            let what = format!("shared ssl-tls-service-profile {name} protocol-settings min-version tls1-2");
            let f = m.finding(Some(*p), &path, severity, format!("Accepts TLS {label}."));
            Some(f.with(m.set(Some(*p), &what)))
        });
        match profiles.len() {
            0 if m.says("shared/ssl-tls-service-profile") => {
                Outcome::Skipped("There are no TLS service profiles.")
            }
            n => m.answer(n, findings.collect(), n > 0),
        }
    })
}

pub(super) fn update_identity(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{SYSTEM}/server-verification");
    setting(a, &path, |m, node| {
        (m.settings.flag(&path) != Some(true)).then(|| {
            let what = "deviceconfig system server-verification yes";
            m.finding(node, "deviceconfig/system/server-verification", severity, "Verification is off.")
                .with(m.set(node, what))
        })
    })
}

fn servers(a: &Audit<'_>, severity: Severity, path: &str, names: [&str; 2], what: &str) -> Outcome {
    let base = format!("{SYSTEM}/{path}");
    setting(a, &base, |m, node| {
        let count = names.iter().filter(|n| m.settings.text(&format!("{base}/{n}")).is_some()).count();
        let detail = match count {
            0 => format!("No {what} server is configured."),
            _ => format!("Only one {what} server is configured."),
        };
        (count < 2).then(|| m.finding(node, &format!("deviceconfig/system/{path}"), severity, detail))
    })
}

pub(super) fn time_servers(a: &Audit<'_>, severity: Severity) -> Outcome {
    let names = ["primary-ntp-server/ntp-server-address", "secondary-ntp-server/ntp-server-address"];
    servers(a, severity, "ntp-servers", names, "time")
}

pub(super) fn dns_servers(a: &Audit<'_>, severity: Severity) -> Outcome {
    servers(a, severity, "dns-setting/servers", ["primary", "secondary"], "DNS")
}

pub(super) fn high_availability(a: &Audit<'_>, severity: Severity) -> Outcome {
    let path = format!("{HA}/enabled");
    setting(a, &path, |m, node| {
        let on = m.settings.flag(&path) == Some(true);
        let detail = "This firewall has no partner.";
        (!on).then(|| m.finding(node, "deviceconfig/high-availability", severity, detail))
    })
}

pub(super) fn ha_monitoring(a: &Audit<'_>, severity: Severity) -> Outcome {
    a.each_with_settings(|m| {
        let enabled = format!("{HA}/enabled");
        if m.says(&enabled) && m.settings.flag(&enabled) != Some(true) {
            return Outcome::Skipped("High availability is off.");
        }
        let base = format!("{HA}/group/monitoring");
        if !m.says(&base) {
            return m.unknown();
        }
        let watches = |kind: &str| {
            let base = format!("{base}/{kind}");
            let groups = if kind == "link-monitoring" { "link-group" } else { "path-group" };
            let any = m
                .settings
                .node(&format!("{base}/{groups}"))
                .is_some_and(|g| g.descend().any(|n| n.tag() == "entry"));
            m.settings.flag(&format!("{base}/enabled")) != Some(false) && any
        };
        let blind = !watches("link-monitoring") && !watches("path-monitoring");
        let detail = "Neither links nor paths are monitored.";
        let path = "deviceconfig/high-availability/group/monitoring";
        let finding = blind.then(|| m.finding(m.settings.node(HA), path, severity, detail));
        m.answer(1, finding.into_iter().collect(), true)
    })
}

pub(super) fn updates(a: &Audit<'_>, severity: Severity) -> Outcome {
    let kinds =
        [("threats", "Applications and threats"), ("anti-virus", "Antivirus"), ("wildfire", "WildFire")];
    let path = |key: &str| format!("{SYSTEM}/update-schedule/{key}/recurring");
    a.each_with_settings(|m| {
        let said: Vec<_> = kinds.iter().filter(|(key, _)| m.says(&path(key))).collect();
        let findings = said.iter().filter_map(|(key, label)| {
            let node = m.settings.node(&path(key));
            // Real-time WildFire updates have no separate install action.
            let installs = node.is_some_and(|n| {
                n.descend()
                    .any(|x| x.tag() == "real-time" || (x.tag() == "action" && x.text().contains("install")))
            });
            let detail = match node {
                _ if installs => return None,
                None => format!("{label} updates are not scheduled."),
                Some(_) => format!("{label} updates are downloaded but not installed."),
            };
            Some(m.finding(node, "deviceconfig/system/update-schedule", severity, detail))
        });
        m.answer(said.len(), findings.collect(), said.len() == kinds.len())
    })
}

// ------------------------------------------------------------ cryptography ---

const WEAK: &[(&str, &str)] = &[
    ("des", "DES"),
    ("3des", "3DES"),
    ("null", "no encryption"),
    ("md5", "MD5"),
    ("sha1", "SHA-1"),
    ("none", "no authentication"),
    ("group1", "key group 1"),
    ("group2", "key group 2"),
    ("group5", "key group 5"),
    ("no-pfs", "no forward secrecy"),
];

/// What a profile accepts although it protects little. AES-GCM and AES-CCM show
/// by themselves that nothing was changed, so a tunnel that takes nothing else
/// has no use for the list of its authentication.
fn weak_members(profile: NodeRef<'_>, paths: &[&str]) -> Vec<&'static str> {
    let label = |m: &str| WEAK.iter().find(|(tag, _)| *tag == m).map(|(_, label)| *label);
    let mut ciphers = profile.members_at("esp/encryption").peekable();
    let sealed = ciphers.peek().is_some() && ciphers.all(|c| c.ends_with("-gcm") || c.ends_with("-ccm"));
    let used = paths.iter().filter(|p| !(sealed && **p == "esp/authentication"));
    let lists = used.flat_map(|p| profile.members_at(p)).filter_map(label);
    lists.chain(profile.text_at("dh-group").and_then(label)).collect()
}

/// Why a check of tunnels says nothing about a firewall without any.
fn without_tunnels(m: &Machine<'_>, what: &'static str) -> Outcome {
    if m.has_network() { Outcome::Skipped(what) } else { m.unknown() }
}

fn weak_vpn(
    a: &Audit<'_>,
    severity: Severity,
    kind: &str,
    paths: &[&str],
    used: impl Fn(&Machine<'_>) -> Vec<(String, String)>,
) -> Outcome {
    a.each(|m| {
        let users = used(m);
        if users.is_empty() {
            return without_tunnels(m, "There are no VPN tunnels.");
        }
        let profiles = m.settings.entries(&format!("devices/entry/network/ike/crypto-profiles/{kind}"));
        let mut findings = Vec::new();
        let mut known = 0;
        for (user, profile) in &users {
            let node = profiles.iter().find(|p| p.name() == Some(profile.as_str())).copied();
            let weak = match node {
                Some(n) => weak_members(n, paths),
                // The factory default still offers 3DES, SHA-1 and group 2.
                None if profile == "default" => vec!["3DES", "SHA-1", "key group 2"],
                None => continue,
            };
            known += 1;
            if !weak.is_empty() {
                let path = format!("network/ike/crypto-profiles/{kind}/{profile}");
                let detail = format!("{user} accepts {}.", weak.join(", "));
                findings.push(m.finding(node, &path, severity, detail));
            }
        }
        m.answer(known, findings, known == users.len())
    })
}

pub(super) fn weak_ike(a: &Audit<'_>, severity: Severity) -> Outcome {
    weak_vpn(a, severity, "ike-crypto-profiles", &["encryption", "hash", "dh-group"], |m| {
        let mut out = Vec::new();
        for g in m.settings.entries("devices/entry/network/ike/gateway") {
            let name = g.name().unwrap_or_default();
            let version = g.text_at("protocol/version").unwrap_or("ikev1");
            for v in ["ikev1", "ikev2"] {
                if version.starts_with(v) || version == "ikev2-preferred" {
                    let profile = g.text_at(&format!("protocol/{v}/ike-crypto-profile")).unwrap_or("default");
                    out.push((format!("Gateway {name}"), profile.to_owned()));
                }
            }
        }
        out.dedup();
        out
    })
}

pub(super) fn weak_ipsec(a: &Audit<'_>, severity: Severity) -> Outcome {
    let paths = ["esp/encryption", "esp/authentication", "ah/authentication"];
    weak_vpn(a, severity, "ipsec-crypto-profiles", &paths, |m| {
        let name = |p: &Option<Name>| p.as_ref().map_or_else(|| "default".to_owned(), |p| p.to_string());
        let tunnels = m.of(|n| &n.ipsec_tunnels, |t| &t.name);
        tunnels.iter().map(|t| (format!("Tunnel {}", t.name), name(&t.crypto_profile))).collect()
    })
}

pub(super) fn ikev1(a: &Audit<'_>, severity: Severity) -> Outcome {
    a.each(|m| {
        let gateways = m.of(|n| &n.ike_gateways, |g| &g.name);
        if gateways.is_empty() {
            return without_tunnels(m, "There are no VPN gateways.");
        }
        let old = gateways.iter().filter(|g| g.version.as_deref().is_none_or(|v| v == "ikev1"));
        let findings = old.map(|g| {
            let path = format!("network/ike/gateway/{}", g.name);
            let detail = format!("Gateway {} uses IKEv1 only.", g.name);
            m.finding(a.view.estate.node(g.node), &path, severity, detail)
        });
        m.answer(gateways.len(), findings.collect(), true)
    })
}

// ----------------------------------------------------------------- network ---

/// Something a zone refers to is not in this configuration.
struct Elsewhere;

/// Applies a test to every outside zone of the firewalls.
fn outside_zones(
    a: &Audit<'_>,
    test: impl Fn(&Machine<'_>, &Zone) -> Result<Option<Finding>, Elsewhere>,
) -> Outcome {
    let is_outside = |z: &&Zone| a.space.zone(&z.name).is_some_and(|i| a.external.contains(i));
    a.each(|m| {
        if !m.has_network() {
            return m.unknown();
        }
        let zones: Vec<&Zone> = m.zones().into_iter().filter(is_outside).collect();
        if zones.is_empty() {
            return Outcome::Skipped("No outside zone could be identified.");
        }
        let known: Vec<Option<Finding>> = zones.iter().filter_map(|z| test(m, z).ok()).collect();
        let (examined, sure) = (known.len(), known.len() == zones.len());
        m.answer(examined, known.into_iter().flatten().collect(), sure)
    })
}

pub(super) fn zone_protection(a: &Audit<'_>, severity: Severity) -> Outcome {
    outside_zones(a, |m, z| {
        let detail = format!("Zone {} has no zone protection profile.", z.name);
        let node = a.view.estate.node(z.node);
        let path = format!("zone/{}", z.name);
        Ok(z.protection.is_none().then(|| m.finding(node, &path, severity, detail)))
    })
}

pub(super) fn syn_cookies(a: &Audit<'_>, severity: Severity) -> Outcome {
    outside_zones(a, |m, z| {
        // A zone without a profile has a finding of its own.
        let Some(name) = z.protection.as_ref() else { return Ok(None) };
        let profiles = m.settings.entries("devices/entry/network/profiles/zone-protection-profile");
        let p = profiles.into_iter().find(|p| p.name() == Some(name)).ok_or(Elsewhere)?;
        let syn = p.at("flood/tcp-syn");
        let good = syn.is_some_and(|s| s.flag("enable") && s.child("syn-cookies").is_some());
        let detail = format!("Profile {name} on zone {} does not use SYN cookies.", z.name);
        let (node, path) = (a.view.estate.node(z.node), format!("zone/{}", z.name));
        Ok((!good).then(|| m.finding(node, &path, severity, detail)))
    })
}

pub(super) fn user_id_outside(a: &Audit<'_>, severity: Severity) -> Outcome {
    outside_zones(a, |m, z| {
        let detail = format!("User-ID is on for zone {}.", z.name);
        let (node, path) = (a.view.estate.node(z.node), format!("zone/{}", z.name));
        Ok(z.user_id.then(|| m.finding(node, &path, severity, detail)))
    })
}
