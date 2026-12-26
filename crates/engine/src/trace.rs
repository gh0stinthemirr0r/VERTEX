//! What a firewall does with one session, step by step.
//!
//! The order follows PAN-OS: zone of arrival, policy-based forwarding, route,
//! NAT, a second route lookup when the destination changes, then security
//! policy with the original addresses and the final zone.

use crate::compile::Context;
use crate::packet::Packet;
use crate::route::{Egress, Fib, Lookup, owner_of};
use crate::space::{Condition, asks_for};
use crate::view::PolicyView;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use ts_rs::TS;
use vertex_estate::{
    Action, DecryptionRule, DestinationNat, Inspection, Interface, Name, NatRule, OpenFilter, PbfAction,
    PbfRule, PolicyKind, Resolver, RuleMatch, RuleMeta, RuleRef, RuleTarget, SecurityRule, SourceNat,
    ZoneScope,
};
use vertex_net::{IpSet, ProtoPort, plural, proto_name};

/// Rules that are named because they nearly decided, or might.
const CLOSE: usize = 6;

/// A rule a result points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleLink {
    pub policy: PolicyKind,
    pub at: RuleRef,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "TraceStage")]
pub enum Stage {
    Application,
    Ingress,
    PolicyForwarding,
    Route,
    Nat,
    RouteAfterNat,
    Security,
    Decryption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StepStatus {
    /// Nothing to report; the stage has no effect here.
    Skipped,
    Passed,
    /// The session changes: translated, or forwarded elsewhere.
    Changed,
    Stopped,
    /// The answer needs something only the device knows.
    Unclear,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "TraceStep")]
pub struct Step {
    pub stage: Stage,
    pub status: StepStatus,
    pub title: String,
    pub details: Vec<String>,
    pub rule: Option<RuleLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Allowed,
    /// Security policy denies it.
    Blocked,
    /// Routing or forwarding drops it before policy is consulted.
    Dropped,
    Unclear,
}

/// A rule that would have applied but for one field.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NearMiss {
    pub rule: RuleLink,
    pub action: Action,
    pub field: String,
    pub wanted: String,
    pub got: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Trace {
    /// The session with everything that was worked out filled in.
    pub packet: Packet,
    pub outcome: Outcome,
    pub summary: String,
    /// Things that could change the outcome.
    pub caveats: Vec<String>,
    pub steps: Vec<Step>,
    pub near_misses: Vec<NearMiss>,
    pub rule: Option<RuleLink>,
    pub ingress: Option<String>,
    pub egress: Option<String>,
    pub gateway: Option<IpAddr>,
    /// The zone the session would leave by before NAT, which NAT rules look at.
    pub nat_zone: Option<String>,
    /// Addresses after NAT.
    pub sent_source: IpAddr,
    pub sent_destination: IpAddr,
    pub sent_port: u16,
    /// A route that a protocol has learned could lead elsewhere. Only the
    /// firewall knows those.
    pub routes_missing: bool,
}

/// Whether one field of a rule accepts the session.
#[derive(Debug, Clone, PartialEq)]
enum Fit {
    Yes,
    No,
    /// Depends on the reason given.
    Maybe(String),
}

impl Fit {
    fn of(yes: bool) -> Self {
        if yes { Self::Yes } else { Self::No }
    }

    fn not(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::No => Self::Yes,
            maybe => maybe,
        }
    }
}

enum Verdict {
    Yes,
    Maybe(Vec<String>),
    No,
}

/// The parts of a security rule, cheapest to check first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    SourceZone,
    DestinationZone,
    Application,
    Service,
    User,
    Category,
    Posture,
    Target,
    Schedule,
    Source,
    Destination,
}

impl Part {
    const ALL: [Self; 11] = [
        Self::SourceZone,
        Self::DestinationZone,
        Self::Application,
        Self::Service,
        Self::User,
        Self::Category,
        Self::Posture,
        Self::Target,
        Self::Schedule,
        Self::Source,
        Self::Destination,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::SourceZone => "source zone",
            Self::DestinationZone => "destination zone",
            Self::Application => "application",
            Self::Service => "service",
            Self::User => "user",
            Self::Category => "URL category",
            Self::Posture => "device posture",
            Self::Target => "target",
            Self::Schedule => "schedule",
            Self::Source => "source",
            Self::Destination => "destination",
        }
    }

    /// How likely it is that this part is the mistake, when it is the only one
    /// that does not fit. Low comes first.
    fn suspicion(self) -> u8 {
        match self {
            Self::Schedule => 0,
            Self::Service | Self::Application => 1,
            Self::User | Self::Category | Self::Posture => 2,
            Self::Destination => 3,
            Self::Source => 4,
            Self::DestinationZone => 5,
            Self::SourceZone => 6,
            Self::Target => 7,
        }
    }
}

/// Combines checks, stopping at the first that fails.
fn verdict(fits: impl IntoIterator<Item = Fit>) -> Verdict {
    let mut maybe = Vec::new();
    for f in fits {
        match f {
            Fit::Yes => {}
            Fit::No => return Verdict::No,
            Fit::Maybe(why) => maybe.push(why),
        }
    }
    if maybe.is_empty() { Verdict::Yes } else { Verdict::Maybe(maybe) }
}

/// Applications worth assuming when only a port is given.
const BY_PORT: &[(u8, u16, &str)] = &[
    (6, 443, "ssl"),
    (6, 80, "web-browsing"),
    (17, 53, "dns"),
    (6, 53, "dns"),
    (6, 22, "ssh"),
    (6, 3389, "ms-rdp"),
    (17, 443, "quic"),
    (17, 123, "ntp"),
    (6, 25, "smtp"),
    (6, 445, "ms-ds-smb"),
    (6, 389, "ldap"),
    (6, 88, "kerberos"),
    (6, 1433, "mssql-db"),
    (6, 1521, "oracle"),
    (6, 3306, "mysql"),
    (6, 5432, "postgres"),
    (6, 23, "telnet"),
    (6, 21, "ftp"),
    (17, 161, "snmp"),
    (17, 514, "syslog"),
    (17, 67, "dhcp"),
    (6, 179, "bgp"),
    (1, 0, "ping"),
    (58, 0, "ping"),
];

