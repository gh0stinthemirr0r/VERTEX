//! GhostDNS - DNS Toolkit Commands
//!
//! Tauri commands for DNS operations including:
//! - Multi-resolver comparison
//! - Reverse DNS lookups
//! - DNS propagation checking

use chrono::Utc;
use hickory_resolver::config::{ResolverConfig, ResolverOpts, NameServerConfig, Protocol};
use hickory_resolver::TokioAsyncResolver;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};
use tracing::info;

use super::types::*;

// ============================================================================
// DNS RESOLVER COMPARISON
// ============================================================================

/// Compare DNS results across multiple resolvers
#[tauri::command]
pub async fn ghostdns_compare_resolvers(
    domain: String,
    record_type: RecordType,
) -> Result<Vec<ResolverResult>, String> {
    tracing::info!("GhostDNS compare resolvers: domain={}, record_type={:?}", domain, record_type);

    let resolvers = Resolver::all_public();
    tracing::debug!("Using {} resolvers", resolvers.len());

    let mut results = Vec::new();

    for resolver in resolvers {
        tracing::debug!("Querying resolver: {}", resolver.name);
        let result = query_resolver(&domain, record_type, &resolver).await;
        tracing::debug!("Resolver {} returned {} records, error: {:?}",
            resolver.name, result.records.len(), result.error);
        results.push(result);
    }

    tracing::info!("Completed DNS comparison with {} results", results.len());
    Ok(results)
}

/// Quick DNS lookup using system resolver
#[tauri::command]
pub async fn ghostdns_quick_lookup(
    domain: String,
    record_type: RecordType,
) -> Result<Vec<DnsRecord>, String> {
    info!("GhostDNS quick lookup: {} {:?}", domain, record_type);

    let resolver = TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

    let records = match record_type {
        RecordType::A => {
            let response = resolver.ipv4_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|rdata| {
                    let ip: Ipv4Addr = rdata.0;
                    DnsRecord {
                        name: domain.clone(),
                        record_type: RecordType::A,
                        ttl: 0,
                        data: RecordData::A { address: ip },
                        raw: ip.to_string(),
                    }
                })
                .collect()
        }
        RecordType::AAAA => {
            let response = resolver.ipv6_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|rdata| {
                    let ip: Ipv6Addr = rdata.0;
                    DnsRecord {
                        name: domain.clone(),
                        record_type: RecordType::AAAA,
                        ttl: 0,
                        data: RecordData::AAAA { address: ip },
                        raw: ip.to_string(),
                    }
                })
                .collect()
        }
        RecordType::MX => {
            let response = resolver.mx_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|mx| DnsRecord {
                    name: domain.clone(),
                    record_type: RecordType::MX,
                    ttl: 0,
                    data: RecordData::MX {
                        preference: mx.preference(),
                        exchange: mx.exchange().to_string(),
                    },
                    raw: format!("{} {}", mx.preference(), mx.exchange()),
                })
                .collect()
        }
        RecordType::TXT => {
            let response = resolver.txt_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|txt| {
                    let text: Vec<String> = txt.iter()
                        .map(|s| String::from_utf8_lossy(s).to_string())
                        .collect();
                    DnsRecord {
                        name: domain.clone(),
                        record_type: RecordType::TXT,
                        ttl: 0,
                        data: RecordData::TXT { text: text.clone() },
                        raw: text.join(" "),
                    }
                })
                .collect()
        }
        RecordType::NS => {
            let response = resolver.ns_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|ns| DnsRecord {
                    name: domain.clone(),
                    record_type: RecordType::NS,
                    ttl: 0,
                    data: RecordData::NS { nameserver: ns.to_string() },
                    raw: ns.to_string(),
                })
                .collect()
        }
        RecordType::SOA => {
            let response = resolver.soa_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|soa| DnsRecord {
                    name: domain.clone(),
                    record_type: RecordType::SOA,
                    ttl: 0,
                    data: RecordData::SOA {
                        mname: soa.mname().to_string(),
                        rname: soa.rname().to_string(),
                        serial: soa.serial(),
                        refresh: soa.refresh() as u32,
                        retry: soa.retry() as u32,
                        expire: soa.expire() as u32,
                        minimum: soa.minimum(),
                    },
                    raw: format!("{} {} {}", soa.mname(), soa.rname(), soa.serial()),
                })
                .collect()
        }
        _ => {
            // For other types, try A record as fallback
            let response = resolver.ipv4_lookup(&domain).await
                .map_err(|e| e.to_string())?;
            response.iter()
                .map(|rdata| {
                    let ip: Ipv4Addr = rdata.0;
                    DnsRecord {
                        name: domain.clone(),
                        record_type: RecordType::A,
                        ttl: 0,
                        data: RecordData::A { address: ip },
                        raw: ip.to_string(),
                    }
                })
                .collect()
        }
    };

    Ok(records)
}

