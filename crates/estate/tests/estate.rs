#![allow(clippy::unwrap_used)]

use vertex_estate::*;
use vertex_net::{IpSet, ProtoPort};

fn firewall() -> Estate {
    Estate::from_xml(include_bytes!("fixtures/firewall.xml")).unwrap()
}

fn panorama() -> Estate {
    Estate::from_xml(include_bytes!("fixtures/panorama.xml")).unwrap()
}

fn names(list: &[&str]) -> Vec<Name> {
    list.iter().map(|n| Name::from(*n)).collect()
}

fn key(kind: ObjectKind, scope: ScopeId, name: &str) -> ObjectKey {
    ObjectKey { kind, scope, name: name.into() }
}

#[test]
fn reads_a_firewall() {
    let e = firewall();
    assert_eq!(e.kind, EstateKind::Firewall);
    assert_eq!(e.hostname.as_deref(), Some("lab-fw-01"));
    assert_eq!(e.config_version.as_deref(), Some("11.1.4"));
    assert_eq!(e.scopes.len(), 2);
    let vsys = &e.scopes[1];
    assert_eq!(vsys.local.security.len(), 4);
    let publish = &vsys.local.security[1];
    assert_eq!(&**publish.meta.name, "publish web");
    assert!(publish.log_end && !publish.log_start, "log at session end is the default");
    assert!(!vsys.local.security[2].log_end);
    assert!(vsys.local.security[3].meta.disabled);
    assert_eq!(vsys.local.security[0].meta.uuid.as_deref(), Some("11111111-2222-3333-4444-555555555555"));
    assert_eq!(vsys.objects.log_forwarding.get("to-siem").unwrap().log_types, names(&["traffic"]));
    // The implicit rules exist although the file does not mention them.
    let defaults: Vec<_> = e.scopes[0].defaults.iter().map(|r| (r.meta.name.to_string(), r.action)).collect();
    assert_eq!(
        defaults,
        [("intrazone-default".to_string(), Action::Allow), ("interzone-default".to_string(), Action::Deny)]
    );
}

#[test]
fn problems_are_reported_not_fatal() {
    let e = firewall();
    let messages: Vec<&str> = e.notes.iter().map(|n| n.message.as_str()).collect();
    assert!(messages.iter().any(|m| m.contains("‘typo’")), "{messages:?}");
    assert!(messages.iter().any(|m| m.contains("‘broken’")), "{messages:?}");
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(e.notes.iter().all(|n| e.node(n.node.unwrap()).is_some()));
}

#[test]
fn reads_the_network() {
    let e = firewall();
    let n = e.network(e.devices[0].network.unwrap());
    let sub = n.interface("ethernet1/2.20").unwrap();
    assert_eq!(sub.zone.as_deref(), Some("dmz"));
    assert_eq!(sub.router.as_deref(), Some("default"));
    assert_eq!(sub.vlan, Some(20));
    assert_eq!(sub.addresses[0].0.to_string(), "10.1.20.1", "address objects work as interface addresses");
    assert_eq!(sub.addresses[0].1.to_string(), "10.1.20.0/24");
    assert_eq!(n.interface("ethernet1/3").unwrap().mode, InterfaceMode::AggregateMember);
    let r = n.router("default").unwrap();
    assert_eq!(r.static_routes.len(), 3);
    assert!(matches!(r.static_routes[0].next_hop, NextHop::Address(_)) && r.static_routes[0].monitored);
    assert!(matches!(r.static_routes[1].next_hop, NextHop::Unspecified));
    assert!(matches!(r.static_routes[2].next_hop, NextHop::Discard));
    assert!(r.bgp.enabled && !r.ospf.enabled);
    assert_eq!(r.bgp.peers[0].remote_as.as_deref(), Some("64500"));
    assert_eq!(n.ipsec_tunnels[0].gateway.as_deref(), Some("gw-branch"));
    assert!(n.zone("trust").unwrap().user_id && n.zone("untrust").unwrap().protection.is_some());
}

#[test]
fn nearest_definition_wins() {
    let e = firewall();
    let vsys = Resolver::new(&e, ScopeId(1));
    let shared = Resolver::new(&e, ScopeId(0));
    assert_eq!(vsys.addresses(&names(&["web-1"])).ips, IpSet::parse("10.1.20.11").unwrap());
    assert_eq!(shared.addresses(&names(&["web-1"])).ips, IpSet::parse("192.0.2.10").unwrap());
    assert_eq!(vsys.addresses(&names(&["corp-dns"])).ips, IpSet::parse("10.0.0.53").unwrap());
}