const NO_APPLICATION: &str = "No application was given, so rules that name one may or may not apply.";

struct Tracer<'v, 'e> {
    view: &'v PolicyView<'e>,
    context: &'v Context,
    resolver: Resolver<'e>,
    packet: Packet,
    routes_missing: bool,
}

/// Follows one session through a firewall. Pass a live forwarding table when
/// there is one; otherwise connected and static routes are used.
pub fn trace(view: &PolicyView<'_>, context: &Context, live: Option<&Fib>, packet: &Packet) -> Trace {
    let resolver = Resolver::new(view.estate, view.scope);
    let from_config = view.network.map(Fib::from_config);
    let fib = live.or(from_config.as_ref());
    Tracer { view, context, resolver, packet: packet.clone(), routes_missing: false }.run(fib)
}

impl Tracer<'_, '_> {
    fn run(mut self, fib: Option<&Fib>) -> Trace {
        let mut steps = Vec::new();
        let mut caveats = Vec::new();
        self.assume_application(&mut steps, &mut caveats);

        // Where it arrives. A zone that is given leaves only the routers that
        // have an interface in it.
        let network = self.view.network;
        let in_zone: Vec<&Interface> = match (&self.packet.from, network) {
            (Some(z), Some(n)) => n.interfaces.iter().filter(|i| i.zone.as_deref() == Some(z)).collect(),
            _ => Vec::new(),
        };
        let among = |name: &Name| match in_zone.as_slice() {
            [] => network.is_none_or(|n| n.routers.is_empty() || n.router(name).is_some()),
            given => given.iter().any(|i| i.router.as_ref() == Some(name)),
        };
        let mut ingress = None;
        let mut router: Option<Name> = in_zone.iter().find_map(|i| i.router.clone());
        let (from, to) = (self.packet.source, self.packet.destination);
        if let Some(back) = fib.and_then(|f| f.towards(from, Some(to), among)) {
            if let Egress::Interface { name, .. } = &back.found.egress {
                ingress = Some(name.clone());
            }
            if let Some(other) = back.others.first() {
                caveats.push(format!(
                    "Routers {} and {other} know the way to {from} equally well. This follows the first. \
                     Add from=ZONE to say where the session comes from.",
                    back.router
                ));
            }
            router = Some(back.router);
        }
        if let Some(i) = self.packet.from.is_none().then(|| self.zoneless(ingress.as_ref())).flatten() {
            let title = format!("{i} is in no zone, so no traffic passes it");
            steps.push(step(Stage::Ingress, StepStatus::Stopped, title, None));
            return self.finish(steps, caveats, Vec::new(), None, Outcome::Dropped, ingress, None);
        }
        let zone = ingress.as_ref().and_then(|i| self.zone_of(i));
        match (&self.packet.from, &zone) {
            (Some(given), found) => {
                let differs = found.as_ref().filter(|z| ***z != **given);
                let details =
                    differs.map(|z| format!("Routing would place {} in zone {z}.", self.packet.source));
                steps.push(step(
                    Stage::Ingress,
                    StepStatus::Passed,
                    format!("Arrives from zone {given}"),
                    details,
                ));
                if differs.is_some() {
                    ingress = if let [one] = in_zone.as_slice() { Some(one.name.clone()) } else { None };
                }
            }
            (None, Some(z)) => {
                self.packet.from = Some(z.to_string());
                let on =
                    ingress.as_ref().map(|i| format!("The route back to {} uses {i}.", self.packet.source));
                steps.push(step(Stage::Ingress, StepStatus::Passed, format!("Arrives from zone {z}"), on));
            }
            (None, None) => {
                let title = "The arrival zone is not known".to_owned();
                let why = "Add from=ZONE to say where the session comes from.".to_owned();
                steps.push(step(Stage::Ingress, StepStatus::Unclear, title, Some(why)));
            }
        }

        // Which way it goes before NAT.
        let forced = self.policy_forwarding(ingress.as_ref(), &mut steps, &mut caveats);
        if matches!(forced, Some(Egress::Discarded)) {
            return self.finish(steps, caveats, Vec::new(), None, Outcome::Dropped, ingress, None);
        }
        let router = router.or_else(|| fib.and_then(|f| f.tables.keys().min().cloned()));
        let mut egress = match (&forced, fib, &router) {
            (Some(e), _, _) => Some(e.clone()),
            (None, Some(f), Some(r)) => {
                let found = f.resolve(r, self.packet.destination);
                steps.push(self.route_step(
                    Stage::Route,
                    self.packet.destination,
                    Some(r),
                    &found,
                    f,
                    &mut caveats,
                ));
                Some(found.egress)
            }
            _ => None,
        };
        if matches!(egress, Some(Egress::Discarded | Egress::NoRoute)) && self.packet.to.is_none() {
            let outcome = if self.routes_missing { Outcome::Unclear } else { Outcome::Dropped };
            return self.finish(steps, caveats, Vec::new(), None, outcome, ingress, None);
        }
        if let Some(end) = self.dead_end(egress.as_ref(), &mut steps) {
            return self.finish(steps, caveats, Vec::new(), None, end, ingress, egress);
        }
        let given_to = self.packet.to.clone();
        let zone_before = given_to.clone().or_else(|| self.egress_zone(egress.as_ref()));

        // NAT looks at the original packet and the zone it would leave by.
        let nat = self.translate(zone_before.as_deref(), egress.as_ref(), &mut steps, &mut caveats);
        let mut zone_after = zone_before.clone();
        if let Some(to) = nat.destination.filter(|d| *d != self.packet.destination)
            && let (None, Some(f), Some(r)) = (&given_to, fib, &router)
        {
            let found = f.resolve(r, to);
            steps.push(self.route_step(Stage::RouteAfterNat, to, Some(r), &found, f, &mut caveats));
            let lost = matches!(found.egress, Egress::Discarded | Egress::NoRoute);
            egress = Some(found.egress);
            if lost {
                let outcome = if self.routes_missing { Outcome::Unclear } else { Outcome::Dropped };
                return self.finish(steps, caveats, Vec::new(), None, outcome, ingress, None);
            }
            if let Some(end) = self.dead_end(egress.as_ref(), &mut steps) {
                return self.finish(steps, caveats, Vec::new(), None, end, ingress, egress);
            }
            zone_after = self.egress_zone(egress.as_ref());
        }
        if nat.hidden && given_to.is_none() {
            (egress, zone_after) = (Some(Egress::Unclear), None);
        }
        self.packet.to = zone_after;
        if self.packet.to.is_none() {
            let interface = match &egress {
                Some(Egress::Interface { name, .. }) => network.and_then(|n| n.interface(name)),
                _ => None,
            };
            let elsewhere = interface.and_then(|i| Some((&i.name, i.vsys.as_ref()?)));
            caveats.push(match elsewhere.filter(|(_, v)| Some(*v) != self.view.vsys.as_ref()) {
                Some((name, vsys)) => format!(
                    "{name} belongs to {vsys}. How traffic gets from one virtual system to another is not followed."
                ),
                None => "The destination zone is not known. Add to=ZONE to be certain.".to_owned(),
            });
        }

        self.override_application(&mut steps, &mut caveats);
        let (outcome, rule, near) = self.security(&mut steps, &mut caveats);
        if outcome == Outcome::Allowed {
            self.decryption(&mut steps);
        }
        let mut out = self.finish(steps, caveats, near, rule, outcome, ingress, egress);
        out.nat_zone = zone_before;
        if let Some(source) = nat.source {
            out.sent_source = source;
        }
        if let Some(destination) = nat.destination {
            out.sent_destination = destination;
        }
        out.sent_port = nat.port.unwrap_or(out.sent_port);
        out
    }

