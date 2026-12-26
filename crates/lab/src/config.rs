//! Whole configurations: Panorama's, and each firewall's as it runs it.

use crate::tree::Node;
use crate::world::{Device, FIREWALLS, GROUPS, PANORAMA, STACKS, VARIABLES, lineage};
use crate::{network, policy};

const DEVICE: &str = "devices/[localhost.localdomain]";

fn root(version: &str) -> Node {
    let mut n = Node::new("config");
    let short: Vec<&str> = version.split('.').take(2).collect();
    n.attrs.push(("version".into(), format!("{}.0", short.join("."))));
    n.put("mgt-config/users/[admin]/permissions/role-based/superuser", "yes");
    n.put("mgt-config/users/[audit]/permissions/role-based/superreader", "yes");
    n
}

/// Panorama's own configuration.
pub fn panorama() -> Node {
    let mut n = root(PANORAMA.version);
    let system = n.make(&format!("{DEVICE}/deviceconfig/system"));
    system.put("hostname", PANORAMA.name).put("ip-address", PANORAMA.management);
    system.put("timezone", "UTC");
    let shared = policy::scope("shared");
    n.make("shared").merge(shared);
    for (group, parent) in GROUPS {
        let mut scope = policy::scope(group);
        for d in FIREWALLS.iter().filter(|d| d.group == Some(*group)) {
            scope.make(&format!("devices/[{}]", d.serial));
        }
        n.make(&format!("{DEVICE}/device-group/[{group}]")).merge(scope);
        if let Some(parent) = parent {
            let path = format!("readonly/{DEVICE}/device-group/[{group}]/parent-dg");
            n.put(&path, *parent);
        } else {
            n.make(&format!("readonly/{DEVICE}/device-group/[{group}]"));
        }
    }
    for (name, config) in network::templates() {
        let template = n.make(&format!("{DEVICE}/template/[{name}]"));
        if name == "Branch-Network" {
            for (variable, _) in VARIABLES[0].1 {
                template.put(&format!("variable/[{variable}]/type/ip-netmask"), "None");
            }
        }
        template.children.push(config);
    }
    for (stack, templates) in STACKS {
        let s = n.make(&format!("{DEVICE}/template-stack/[{stack}]"));
        s.list("templates", *templates);
        for d in FIREWALLS.iter().filter(|d| d.stack == Some(*stack)) {
            let node = s.make(&format!("devices/[{}]", d.serial));
            let own = VARIABLES.iter().find(|(serial, _)| *serial == d.serial);
            for (variable, value) in own.into_iter().flat_map(|(_, v)| v.iter()) {
                node.put(&format!("variable/[{variable}]/type/ip-netmask"), *value);
            }
        }
    }
    // Names are not part of it. Whoever wants them has to ask for the devices.
    for d in FIREWALLS.iter().filter(|d| d.group.is_some()) {
        n.make(&format!("mgt-config/devices/[{}]", d.serial));
    }
    n
}

/// What a firewall keeps itself: its identity, and everything if unmanaged.
pub fn local(d: &Device) -> Node {
    let mut n = root(d.version);
    if d.stack.is_none() {
        n.merge(network::standalone());
        n.make(&format!("{DEVICE}/vsys/[vsys1]")).merge(policy::standalone());
        n.make("shared");
    } else {
        n.make(&format!("{DEVICE}/vsys/[vsys1]"));
        n.put(
            &format!("{DEVICE}/deviceconfig/system/panorama/local-panorama/panorama-server"),
            PANORAMA.management,
        );
    }
    let system = n.make(&format!("{DEVICE}/deviceconfig/system"));
    system.put("hostname", d.name).put("ip-address", d.management).put("netmask", "255.255.255.0");
    if d.stack.is_some_and(|s| s != "Branch-Stack") {
        system.make("permitted-ip/[10.10.250.0/24]");
    }
    if let Some(peer) = d.peer.and_then(crate::world::device) {
        let h = n.make(&format!("{DEVICE}/deviceconfig/high-availability/group"));
        h.put("peer-ip", peer.management);
        h.put("election-option/device-priority", if d.active { "90" } else { "110" });
    }
    n
}

/// The local configuration with the templates Panorama pushes on top.
pub fn effective(d: &Device) -> Node {
    let mut out = local(d);
    let Some((_, templates)) = STACKS.iter().find(|(s, _)| Some(*s) == d.stack) else { return out };
    let mut merged = Node::new("config");
    for t in templates.iter().rev() {
        if let Some(layer) = network::template(t) {
            merged.merge(layer);
        }
    }
    if let Some((_, values)) = VARIABLES.iter().find(|(serial, _)| *serial == d.serial) {
        substitute(&mut merged, values);
    }
    // What the device sets itself wins over the templates.
    merged.merge(std::mem::take(&mut out));
    merged.attrs = local(d).attrs;
    merged
}

fn substitute(n: &mut Node, values: &[(&str, &str)]) {
    let value = |t: &str| values.iter().find(|(k, _)| *k == t).map(|(_, v)| (*v).to_owned());
    if let Some(v) = value(&n.text) {
        n.text = v;
    }
    for (_, a) in &mut n.attrs {
        if let Some(v) = value(a) {
            *a = v;
        }
    }
    for c in &mut n.children {
        substitute(c, values);
    }
}

/// Policy as Panorama pushes it: one level, in the order it is evaluated.
pub fn pushed(d: &Device, panorama: &Node) -> Option<Node> {
    let groups = lineage(d.group?);
    let of = |g: &&str| panorama.at(&format!("{DEVICE}/device-group/[{g}]"));
    let scopes: Vec<&Node> =
        panorama.at("shared").into_iter().chain(groups.iter().rev().filter_map(of)).collect();
    let mut out = Node::new("panorama");
    let mut rulebases = [Node::new("pre-rulebase"), Node::new("post-rulebase")];
    for scope in scopes {
        // A device group's object replaces one of the same name further up.
        let is_objects = |c: &&Node| !c.tag.ends_with("-rulebase") && c.tag != "devices";
        for list in scope.children.iter().filter(is_objects) {
            let into = out.make(&list.tag);
            for item in &list.children {
                let same = |c: &Node| c.tag == item.tag && item.name().is_some() && c.name() == item.name();
                into.children.retain(|c| !same(c));
                into.children.push(item.clone());
            }
        }
        for rb in &mut rulebases {
            for kind in scope.at(&rb.tag).into_iter().flat_map(|own| &own.children) {
                let rules = kind.at("rules").map(|r| r.children.clone()).unwrap_or_default();
                let after = rb.tag == "post-rulebase";
                let into = rb.make(&format!("{}/rules", kind.tag));
                // Pre rules run from the top down, post rules from the bottom up.
                let at = if after { 0 } else { into.children.len() };
                into.children.splice(at..at, rules);
            }
        }
    }
    out.children.extend(rulebases);
    Some(out)
}