#[test]
fn groups_expand_and_cycles_end() {
    let e = firewall();
    let r = Resolver::new(&e, ScopeId(1));
    let web = r.addresses(&names(&["web-servers"]));
    assert_eq!(web.ips.describe(8), ["10.1.20.11-10.1.20.12"]);
    let expected = IpSet::parse("10.1.20.12").unwrap().union(&IpSet::parse("10.0.0.53").unwrap());
    // Asked in either order, both members of the cycle see the whole of it.
    for order in [["loop-a", "loop-b"], ["loop-b", "loop-a"]] {
        let r = Resolver::new(&e, ScopeId(1));
        for name in order {
            assert_eq!(r.addresses(&names(&[name])).ips, expected, "{name}");
        }
    }
    let tree = r.expand(ObjectKind::ADDRESSES, "loop-a");
    let inner = &tree.children[0].children[0];
    assert_eq!((&*inner.name, inner.problem), ("loop-a", Some("refers to itself")));
}

#[test]
fn a_group_shows_what_its_members_are() {
    let e = firewall();
    let r = Resolver::new(&e, ScopeId(1));
    let shown = |kind, name: &str| {
        let x = r.expand_object(&key(kind, ScopeId(1), name));
        assert_eq!((&*x.name, x.object.map(|o| o.kind), x.problem), (name, Some(kind), None));
        let of = |c: &Expansion| {
            format!("{} {}{}", c.name, c.value.as_deref().unwrap_or("-"), c.problem.unwrap_or(""))
        };
        x.children.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(shown(ObjectKind::AddressGroup, "web-servers"), ["web-1 10.1.20.11", "web-2 10.1.20.12/32"]);
    assert_eq!(shown(ObjectKind::AddressGroup, "loop-a"), ["loop-b -", "web-2 10.1.20.12/32"]);
    assert_eq!(shown(ObjectKind::ServiceGroup, "web-ports"), ["service-https tcp/443", "tcp-8443 tcp/8443"]);
    assert_eq!(shown(ObjectKind::ApplicationGroup, "office"), ["facebook tcp/80, tcp/443", "ssl tcp/443"]);
    assert!(shown(ObjectKind::Address, "web-1").is_empty());
}

#[test]
fn run_time_addresses_stay_symbolic() {
    let e = firewall();
    let r = Resolver::new(&e, ScopeId(1));
    let m = r.addresses(&names(&["saas", "blocklist", "prod-web", "nobody-defined-this", "typo", "US"]));
    assert_eq!(m.ips, IpSet::parse("10.1.20.11").unwrap(), "tagged members of a dynamic group are known");
    let kinds: Vec<_> = m.symbols.iter().map(|s| (s.kind, s.name.to_string())).collect();
    assert_eq!(
        kinds,
        [
            (SymbolKind::Fqdn, "app.example.com".into()),
            (SymbolKind::ExternalList, "blocklist".into()),
            (SymbolKind::DynamicGroup, "prod-web".into()),
            (SymbolKind::Region, "US".into()),
            (SymbolKind::Missing, "nobody-defined-this".into()),
            (SymbolKind::Missing, "typo".into()),
        ]
    );
    assert!(r.addresses(&names(&["saas", "any"])).any);
}

#[test]
fn services_and_applications_resolve() {
    let e = firewall();
    let r = Resolver::new(&e, ScopeId(1));
    let web = r.services(&names(&["web-ports"]));
    assert!(web.ports.contains(ProtoPort::new(6, 443)) && web.ports.contains(ProtoPort::new(6, 8443)));
    assert!(!web.source_ports && r.services(&names(&["odd-source"])).source_ports);
    assert!(r.services(&names(&["application-default"])).application_default);
    assert_eq!(r.services(&names(&["nope"])).missing, names(&["nope"]));
    let office = r.applications(&names(&["office"]));
    assert!(office.apps.contains(&"facebook-base".into()) && office.apps.contains(&"ssl".into()));
    let risky = r.applications(&names(&["risky-tunnels"]));
    // The built-in table is no authority on what an application is like.
    let [filter] = &risky.open_filters[..] else { panic!("{risky:?}") };
    assert!(risky.apps.is_empty() && filter.maybe.contains(&"tor".into()) && filter.others);
    assert!(!filter.maybe.contains(&"facebook".into()), "that is of another category");
}

#[test]
fn finds_every_use() {
    let e = firewall();
    let x = XrefIndex::build(&e);
    let v = ScopeId(1);
    let fields = |k, n: &str| {
        let mut f: Vec<_> = x.usages(&key(k, v, n)).iter().map(|u| u.field).collect();
        f.sort_unstable();
        f
    };
    // By its tags it belongs to a dynamic group as well.
    assert_eq!(fields(ObjectKind::Address, "web-1"), ["member", "tag", "translated destination"]);
    assert_eq!(fields(ObjectKind::AddressGroup, "web-servers"), ["destination"]);
    assert_eq!(fields(ObjectKind::Service, "tcp-8443"), ["service"]);
    assert_eq!(fields(ObjectKind::Tag, "prod"), ["tag", "tag"]);
    assert_eq!(fields(ObjectKind::UrlCategory, "partners"), ["category"]);
    assert_eq!(fields(ObjectKind::Schedule, "change-window"), ["schedule"]);
    assert_eq!(fields(ObjectKind::Address, "dmz-gateway"), ["configuration"]);
    assert_eq!(fields(ObjectKind::Tag, "stale"), Vec::<&str>::new());
    assert_eq!(fields(ObjectKind::LogForwarding, "to-siem"), ["log forwarding"]);

    let missing: Vec<_> = x.unresolved().iter().map(|u| u.name.to_string()).collect();
    assert_eq!(missing, ["nobody-defined-this"]);
}

#[test]
fn objects_that_share_a_name_are_told_apart() {
    let any = |tag: &str| format!("<{tag}><member>any</member></{tag}>");
    let rule = ["from", "to", "source", "destination", "application", "service"].map(any).concat()
        + "<action>allow</action><profile-setting><group><member>Office</member></group></profile-setting>";
    let e = Estate::from_xml(
        format!(
            r#"<config version="11.1.0"><devices><entry name="localhost.localdomain"><vsys><entry name="vsys1">
            <application-group><entry name="Office"><members><member>ssl</member></members></entry></application-group>
            <profiles><virus><entry name="Office"/></virus></profiles>
            <profile-group><entry name="Office"><virus><member>Office</member></virus></entry></profile-group>
            <rulebase><security><rules><entry name="web">{rule}</entry></rules></security></rulebase>
            </entry></vsys></entry></devices></config>"#
        )
        .as_bytes(),
    )
    .unwrap();
    let x = XrefIndex::build(&e);
    let fields = |k| x.usages(&key(k, ScopeId(1), "Office")).iter().map(|u| u.field).collect::<Vec<_>>();
    assert_eq!(fields(ObjectKind::ApplicationGroup), Vec::<&str>::new());
    assert_eq!(fields(ObjectKind::Profile(ProfileKind::Virus)), ["profile"]);
    assert_eq!(fields(ObjectKind::ProfileGroup), ["profile group"]);
}

#[test]
fn liveness_follows_membership() {
    let e = firewall();
    let x = XrefIndex::build(&e);
    let live = |k, n: &str| x.is_live(&key(k, ScopeId(1), n));
    assert!(live(ObjectKind::Address, "web-2") && live(ObjectKind::Profile(ProfileKind::Virus), "av-strict"));
    assert!(!live(ObjectKind::AddressGroup, "abandoned"));
    assert!(!live(ObjectKind::Address, "old app"), "used only by an unused group");
    assert!(!live(ObjectKind::AddressGroup, "loop-a") && !live(ObjectKind::AddressGroup, "loop-b"));
    assert!(!live(ObjectKind::Tag, "stale"));
}

#[test]
fn interface_addresses_count_as_use() {
    let e = firewall();
    let x = XrefIndex::build(&e);
    // `dmz-gateway` appears as an interface address, which is an entry name.
    assert!(x.is_live(&key(ObjectKind::Address, ScopeId(1), "dmz-gateway")));
}

#[test]
fn reads_a_panorama_hierarchy() {
    let e = panorama();
    assert_eq!(e.kind, EstateKind::Panorama);
    let order: Vec<_> = e.scopes.iter().map(|s| s.name.to_string()).collect();
    assert_eq!(order, ["shared", "field", "branches"], "parents come before children");
    let branches = e.scope_named("branches").unwrap().id;
    let lineage: Vec<_> = e.lineage(branches).iter().map(|s| e.scope(*s).name.to_string()).collect();
    assert_eq!(lineage, ["branches", "field", "shared"]);
    let r = Resolver::new(&e, branches);
    assert_eq!(r.addresses(&names(&["server"])).ips, IpSet::parse("10.77.0.10").unwrap());
    assert_eq!(r.addresses(&names(&["regional"])).ips, IpSet::parse("10.70.0.0/16").unwrap());
    let interzone = e.scopes[0].defaults.iter().find(|r| &**r.meta.name == "interzone-default").unwrap();
    assert!(interzone.action == Action::Drop && interzone.log_end, "an override replaces the implicit rule");
    assert_eq!(e.scopes[0].defaults.len(), 2);
    let rule = &e.scope(branches).pre.security[0];
    assert!(
        rule.meta.target_negate
            && rule.meta.target.iter().all(|t| &*t.serial == "000000000702" && t.vsys.is_empty())
    );
}

#[test]
fn overrides_are_used_by_inherited_rules() {
    let e = panorama();
    let x = XrefIndex::build(&e);
    let branches = e.scope_named("branches").unwrap().id;
    // Only a shared rule names `dns`, and on branch firewalls it means the override.
    for scope in [e.shared(), branches] {
        assert_eq!(x.usages(&key(ObjectKind::Address, scope, "dns")).len(), 1, "{scope:?}");
    }
    assert!(!x.is_live(&key(ObjectKind::Address, e.shared(), "server")), "hidden by the branch definition");
}

#[test]
fn templates_layer_and_variables_differ_per_device() {
    let e = panorama();
    let a = e.device_by_serial("000000000701").unwrap();
    let b = e.device_by_serial("000000000702").unwrap();
    assert_eq!((&**a.label(), &**b.label()), ("branch-fw-a", "000000000702"));
    assert_eq!(b.bindings.len(), 2, "one binding per virtual system");
    let address =
        |d: &Device, i: &str| e.network(d.network.unwrap()).interface(i).unwrap().addresses[0].0.to_string();
    assert_eq!(address(a, "ethernet1/1"), "203.0.113.9", "the first template in the stack wins");
    assert_eq!(address(a, "ethernet1/2"), "10.77.0.1", "a device value beats the template default");
    assert_eq!(address(b, "ethernet1/2"), "192.168.1.1");
    let zone = e.network(a.network.unwrap()).interface("ethernet1/1").unwrap().zone.clone();
    assert_eq!(zone.as_deref(), Some("untrust"));
    assert!(e.notes.iter().any(|n| n.message.contains("missing-one")));
    assert_eq!(e.devices_under(e.scope_named("field").unwrap().id).count(), 2);
}

#[test]
fn emits_commands_that_recreate_a_node() {
    let e = firewall();
    let v = ScopeId(1);
    let commands = |k, n: &str| set_commands(e.node(e.object_node(&key(k, v, n)).unwrap()).unwrap());
    assert_eq!(
        commands(ObjectKind::Address, "web-1"),
        ["set address web-1 ip-netmask 10.1.20.11", "set address web-1 tag [ web prod ]"]
    );
    assert_eq!(
        commands(ObjectKind::AddressGroup, "abandoned"),
        ["set address-group abandoned static \"old app\""]
    );
    let rule = e.scopes[1].local.security[1].meta.node;
    let lines = set_commands(e.node(rule).unwrap());
    assert_eq!(lines[0], "set rulebase security rules \"publish web\" from untrust");
    assert!(
        lines
            .contains(&"set rulebase security rules \"publish web\" application [ ssl web-browsing ]".into())
    );

    let p = panorama();
    let node = p.object_node(&key(ObjectKind::Address, ScopeId(2), "server")).unwrap();
    assert_eq!(
        set_commands(p.node(node).unwrap()),
        ["set device-group branches address server ip-netmask 10.77.0.10"]
    );
    let node = p.object_node(&key(ObjectKind::Address, ScopeId(0), "dns")).unwrap();
    assert_eq!(set_commands(p.node(node).unwrap()), ["set shared address dns ip-netmask 10.0.0.53"]);
    assert_eq!(p.node(node).unwrap().xpath(), "/config/shared/address/entry[@name='dns']");
}

#[test]
fn refuses_what_is_not_a_configuration() {
    assert!(matches!(Estate::from_xml(b"<html/>"), Err(BuildError::NotAConfig(t)) if t == "html"));
    assert!(matches!(Estate::from_xml(b"<config/>"), Err(BuildError::NoPolicy)));
    assert!(matches!(Estate::from_xml(b"<config"), Err(BuildError::Xml(_))));
}