    fn assume_application(&mut self, steps: &mut Vec<Step>, caveats: &mut Vec<String>) {
        if self.packet.application.is_some() {
            return;
        }
        let key = (self.packet.protocol, self.packet.port);
        if let Some((_, _, app)) = BY_PORT.iter().find(|(p, n, _)| (*p, *n) == key) {
            let port = self.port_text();
            self.packet.application = Some((*app).to_owned());
            steps.push(step(
                Stage::Application,
                StepStatus::Passed,
                format!("Assumed application {app}"),
                Some(format!("It is what {port} usually carries.")),
            ));
        } else {
            caveats.push(NO_APPLICATION.to_owned());
        }
    }

    /// Rules can say what an application is. Then the firewall does not look.
    fn override_application(&mut self, steps: &mut Vec<Step>, caveats: &mut Vec<String>) {
        let p = &self.packet;
        let at = ProtoPort::new(p.protocol, p.port);
        for (place, r) in self.view.overrides() {
            let Some(app) = r.on.applications.first().filter(|a| &***a != "any" && !r.meta.disabled) else {
                continue;
            };
            let fits = [
                self.target_fit(&r.meta),
                Fit::of(r.ports.as_ref().is_none_or(|set| set.contains(at))),
                self.source_zone_fit(&r.on.from, p.from.as_deref()),
                self.destination_zone_fit(&r.on.to, p.to.as_deref()),
                self.address_fit(&r.on.source, r.on.negate_source, p.source),
                self.address_fit(&r.on.destination, r.on.negate_destination, p.destination),
            ];
            let name = r.meta.name.to_string();
            match verdict(fits) {
                Verdict::No => {}
                Verdict::Maybe(why) => caveats.push(format!(
                    "Override rule ‘{name}’ would make the application {app} if {}.",
                    why.join(" and ")
                )),
                Verdict::Yes => {
                    // What was assumed or given before is not what the firewall sees.
                    steps.retain(|s| s.stage != Stage::Application);
                    caveats.retain(|c| c != NO_APPLICATION);
                    let was = p.application.as_ref().filter(|a| a.as_str() != &**app);
                    let was = was.map(|a| format!("Whatever is inside, it does not count as {a}."));
                    steps.push(Step {
                        stage: Stage::Application,
                        status: StepStatus::Changed,
                        title: format!("Always counts as application {app}"),
                        details: was.into_iter().collect(),
                        rule: Some(RuleLink { policy: PolicyKind::AppOverride, at: place, name }),
                    });
                    self.packet.application = Some(app.to_string());
                    return;
                }
            }
        }
    }

    fn port_text(&self) -> String {
        match self.packet.port {
            0 => proto_name(self.packet.protocol),
            p => format!("{}/{p}", proto_name(self.packet.protocol)),
        }
    }

    fn zone_of(&self, interface: &str) -> Option<Name> {
        self.view.network?.interface(interface)?.zone.clone()
    }

    /// An interface this virtual system has, but that is in none of its zones.
    fn zoneless(&self, name: Option<&Name>) -> Option<Name> {
        let network = self.view.network.filter(|n| !n.zones.is_empty())?;
        let found = network.interface(name?).filter(|i| i.zone.is_none())?;
        (found.vsys.is_none() || found.vsys == self.view.vsys).then(|| found.name.clone())
    }

    /// Whether a session ends because the interface it leaves by is in no zone.
    fn dead_end(&self, egress: Option<&Egress>, steps: &mut Vec<Step>) -> Option<Outcome> {
        let Some(Egress::Interface { name, .. }) = egress else { return None };
        let name = self.zoneless(Some(name)).filter(|_| self.packet.to.is_none())?;
        let title = format!("{name} is in no zone, so no traffic passes it");
        steps.push(step(Stage::Route, StepStatus::Stopped, title, None));
        Some(Outcome::Dropped)
    }

    fn egress_zone(&self, egress: Option<&Egress>) -> Option<String> {
        match egress? {
            Egress::Interface { name, .. } => self.zone_of(name).map(|z| z.to_string()),
            _ => None,
        }
    }