/// Perform reverse DNS lookup
#[tauri::command]
pub async fn ghostdns_reverse_lookup(
    address: String,
) -> Result<PtrResult, String> {
    info!("GhostDNS reverse lookup: {}", address);

    let ip: IpAddr = address.parse()
        .map_err(|_| "Invalid IP address".to_string())?;

    let resolver = TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

    match resolver.reverse_lookup(ip).await {
        Ok(response) => {
            let hostnames: Vec<String> = response.iter()
                .map(|name| name.to_string().trim_end_matches('.').to_string())
                .collect();

            // Generate PTR name
            let ptr_name = match ip {
                IpAddr::V4(ipv4) => {
                    let octets = ipv4.octets();
                    format!("{}.{}.{}.{}.in-addr.arpa",
                        octets[3], octets[2], octets[1], octets[0])
                }
                IpAddr::V6(ipv6) => {
                    let segments = ipv6.segments();
                    let hex_chars: Vec<char> = segments.iter()
                        .flat_map(|s| format!("{:04x}", s).chars().rev().collect::<Vec<_>>())
                        .collect();
                    let hex: String = hex_chars.iter()
                        .enumerate()
                        .flat_map(|(i, c)| {
                            if i > 0 { vec!['.', *c] } else { vec![*c] }
                        })
                        .collect();
                    format!("{}.ip6.arpa", hex)
                }
            };

            Ok(PtrResult {
                address,
                ptr_name,
                hostnames,
                error: None,
            })
        }
        Err(e) => {
            Ok(PtrResult {
                address: address.clone(),
                ptr_name: String::new(),
                hostnames: vec![],
                error: Some(e.to_string()),
            })
        }
    }
}

/// Check DNS propagation across global servers
#[tauri::command]
pub async fn ghostdns_check_propagation(
    domain: String,
    record_type: String,
) -> Result<PropagationResult, String> {
    info!("GhostDNS propagation check: {} {}", domain, record_type);

    let rec_type = RecordType::from_str(&record_type)
        .unwrap_or(RecordType::A);

    // Use multiple global DNS servers
    let propagation_servers = vec![
        ("Google (US)", "8.8.8.8"),
        ("Cloudflare (US)", "1.1.1.1"),
        ("Quad9 (US)", "9.9.9.9"),
        ("OpenDNS (US)", "208.67.222.222"),
        ("CleanBrowsing (EU)", "185.228.168.9"),
        ("AdGuard (EU)", "94.140.14.14"),
    ];

    let mut checks = Vec::new();
    let mut success_count = 0;

    for (name, ip) in propagation_servers {
        let start = Instant::now();

        // Create resolver for this specific server
        let socket_addr: SocketAddr = format!("{}:53", ip).parse().unwrap();
        let name_server = NameServerConfig::new(socket_addr, Protocol::Udp);

        let mut config = ResolverConfig::new();
        config.add_name_server(name_server);

        let mut opts = ResolverOpts::default();
        opts.timeout = Duration::from_secs(5);

        let resolver = TokioAsyncResolver::tokio(config, opts);

        let (records, error) = match rec_type {
            RecordType::A => {
                match resolver.ipv4_lookup(&domain).await {
                    Ok(response) => {
                        let recs: Vec<DnsRecord> = response.iter()
                            .map(|rdata| {
                                let ip: Ipv4Addr = rdata.0;
                                DnsRecord {
                                    name: domain.clone(),
                                    record_type: RecordType::A,
                                    ttl: 0,
                                    data: RecordData::A { address: ip },
                                    raw: ip.to_string(),
                                }
                            })
                            .collect();
                        (recs, None)
                    }
                    Err(e) => (vec![], Some(e.to_string()))
                }
            }
            RecordType::AAAA => {
                match resolver.ipv6_lookup(&domain).await {
                    Ok(response) => {
                        let recs: Vec<DnsRecord> = response.iter()
                            .map(|rdata| {
                                let ip: Ipv6Addr = rdata.0;
                                DnsRecord {
                                    name: domain.clone(),
                                    record_type: RecordType::AAAA,
                                    ttl: 0,
                                    data: RecordData::AAAA { address: ip },
                                    raw: ip.to_string(),
                                }
                            })
                            .collect();
                        (recs, None)
                    }
                    Err(e) => (vec![], Some(e.to_string()))
                }
            }
            _ => {
                // Default to A record for unsupported types
                match resolver.ipv4_lookup(&domain).await {
                    Ok(response) => {
                        let recs: Vec<DnsRecord> = response.iter()
                            .map(|rdata| {
                                let ip: Ipv4Addr = rdata.0;
                                DnsRecord {
                                    name: domain.clone(),
                                    record_type: RecordType::A,
                                    ttl: 0,
                                    data: RecordData::A { address: ip },
                                    raw: ip.to_string(),
                                }
                            })
                            .collect();
                        (recs, None)
                    }
                    Err(e) => (vec![], Some(e.to_string()))
                }
            }
        };

        let response_time = start.elapsed().as_secs_f64() * 1000.0;
        let has_records = !records.is_empty();

        if has_records {
            success_count += 1;
        }

        checks.push(PropagationCheck {
            server_name: name.to_string(),
            server_location: name.to_string(),
            records,
            matches_expected: has_records,
            response_time_ms: response_time,
            error,
        });
    }

    let total = checks.len();
    let propagation_percent = (success_count as f64 / total as f64) * 100.0;
    let fully_propagated = success_count == total;

    Ok(PropagationResult {
        domain,
        record_type: rec_type,
        checks,
        propagation_percent,
        fully_propagated,
    })
}

