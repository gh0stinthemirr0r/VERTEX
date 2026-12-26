//! The same session across every firewall on its way.

use crate::compile::Context;
use crate::packet::Packet;
use crate::route::{Egress, Fib, Hop, owner_of};
use crate::trace::{Outcome, Trace, trace};
use crate::view::{PolicyView, Target};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use ts_rs::TS;
use vertex_estate::{DestinationNat, Device, Estate, Name, Resolver};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PathHop {
    pub device: String,
    pub serial: String,
    /// The virtual system it arrives in.
    pub vsys: String,
    pub trace: Trace,
    /// What lies before this firewall and is not known here, such as a
    /// provider's router.
    pub gap: Option<String>,
    /// Whether its routes came from the firewall itself.
    pub live_routes: bool,
}

/// What firewalls have told about themselves, by serial number.
#[derive(Default)]
pub struct Told {
    /// Their routes as they are now, instead of those in the configuration.
    pub routes: FxHashMap<String, Fib>,
    /// Those that stand by while the other half of the pair does the work.
    pub standby: FxHashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Path {
    pub hops: Vec<PathHop>,
    /// How the walk ended.
    pub ending: String,
    pub outcome: Outcome,
}

/// Longest path followed.
const MAX_HOPS: usize = 12;

/// Walks a session through the firewalls of an estate, using their interface
/// addresses to work out who receives it next.
pub fn path(estate: &Estate, context: &Context, told: &Told, packet: &Packet) -> Option<Path> {
    let configured: Vec<(&Device, Fib)> = estate
        .devices
        .iter()
        .filter(|d| !told.standby.contains(&*d.serial))
        .filter_map(|d| Some((d, Fib::from_config(estate.network(d.network?)))))
        .collect();
    let tables: Vec<(&Device, &Fib)> =
        configured.iter().map(|(d, own)| (*d, told.routes.get(&*d.serial).unwrap_or(own))).collect();
    let mut packet = packet.clone();
    let mut hops: Vec<PathHop> = Vec::new();
    let mut gap = None;
    let mut at = match entry(&tables, packet.source) {
        Some(at) => at,
        None => {
            // Somebody from elsewhere arrives where the address is at home.
            let at = home(estate, &tables, packet.destination)?;
            gap = Some(format!("{} is behind none of these firewalls.", packet.source));
            at
        }
    };
    loop {
        let (device, fib) = &tables[at];
        let vsys = arrival(estate, device, fib, packet.source)?;
        let view = PolicyView::new(estate, &Target::Device { device: device.id, vsys: vsys.clone() })?;
        let t = trace(&view, context, Some(fib), &packet);
        let (outcome, gateway) = (t.outcome, t.gateway);
        packet.source = t.sent_source;
        packet.destination = t.sent_destination;
        packet.port = t.sent_port;
        // Zones belong to one firewall only.
        (packet.from, packet.to) = (None, None);
        hops.push(PathHop {
            device: device.label().to_string(),
            serial: device.serial.to_string(),
            vsys: vsys.to_string(),
            trace: t,
            gap: gap.take(),
            live_routes: told.routes.contains_key(&*device.serial),
        });
        let end = |hops, ending: String, outcome| Some(Path { hops, ending, outcome });
        let label = device.label();
        if outcome != Outcome::Allowed {
            let ending = match outcome {
                Outcome::Unclear => format!("The configuration of {label} does not settle the next step."),
                _ => format!("The session stops at {label}."),
            };
            return end(hops, ending, outcome);
        }
        let Some(gateway) = gateway else {
            return end(hops, format!("Delivered on a network attached to {label}."), outcome);
        };
        let known = |ip: IpAddr| {
            tables
                .iter()
                .position(|(d, _)| d.network.is_some_and(|n| owner_of(estate.network(n), ip).is_some()))
        };
        let next = known(gateway).or_else(|| {
            let there = home(estate, &tables, packet.destination)?;
            let new = hops.iter().all(|h| h.serial != *tables[there].0.serial);
            new.then(|| {
                gap = Some(format!("{label} hands it to {gateway}, which is not known here."));
                there
            })
        });
        match next {
            None => {
                let ending = format!("Leaves {label} towards {gateway}, which is not a known firewall.");
                return end(hops, ending, outcome);
            }
            Some(n) if hops.iter().any(|h| h.serial == *tables[n].0.serial) => {
                let ending = format!("{gateway} leads back to {}: a routing loop.", tables[n].0.label());
                return end(hops, ending, Outcome::Dropped);
            }
            Some(n) if hops.len() < MAX_HOPS => at = n,
            Some(_) => {
                return end(hops, "The path is longer than twelve firewalls.".into(), Outcome::Unclear);
            }
        }
    }
}

/// The virtual system that owns the interface a source arrives on.
fn arrival(estate: &Estate, device: &Device, fib: &Fib, source: IpAddr) -> Option<Name> {
    if device.bindings.len() > 1
        && let Some(network) = device.network.map(|n| estate.network(n))
        && let Some(back) = fib.towards(source, None, |_| true)
        && let Egress::Interface { name, .. } = back.found.egress
        && let Some(zone) = network.zones.iter().find(|z| z.interfaces.contains(&name))
        && let Some((vsys, _)) = device.bindings.iter().find(|(v, _)| Some(v) == zone.vsys.as_ref())
    {
        return Some(vsys.clone());
    }
    device.bindings.first().map(|(v, _)| v.clone())
}

/// The firewall an address is published by, or attached to.
fn home(estate: &Estate, tables: &[(&Device, &Fib)], address: IpAddr) -> Option<usize> {
    let published = |device: &Device| {
        device.bindings.iter().any(|(vsys, _)| {
            let target = Target::Device { device: device.id, vsys: vsys.clone() };
            let Some(view) = PolicyView::new(estate, &target) else { return false };
            let resolver = Resolver::new(estate, view.scope);
            view.nat().into_iter().any(|(_, r)| {
                !r.meta.disabled
                    && matches!(
                        r.destination_nat,
                        DestinationNat::Static { .. } | DestinationNat::Dynamic { .. }
                    )
                    && resolver.addresses(&r.destination).ips.contains(address)
                    && !resolver.addresses(&r.destination).ips.is_whole_family()
            })
        })
    };
    let attached = |fib: &Fib| {
        let routes = fib.tables.values().filter_map(|t| t.lookup(address));
        routes.filter(|r| r.hop == Hop::Direct).map(|r| r.prefix.prefix_len()).max()
    };
    tables.iter().position(|(d, _)| published(d)).or_else(|| {
        let scored = tables.iter().enumerate().filter_map(|(i, (_, fib))| Some((attached(fib)?, i)));
        scored.max_by_key(|(s, i)| (*s, std::cmp::Reverse(*i))).map(|(_, i)| i)
    })
}

/// The firewall closest to an address: attached first, then the best route.
fn entry(tables: &[(&Device, &Fib)], source: IpAddr) -> Option<usize> {
    let score = |fib: &Fib| {
        let routes = fib.tables.values().filter_map(|t| t.lookup(source)).filter(|r| !r.is_wide());
        routes.map(|r| (r.hop == Hop::Direct, r.prefix.prefix_len())).max()
    };
    let scored = tables.iter().enumerate().filter_map(|(i, (_, fib))| Some((score(fib)?, i)));
    scored.max_by_key(|(s, i)| (*s, std::cmp::Reverse(*i))).map(|(_, i)| i)
}