    fn route_step(
        &mut self,
        stage: Stage,
        to: IpAddr,
        router: Option<&Name>,
        found: &Lookup,
        fib: &Fib,
        caveats: &mut Vec<String>,
    ) -> Step {
        let mut details: Vec<String> = found
            .path
            .iter()
            .map(|(router, r)| {
                let kind = format!("{:?}", r.source).to_lowercase();
                format!("Router {router}: {} ({kind}, metric {})", r.prefix, r.metric)
            })
            .collect();
        if let Some(own) = self.view.network.and_then(|n| owner_of(n, to)) {
            details.push(format!("{to} is the firewall's own address on {own}."));
        }
        // A default route hides more specific routes a protocol may have learned.
        // Without any route, the router asked last is the one that has none.
        let vague = found.path.last().is_none_or(|(_, r)| r.is_wide());
        let asked = found.path.last().map(|(r, _)| r).or(router);
        if let Some(router) = asked.filter(|r| vague && fib.incomplete.contains(r)) {
            self.routes_missing = true;
            let caveat =
                format!("Router {router} also learns routes, and the configuration does not have those.");
            if !caveats.contains(&caveat) {
                caveats.push(caveat);
            }
        }
        if let (Some((router, _)), Egress::Interface { name, .. }) = (found.path.last(), &found.egress) {
            let others = fib.tables.get(router).into_iter().flat_map(|t| t.alternatives(to));
            let mut others = others.filter_map(|r| r.interface.as_ref());
            if let Some(other) = others.find(|o| self.zone_of(o) != self.zone_of(name)) {
                let zone = self.zone_of(other).map(|z| format!(" in zone {z}")).unwrap_or_default();
                caveats.push(format!("Another route to {to} is as good, through {other}{zone}."));
            }
        }
        let (status, title) = match &found.egress {
            Egress::Interface { name, gateway } => {
                let zone = self.zone_of(name).map(|z| format!(" in zone {z}")).unwrap_or_default();
                let via = gateway.map(|g| format!(" via {g}")).unwrap_or_default();
                (StepStatus::Passed, format!("{to} leaves through {name}{zone}{via}"))
            }
            Egress::Discarded => (StepStatus::Stopped, format!("The route to {to} discards traffic")),
            Egress::NoRoute => (StepStatus::Stopped, format!("There is no route to {to}")),
            Egress::Unclear => (StepStatus::Unclear, format!("The way to {to} cannot be worked out")),
        };
        Step { stage, status, title, details, rule: None }
    }

    // ------------------------------------------------------- field checks ---

    /// Whether a name is one of those a rule lists. `what` begins the sentence
    /// that says what the answer depends on.
    fn name_fit(&self, what: &str, names: &[Name], is: Option<&str>) -> Fit {
        if names.iter().any(|n| &**n == "any") {
            return Fit::Yes;
        }
        match is {
            Some(is) => Fit::of(names.iter().any(|n| &**n == is)),
            None => Fit::Maybe(format!("{what} {}", names.join(" or "))),
        }
    }

    fn source_zone_fit(&self, names: &[Name], zone: Option<&str>) -> Fit {
        self.name_fit("the source zone is", names, zone)
    }

    fn destination_zone_fit(&self, names: &[Name], zone: Option<&str>) -> Fit {
        self.name_fit("the destination zone is", names, zone)
    }

    fn address_fit(&self, names: &[Name], negate: bool, ip: IpAddr) -> Fit {
        let m = self.resolver.addresses(names);
        let fit = if m.any || m.ips.contains(ip) {
            Fit::Yes
        } else {
            let mut open = Vec::new();
            let mut hit = false;
            for s in &m.symbols {
                match self.context.resolved.get(s) {
                    Some(set) => hit |= set.contains(ip),
                    None => open.push(s.to_string()),
                }
            }
            let not = if negate { "not " } else { "" };
            match (hit, open.is_empty()) {
                (true, _) => Fit::Yes,
                (false, true) => Fit::No,
                (false, false) => Fit::Maybe(format!("{ip} is {not}in {}", open.join(" or "))),
            }
        };
        if negate { fit.not() } else { fit }
    }

    fn service_fit(&self, names: &[Name], port: u16) -> Fit {
        let m = self.resolver.services(names);
        let at = ProtoPort::new(self.packet.protocol, port);
        if m.any {
            return Fit::Yes;
        }
        if m.ports.contains(at) {
            let why = || format!("the source port fits service {}", names.join(" or "));
            return if m.source_ports { Fit::Maybe(why()) } else { Fit::Yes };
        }
        if !m.application_default {
            return Fit::No;
        }
        match &self.packet.application {
            None => Fit::Maybe("the application's default port is used".to_owned()),
            Some(app) => match self.resolver.default_ports(app) {
                Some(d) if d.contains(at) => Fit::Yes,
                Some(_) => {
                    let secure = self.resolver.secure_ports(app).is_some_and(|s| s.contains(at));
                    if secure { self.decrypted() } else { Fit::No }
                }
                None => Fit::Maybe(format!("{} is a default port of {app}", self.port_text())),
            },
        }
    }

    fn application_fit(&self, names: &[Name]) -> Fit {
        let m = self.resolver.applications(names);
        if m.any {
            return Fit::Yes;
        }
        let Some(app) = &self.packet.application else {
            return Fit::Maybe(format!("the application is {}", names.join(" or ")));
        };
        let catalog = &self.view.estate.catalog;
        let has = |n: &str| m.apps.iter().any(|a| &**a == n);
        if has(app) || catalog.container_of(app).is_some_and(has) {
            return Fit::Yes;
        }
        let known = self.resolver.is_described(app);
        let may = |f: &&OpenFilter| f.maybe.iter().any(|a| **a == **app) || f.others && !known;
        match m.open_filters.iter().find(may) {
            Some(f) => Fit::Maybe(format!("filter {} selects {app}", f.key.name)),
            None => Fit::No,
        }
    }

    /// Whether the rule is meant for this firewall at all.
    fn target_fit(&self, meta: &RuleMeta) -> Fit {
        match self.view.applies_here(meta) {
            Some(here) => Fit::of(here),
            None => {
                let places = meta.target.iter().filter(|_| self.view.device.is_none());
                let places = places.flat_map(RuleTarget::places).map(|p| p.to_string());
                let tags = meta.target_tags.iter().map(|t| format!("one with the tag {t}"));
                let not = if meta.target_negate { "not " } else { "" };
                let all = places.chain(tags).collect::<Vec<_>>().join(" or ");
                Fit::Maybe(format!("the firewall is {not}{all}"))
            }
        }
    }