/// Get list of available DNS resolvers
#[tauri::command]
pub async fn ghostdns_get_resolvers() -> Vec<Resolver> {
    Resolver::all_public()
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn query_resolver(domain: &str, record_type: RecordType, resolver: &Resolver) -> ResolverResult {
    let start = Instant::now();

    // Get the first address from the resolver
    let ip_str = resolver.addresses.first()
        .map(|s| s.as_str())
        .unwrap_or("8.8.8.8");

    let socket_addr: SocketAddr = format!("{}:53", ip_str).parse()
        .unwrap_or_else(|_| "8.8.8.8:53".parse().unwrap());

    let name_server = NameServerConfig::new(socket_addr, Protocol::Udp);

    let mut config = ResolverConfig::new();
    config.add_name_server(name_server);

    let mut opts = ResolverOpts::default();
    opts.timeout = Duration::from_secs(5);

    let dns_resolver = TokioAsyncResolver::tokio(config, opts);

    let (records, error) = match record_type {
        RecordType::A => {
            match dns_resolver.ipv4_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|rdata| {
                            let ip: Ipv4Addr = rdata.0;
                            DnsRecord {
                                name: domain.to_string(),
                                record_type: RecordType::A,
                                ttl: 0,
                                data: RecordData::A { address: ip },
                                raw: ip.to_string(),
                            }
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
        RecordType::AAAA => {
            match dns_resolver.ipv6_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|rdata| {
                            let ip: Ipv6Addr = rdata.0;
                            DnsRecord {
                                name: domain.to_string(),
                                record_type: RecordType::AAAA,
                                ttl: 0,
                                data: RecordData::AAAA { address: ip },
                                raw: ip.to_string(),
                            }
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
        RecordType::MX => {
            match dns_resolver.mx_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|mx| DnsRecord {
                            name: domain.to_string(),
                            record_type: RecordType::MX,
                            ttl: 0,
                            data: RecordData::MX {
                                preference: mx.preference(),
                                exchange: mx.exchange().to_string(),
                            },
                            raw: format!("{} {}", mx.preference(), mx.exchange()),
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
        RecordType::TXT => {
            match dns_resolver.txt_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|txt| {
                            let text: Vec<String> = txt.iter()
                                .map(|s| String::from_utf8_lossy(s).to_string())
                                .collect();
                            DnsRecord {
                                name: domain.to_string(),
                                record_type: RecordType::TXT,
                                ttl: 0,
                                data: RecordData::TXT { text: text.clone() },
                                raw: text.join(" "),
                            }
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
        RecordType::NS => {
            match dns_resolver.ns_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|ns| DnsRecord {
                            name: domain.to_string(),
                            record_type: RecordType::NS,
                            ttl: 0,
                            data: RecordData::NS { nameserver: ns.to_string() },
                            raw: ns.to_string(),
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
        _ => {
            // Default to A record
            match dns_resolver.ipv4_lookup(domain).await {
                Ok(response) => {
                    let recs: Vec<DnsRecord> = response.iter()
                        .map(|rdata| {
                            let ip: Ipv4Addr = rdata.0;
                            DnsRecord {
                                name: domain.to_string(),
                                record_type: RecordType::A,
                                ttl: 0,
                                data: RecordData::A { address: ip },
                                raw: ip.to_string(),
                            }
                        })
                        .collect();
                    (recs, None)
                }
                Err(e) => (vec![], Some(e.to_string()))
            }
        }
    };

    let response_time = start.elapsed().as_secs_f64() * 1000.0;

    ResolverResult {
        resolver: resolver.clone(),
        records,
        response_time_ms: response_time,
        error,
        queried_at: Utc::now(),
    }
}