    /// Whether the rule is in force at this time.
    fn schedule_fit(&self, meta: &RuleMeta) -> Fit {
        let Some(s) = &meta.schedule else { return Fit::Yes };
        let found = self.view.estate.find(self.view.scope, |o| &o.schedules, s);
        let end = found.and_then(|s| s.ends());
        let over = end.zip(self.context.now.as_deref()).is_some_and(|(end, now)| **end < *now);
        if over { Fit::No } else { Fit::Maybe(format!("schedule {s} is active")) }
    }

    fn user_fit(&self, names: &[Name]) -> Fit {
        if names.is_empty() || names.iter().any(|n| &**n == "any") {
            return Fit::Yes;
        }
        let special = |n: &str| matches!(n, "unknown" | "pre-logon");
        let Some(user) = &self.packet.user else {
            return Fit::Maybe(format!("the user is {}", names.join(" or ")));
        };
        if names.iter().any(|n| **n == **user || (&**n == "known-user" && !special(user))) {
            return Fit::Yes;
        }
        let groups: Vec<&str> =
            names.iter().map(|n| &**n).filter(|n| !special(n) && *n != "known-user").collect();
        if special(user) || groups.is_empty() {
            return Fit::No;
        }
        Fit::Maybe(format!("{user} belongs to {}", groups.join(" or ")))
    }

    fn category_fit(&self, names: &[Name]) -> Fit {
        if names.is_empty() || names.iter().any(|n| &**n == "any") {
            return Fit::Yes;
        }
        match &self.packet.category {
            Some(c) if names.iter().any(|n| **n == **c) => Fit::Yes,
            // One URL can belong to several categories.
            _ => Fit::Maybe(format!("the URL is in category {}", names.join(" or "))),
        }
    }

    // ----------------------------------------------------------- policies ---

    fn policy_forwarding(
        &self,
        ingress: Option<&Name>,
        steps: &mut Vec<Step>,
        caveats: &mut Vec<String>,
    ) -> Option<Egress> {
        for (at, r) in self.view.pbf() {
            if r.meta.disabled {
                continue;
            }
            let link = RuleLink { policy: PolicyKind::Pbf, at, name: r.meta.name.to_string() };
            match verdict(self.pbf_fits(r, ingress)) {
                Verdict::No => continue,
                Verdict::Maybe(why) => {
                    if r.action != PbfAction::None {
                        caveats.push(format!(
                            "Forwarding rule ‘{}’ would take over if {}.",
                            r.meta.name,
                            why.join(" and ")
                        ));
                    }
                    continue;
                }
                Verdict::Yes => {}
            }
            let (status, title, egress) = match &r.action {
                PbfAction::None => return None,
                PbfAction::Discard => {
                    (StepStatus::Stopped, "Discards the session".to_owned(), Egress::Discarded)
                }
                PbfAction::ToVsys(vsys) => {
                    caveats.push(format!(
                        "Forwarding rule ‘{}’ hands this to {vsys}. What happens there is not followed.",
                        r.meta.name
                    ));
                    (StepStatus::Unclear, format!("Handed to virtual system {vsys}"), Egress::Unclear)
                }
                PbfAction::Forward { interface, next_hop, watched } => {
                    let gateway = next_hop.as_ref().and_then(|h| {
                        h.parse()
                            .ok()
                            .or_else(|| self.resolver.addresses(std::slice::from_ref(h)).ips.sample())
                    });
                    if let Some(w) = watched {
                        let address = w.address.as_ref().or(next_hop.as_ref());
                        let address = address.map(|a| format!(" {a}")).unwrap_or_default();
                        let then = match w.skipped {
                            true => "the forwarding rules after it are tried",
                            false => "the routing table decides",
                        };
                        caveats.push(format!(
                            "Forwarding rule ‘{}’ takes new sessions only while its monitored address{address} \
                             answers. Otherwise {then}.",
                            r.meta.name
                        ));
                    }
                    match interface {
                        Some(i) => {
                            let via = gateway.map(|g: IpAddr| format!(" via {g}")).unwrap_or_default();
                            let out = Egress::Interface { name: i.clone(), gateway };
                            (StepStatus::Changed, format!("Forwarded through {i}{via}"), out)
                        }
                        None => {
                            (StepStatus::Unclear, "Forwarded, with no interface".to_owned(), Egress::Unclear)
                        }
                    }
                }
            };
            steps.push(Step {
                stage: Stage::PolicyForwarding,
                status,
                title,
                details: Vec::new(),
                rule: Some(link),
            });
            return Some(egress);
        }
        None
    }

    fn pbf_fits(&self, r: &PbfRule, ingress: Option<&Name>) -> [Fit; 8] {
        let p = &self.packet;
        let came = if r.from_interfaces {
            self.name_fit("it arrives through", &r.from, ingress.map(|i| &**i))
        } else {
            self.source_zone_fit(&r.from, p.from.as_deref())
        };
        [
            self.target_fit(&r.meta),
            self.schedule_fit(&r.meta),
            came,
            self.service_fit(&r.on.services, p.port),
            self.application_fit(&r.on.applications),
            self.user_fit(&r.on.users),
            self.address_fit(&r.on.source, r.on.negate_source, p.source),
            self.address_fit(&r.on.destination, r.on.negate_destination, p.destination),
        ]
    }

    fn translate(
        &self,
        to: Option<&str>,
        egress: Option<&Egress>,
        steps: &mut Vec<Step>,
        caveats: &mut Vec<String>,
    ) -> Translation {
        let out_if = match egress {
            Some(Egress::Interface { name, .. }) => Some(name),
            _ => None,
        };
        for (at, r) in self.view.nat() {
            if r.meta.disabled {
                continue;
            }
            let link = RuleLink { policy: PolicyKind::Nat, at, name: r.meta.name.to_string() };
            for reverse in [false, true] {
                let fits = if reverse {
                    // A bidirectional rule also translates new inbound sessions.
                    let SourceNat::StaticIp { to: public, bidirectional: true } = &r.source_nat else {
                        break;
                    };
                    vec![
                        self.target_fit(&r.meta),
                        self.destination_zone_fit(&r.to, to),
                        self.address_fit(std::slice::from_ref(public), false, self.packet.destination),
                        self.service_fit(std::slice::from_ref(&r.service), self.packet.port),
                    ]
                } else {
                    let interface = r.to_interface.as_ref();
                    vec![
                        self.target_fit(&r.meta),
                        self.source_zone_fit(&r.from, self.packet.from.as_deref()),
                        self.destination_zone_fit(&r.to, to),
                        interface.map_or(Fit::Yes, |i| Fit::of(out_if == Some(i))),
                        self.address_fit(&r.source, false, self.packet.source),
                        self.address_fit(&r.destination, false, self.packet.destination),
                        self.service_fit(std::slice::from_ref(&r.service), self.packet.port),
                    ]
                };
                match verdict(fits) {
                    Verdict::No => continue,
                    Verdict::Maybe(why) => {
                        caveats.push(format!("NAT rule ‘{}’ applies if {}.", r.meta.name, why.join(" and ")));
                        continue;
                    }
                    Verdict::Yes => {}
                }
                let done = if reverse { self.reversed(r) } else { self.translated(r, out_if) };
                let mut parts = Vec::new();
                match (&r.source_nat, done.source) {
                    (_, Some(s)) if s != self.packet.source => parts.push(format!("source becomes {s}")),
                    (SourceNat::None, _) => {}
                    (_, None) if !reverse => parts.push("source is translated".to_owned()),
                    _ => {}
                }
                match (&r.destination_nat, done.destination) {
                    (_, Some(d)) => {
                        let port = done.port.map(|p| format!(" port {p}")).unwrap_or_default();
                        parts.push(format!("destination becomes {d}{port}"));
                    }
                    (DestinationNat::None, None) => {}
                    (_, None) => {
                        parts.push("destination is translated to an address chosen at run time".to_owned());
                        caveats.push(format!(
                            "NAT rule ‘{}’ picks the real destination when the session starts, \
                             so the way there is not known.",
                            r.meta.name
                        ));
                    }
                }
                let status = if parts.is_empty() { StepStatus::Passed } else { StepStatus::Changed };
                let title = if parts.is_empty() {
                    "Exempt from address translation".to_owned()
                } else {
                    capitalise(&parts.join(", "))
                };
                let details =
                    if reverse { vec!["Through the rule's reverse direction.".to_owned()] } else { vec![] };
                steps.push(Step { stage: Stage::Nat, status, title, details, rule: Some(link) });
                return done;
            }
        }
        let title = "No NAT rule applies".to_owned();
        steps.push(step(Stage::Nat, StepStatus::Skipped, title, None));
        Translation::default()
    }

    fn translated(&self, r: &NatRule, out_if: Option<&Name>) -> Translation {
        // What a name stands for right now counts, if the firewall has told.
        let one = |name: &Name| {
            let found = self.resolver.addresses(std::slice::from_ref(name));
            let now = found.symbols.iter().filter_map(|s| self.context.resolved.get(s));
            now.fold(found.ips, |all, set| all.union(set))
        };
        let first = |pool: &[Name]| self.resolver.addresses(pool).ips.sample();
        let source = match &r.source_nat {
            SourceNat::None => None,
            SourceNat::DynamicIpPort { pool, .. } if !pool.is_empty() => first(pool),
            SourceNat::DynamicIpPort { interface, .. } => {
                let name = interface.as_ref().or(out_if);
                let i = name.and_then(|n| self.view.network?.interface(n));
                i.and_then(|i| {
                    i.addresses.iter().map(|(a, _)| *a).find(|a| a.is_ipv6() == self.packet.source.is_ipv6())
                })
            }
            SourceNat::DynamicIp { pool } => first(pool),
            SourceNat::StaticIp { to, .. } => {
                map_address(&self.resolver.addresses(&r.source).ips, &one(to), self.packet.source)
            }
        };
        let (destination, port) = match &r.destination_nat {
            DestinationNat::None => (None, None),
            DestinationNat::Static { to, port } | DestinationNat::Dynamic { to, port } => {
                let from = self.resolver.addresses(&r.destination).ips;
                (map_address(&from, &one(to), self.packet.destination), *port)
            }
        };
        let hidden = destination.is_none() && r.destination_nat != DestinationNat::None;
        Translation { source, destination, port, hidden }
    }

    fn reversed(&self, r: &NatRule) -> Translation {
        let SourceNat::StaticIp { to, .. } = &r.source_nat else { return Translation::default() };
        let public = self.resolver.addresses(std::slice::from_ref(to)).ips;
        let private = self.resolver.addresses(&r.source).ips;
        Translation {
            source: None,
            destination: map_address(&public, &private, self.packet.destination),
            port: None,
            hidden: false,
        }
    }

    /// Whether one part of a security rule accepts the session.
    fn check(&self, r: &SecurityRule, part: Part) -> Fit {
        let p = &self.packet;
        let (from, to) = (p.from.as_deref(), p.to.as_deref());
        match part {
            Part::SourceZone => self.source_zone_fit(&r.on.from, from),
            Part::DestinationZone => match (r.zones, from, to) {
                (ZoneScope::Intrazone, Some(a), Some(b)) => Fit::of(a == b),
                (ZoneScope::Interzone, Some(a), Some(b)) if a == b => Fit::No,
                (ZoneScope::Intrazone, _, _) => Fit::Maybe("both zones are the same".into()),
                (ZoneScope::Interzone, None, _) | (ZoneScope::Interzone, _, None) => {
                    match self.destination_zone_fit(&r.on.to, to) {
                        Fit::Yes => Fit::Maybe("the zones differ".into()),
                        fit => fit,
                    }
                }
                _ => self.destination_zone_fit(&r.on.to, to),
            },
            Part::Application => self.application_fit(&r.on.applications),
            Part::Service => self.service_fit(&r.on.services, p.port),
            Part::User => self.user_fit(&r.on.users),
            Part::Category => self.category_fit(&r.on.categories),
            Part::Posture => {
                let mut why = Vec::new();
                for (side, list) in [("source", &r.on.source_hip), ("destination", &r.on.destination_hip)] {
                    if !list.is_empty() && !list.iter().any(|h| &**h == "any") {
                        why.push(format!("the {side} device matches {}", list.join(" or ")));
                    }
                }
                why.extend(r.on.others.iter().map(|(what, values)| asks_for(what, &values.join(" or "))));
                if why.is_empty() { Fit::Yes } else { Fit::Maybe(why.join(" and ")) }
            }
            Part::Target => self.target_fit(&r.meta),
            Part::Schedule => self.schedule_fit(&r.meta),
            Part::Source => self.address_fit(&r.on.source, r.on.negate_source, p.source),
            Part::Destination => self.address_fit(&r.on.destination, r.on.negate_destination, p.destination),
        }
    }

    /// What a part of a rule asks for, and what the session has.
    fn contrast(&self, r: &SecurityRule, part: Part) -> (String, String) {
        let p = &self.packet;
        let text = |list: &[Name]| list.join(", ");
        let side =
            |list: &[Name], not: bool| if not { format!("anything but {}", text(list)) } else { text(list) };
        let known = |v: &Option<String>| v.clone().unwrap_or_else(|| "not known".into());
        match part {
            Part::SourceZone => (text(&r.on.from), known(&p.from)),
            Part::DestinationZone => {
                let from = p.from.as_deref().unwrap_or("source zone");
                let wanted = match r.zones {
                    ZoneScope::Intrazone => format!("the same zone, {from}"),
                    ZoneScope::Interzone if p.from == p.to => format!("a zone other than {from}"),
                    _ => text(&r.on.to),
                };
                (wanted, known(&p.to))
            }
            Part::Application => (text(&r.on.applications), known(&p.application)),
            Part::Service => (self.service_text(&r.on.services), self.port_text()),
            Part::User => (text(&r.on.users), known(&p.user)),
            Part::Category => (text(&r.on.categories), known(&p.category)),
            Part::Posture => (text(&r.on.source_hip), String::new()),
            Part::Target => {
                let places = r.meta.target.iter().flat_map(RuleTarget::places);
                (text(&places.chain(r.meta.target_tags.iter().cloned()).collect::<Vec<_>>()), String::new())
            }
            Part::Schedule => (
                r.meta.schedule.as_ref().map(|s| s.to_string()).unwrap_or_default(),
                "outside its window".into(),
            ),
            Part::Source => (side(&r.on.source, r.on.negate_source), p.source.to_string()),
            Part::Destination => {
                (side(&r.on.destination, r.on.negate_destination), p.destination.to_string())
            }
        }
    }

    fn service_text(&self, names: &[Name]) -> String {
        let default = names.iter().any(|n| &**n == "application-default");
        let app = self.packet.application.as_ref().filter(|_| default);
        match app.and_then(|a| self.resolver.default_ports(a)) {
            Some(d) => {
                let secure = app.and_then(|a| self.resolver.secure_ports(a));
                let secure = secure.map(|s| format!(", and {} once decrypted", s.describe(4).join(", ")));
                format!("application-default ({}{})", d.describe(4).join(", "), secure.unwrap_or_default())
            }
            None => names.join(", "),
        }
    }

    fn security(
        &self,
        steps: &mut Vec<Step>,
        caveats: &mut Vec<String>,
    ) -> (Outcome, Option<RuleLink>, Vec<NearMiss>) {
        let mut maybe: Vec<(RuleRef, &SecurityRule, String)> = Vec::new();
        let mut close: Vec<(Part, RuleRef, &SecurityRule)> = Vec::new();
        let mut decided: Option<(RuleRef, &SecurityRule)> = None;
        for r in &self.view.rules {
            let rule = &*r.rule;
            let Some(at) = r.at else { continue };
            if rule.meta.disabled {
                continue;
            }
            let mut open = Vec::new();
            let mut wrong = None;
            let mut near = true;
            for part in Part::ALL {
                match self.check(rule, part) {
                    Fit::Yes => {}
                    Fit::Maybe(why) => open.push(why),
                    Fit::No if wrong.is_none() => wrong = Some(part),
                    // Two mismatches: neither a match nor a near miss.
                    Fit::No => {
                        near = false;
                        break;
                    }
                }
            }
            match (near, wrong) {
                (false, _) => {}
                (true, Some(part)) => close.push((part, at, rule)),
                (true, None) if decided.is_some() => {}
                (true, None) if open.is_empty() => decided = Some((at, rule)),
                (true, None) => maybe.push((at, rule, open.join(" and "))),
            }
        }
        let link = |at: RuleRef, r: &SecurityRule| RuleLink {
            policy: PolicyKind::Security,
            at,
            name: r.meta.name.to_string(),
        };
        let allowed = decided.as_ref().is_some_and(|(_, r)| r.action.is_allow());
        maybe.retain(|(_, r, _)| r.action.is_allow() != allowed);
        for (_, r, why) in maybe.iter().take(CLOSE) {
            let verb = if r.action.is_allow() { "allow" } else { "block" };
            caveats.push(format!("Rule ‘{}’ comes first and would {verb} this if {why}.", r.meta.name));
        }
        let more = maybe.len().saturating_sub(CLOSE);
        if more > 0 {
            caveats.push(format!("The same goes for {}.", plural(more, "more rule", "more rules")));
        }
        // Only rules that would have changed the answer are worth showing.
        close.retain(|(_, _, r)| r.action.is_allow() != allowed);
        close.sort_by_key(|(part, _, _)| part.suspicion());
        let close: Vec<NearMiss> = close
            .into_iter()
            .take(CLOSE)
            .map(|(part, at, r)| {
                let (wanted, got) = self.contrast(r, part);
                NearMiss { rule: link(at, r), action: r.action, field: part.label().to_owned(), wanted, got }
            })
            .collect();
        let Some((link, rule)) = decided.map(|(at, r)| (link(at, r), r)) else {
            let title = "No rule certainly matches".to_owned();
            steps.push(step(Stage::Security, StepStatus::Unclear, title, None));
            return (Outcome::Unclear, None, close);
        };
        let mut details = vec![match &rule.inspection {
            _ if !allowed => format!("Action: {}", rule.action.as_str()),
            Inspection::None => "Not inspected: the rule has no security profiles.".to_owned(),
            Inspection::Group(g) => format!("Inspected by profile group {g}."),
            Inspection::Profiles(p) => {
                format!(
                    "Inspected by {}.",
                    p.iter().map(|(k, n)| format!("{} {n}", k.label())).collect::<Vec<_>>().join(", ")
                )
            }
        }];
        details.push(match (rule.log_start || rule.log_end, &rule.log_forwarding) {
            (false, _) => "Not logged.".to_owned(),
            (true, None) => "Logged on the firewall only.".to_owned(),
            (true, Some(f)) => format!("Logged and forwarded by {f}."),
        });
        if !rule.options.is_empty() {
            details.push(format!("Also set: {}.", options_text(rule).join(", ")));
        }
        let (status, title, outcome) = if allowed {
            (StepStatus::Passed, format!("Allowed by rule ‘{}’", link.name), Outcome::Allowed)
        } else {
            (StepStatus::Stopped, format!("Blocked by rule ‘{}’", link.name), Outcome::Blocked)
        };
        steps.push(Step { stage: Stage::Security, status, title, details, rule: Some(link.clone()) });
        (outcome, Some(link), close)
    }

    fn decryption_fits(&self, r: &DecryptionRule) -> [Fit; 8] {
        let p = &self.packet;
        [
            self.target_fit(&r.meta),
            self.source_zone_fit(&r.on.from, p.from.as_deref()),
            self.destination_zone_fit(&r.on.to, p.to.as_deref()),
            self.address_fit(&r.on.source, r.on.negate_source, p.source),
            self.address_fit(&r.on.destination, r.on.negate_destination, p.destination),
            self.service_fit(&r.on.services, p.port),
            self.user_fit(&r.on.users),
            self.category_fit(&r.on.categories),
        ]
    }

    /// Whether the firewall reads what is inside, if the session is encrypted.
    fn decrypted(&self) -> Fit {
        let (mut may, mut may_not) = (false, false);
        let mut settled = false;
        for (_, r) in self.view.decryption().iter().filter(|(_, r)| !r.meta.disabled) {
            match verdict(self.decryption_fits(r)) {
                Verdict::No => {}
                Verdict::Yes => {
                    settled = r.decrypt;
                    break;
                }
                Verdict::Maybe(_) if r.decrypt => may = true,
                Verdict::Maybe(_) => may_not = true,
            }
        }
        if if settled { may_not } else { may } {
            return Fit::Maybe(Condition::Decrypted.to_string());
        }
        Fit::of(settled)
    }

    fn decryption(&self, steps: &mut Vec<Step>) {
        let rules = self.view.decryption();
        if rules.is_empty() || self.packet.protocol != 6 {
            return;
        }
        for (at, r) in rules {
            if r.meta.disabled {
                continue;
            }
            let (status, details) = match verdict(self.decryption_fits(r)) {
                Verdict::No => continue,
                Verdict::Yes => (StepStatus::Passed, Vec::new()),
                Verdict::Maybe(why) => (StepStatus::Unclear, vec![format!("Only if {}.", why.join(" and "))]),
            };
            let verb = if r.decrypt { "Decrypted" } else { "Left encrypted" };
            let title = format!("{verb} by rule ‘{}’", r.meta.name);
            let link = RuleLink { policy: PolicyKind::Decryption, at, name: r.meta.name.to_string() };
            steps.push(Step { stage: Stage::Decryption, status, title, details, rule: Some(link) });
            return;
        }
        let title = "No decryption rule applies; encrypted content stays unseen".to_owned();
        steps.push(step(Stage::Decryption, StepStatus::Skipped, title, None));
    }

    fn finish(
        self,
        steps: Vec<Step>,
        caveats: Vec<String>,
        near_misses: Vec<NearMiss>,
        rule: Option<RuleLink>,
        outcome: Outcome,
        ingress: Option<Name>,
        egress: Option<Egress>,
    ) -> Trace {
        let last = steps.iter().rev().find(|s| s.stage != Stage::Decryption).map(|s| s.title.clone());
        let summary = match (outcome, last) {
            (Outcome::Unclear, _) => "The configuration alone does not settle this".to_owned(),
            (_, Some(title)) => title,
            (_, None) => String::new(),
        };
        let (egress, gateway) = match egress {
            Some(Egress::Interface { name, gateway }) => (Some(name.to_string()), gateway),
            _ => (None, None),
        };
        Trace {
            sent_source: self.packet.source,
            sent_destination: self.packet.destination,
            sent_port: self.packet.port,
            packet: self.packet,
            outcome,
            summary,
            caveats,
            steps,
            near_misses,
            rule,
            ingress: ingress.map(|i| i.to_string()),
            egress,
            gateway,
            nat_zone: None,
            routes_missing: self.routes_missing,
        }
    }
}

#[derive(Default)]
struct Translation {
    source: Option<IpAddr>,
    destination: Option<IpAddr>,
    port: Option<u16>,
    /// There is a real destination, but only the firewall knows it.
    hidden: bool,
}

fn step(stage: Stage, status: StepStatus, title: String, detail: Option<String>) -> Step {
    Step { stage, status, title, details: detail.into_iter().collect(), rule: None }
}

/// What else a rule sets, in its own words.
pub fn options_text(r: &SecurityRule) -> Vec<String> {
    let one = |(what, value): &(Name, Name)| match &**value {
        "yes" => what.to_string(),
        value => format!("{what} {value}"),
    };
    r.options.iter().map(one).collect()
}

/// What limits a rule besides the usual.
pub fn limits_text(on: &RuleMatch) -> Vec<String> {
    on.others.iter().map(|(what, values)| asks_for(what, &values.join(" or "))).collect()
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Static translation keeps the offset within equally sized blocks.
fn map_address(from: &IpSet, to: &IpSet, ip: IpAddr) -> Option<IpAddr> {
    if to.count() == 1.0 {
        return to.sample();
    }
    if from.count() != to.count() {
        return None;
    }
    let IpAddr::V4(v4) = ip else { return None };
    let mut offset = 0u64;
    let at = u32::from(v4);
    for (lo, hi) in from.v4.iter() {
        if (lo..=hi).contains(&at) {
            offset += u64::from(at - lo);
            break;
        }
        offset += u64::from(hi - lo) + 1;
    }
    for (lo, hi) in to.v4.iter() {
        let size = u64::from(hi - lo) + 1;
        if offset < size {
            return Some(IpAddr::from((lo + offset as u32).to_be_bytes()));
        }
        offset -= size;
    }
    None
}
