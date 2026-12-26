//! Operational commands: which ones only read, and how to write them as XML.

use vertex_xml::{Doc, NodeRef, escape};

/// `request` forms that only report something.
const HARMLESS_REQUESTS: &[&str] = &[
    "license/info",
    "system/software/info",
    "system/external-list/show",
    "system/external-list/stats",
    "system/fqdn/show",
    "content/upgrade/info",
    "content/upgrade/check",
    "anti-virus/upgrade/info",
    "wildfire/upgrade/info",
    "global-protect-client/software/info",
    "plugins/installed",
    "certificate/show",
];

/// `test` forms that only look something up. Others sign somebody in, start a
/// tunnel or restart a routing session.
const HARMLESS_TESTS: &[&str] = &[
    "routing/fib-lookup",
    "routing/mfib-lookup",
    "advanced-routing/fib-lookup",
    "advanced-routing/mfib-lookup",
    "url",
    "url-info-cloud",
    "url-info-host",
    "tag-filter",
];

/// Whether an operational command leaves the device as it is. Anything not
/// recognised counts as a change.
pub fn is_read_only(command: &str) -> bool {
    let Ok(doc) = Doc::parse(command.as_bytes()) else { return false };
    let root = doc.root();
    match root.tag() {
        "show" => true,
        "check" => root.child("pending-changes").is_some() && !branches(root),
        "test" => match root.children().collect::<Vec<_>>().as_slice() {
            [one] if one.tag().ends_with("-policy-match") => true,
            [one] => HARMLESS_TESTS.iter().any(|p| root.at(p).is_some()) && one.children().count() <= 1,
            _ => false,
        },
        "request" => HARMLESS_REQUESTS.iter().any(|p| root.at(p).is_some()) && !branches(root),
        _ => false,
    }
}

/// Whether a request to the API leaves the device as it is. Anything not
/// recognised counts as a change.
pub fn only_reads(form: &[(&str, &str)]) -> bool {
    let value = |key: &str| form.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    // With a name given twice it is open which one counts, and the device may
    // take an unusual one for something else.
    let twice = form.iter().enumerate().any(|(i, (k, _))| form.iter().take(i).any(|(other, _)| other == k));
    let plain = |k: &str| k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let odd = form.iter().any(|(k, _)| !plain(k));
    let reads = match value("type") {
        Some("op") => value("cmd").is_some_and(is_read_only),
        Some("config") => matches!(value("action"), Some("get" | "show" | "complete")),
        Some("log" | "report" | "version" | "export") => true,
        _ => false,
    };
    reads && !twice && !odd
}

/// A second command next to the harmless one would go unnoticed.
fn branches(node: NodeRef<'_>) -> bool {
    let children: Vec<NodeRef<'_>> = node.children().collect();
    match children.as_slice() {
        [] => false,
        [one] => branches(*one),
        _ => true,
    }
}

/// Commands whose last word is a value although it looks like a keyword.
const TAKES_VALUE: &[&str] = &[
    "show interface",
    "show arp",
    "show neighbor interface",
    "show mac",
    "show vlan",
    "show counter interface",
    "show admins",
];

/// Turns a command as typed at the console into the XML the API expects.
///
/// The console grammar does not say which words are values, so numbers,
/// addresses and quoted words are taken as values and the rest as keywords.
pub fn cli_to_xml(line: &str) -> String {
    let mut words: Vec<(String, bool)> = Vec::new();
    let mut chars = line.trim().chars().peekable();
    while let Some(c) = chars.peek().copied() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        let quoted = c == '"' || c == '\'';
        let mut word = String::new();
        if quoted {
            chars.next();
            word.extend(chars.by_ref().take_while(|x| *x != c));
        } else {
            while let Some(x) = chars.next_if(|x| !x.is_whitespace()) {
                word.push(x);
            }
        }
        words.push((word, quoted));
    }
    let mut out = String::new();
    let mut open: Vec<String> = Vec::new();
    let mut so_far = String::new();
    let mut last_was_value = false;
    for (i, (word, quoted)) in words.iter().enumerate() {
        let looks = word.chars().next().is_some_and(|c| !c.is_ascii_alphabetic())
            || word.contains(['.', '/', ':', '\\', '@', '*']);
        let known = i + 1 == words.len() && TAKES_VALUE.contains(&so_far.as_str());
        let value = i > 0 && !last_was_value && (*quoted || looks || known);
        if value {
            out.push_str(&escape(word));
            if let Some(tag) = open.pop() {
                out.push_str(&format!("</{tag}>"));
            }
        } else {
            out.push_str(&format!("<{word}>"));
            open.push(word.clone());
        }
        if !so_far.is_empty() {
            so_far.push(' ');
        }
        so_far.push_str(word);
        last_was_value = value;
    }
    while let Some(tag) = open.pop() {
        out.push_str(&format!("</{tag}>"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_xml_devices_expect() {
        for (line, xml) in [
            ("show system info", "<show><system><info></info></system></show>"),
            ("show interface all", "<show><interface>all</interface></show>"),
            ("show session id 42", "<show><session><id>42</id></session></show>"),
            (
                "show session all filter source 10.1.1.1 destination-port 443",
                "<show><session><all><filter><source>10.1.1.1</source><destination-port>443</destination-port></filter></all></session></show>",
            ),
            (
                "show user group name \"corp\\it & ops\"",
                "<show><user><group><name>corp\\it &amp; ops</name></group></user></show>",
            ),
        ] {
            assert_eq!(cli_to_xml(line), xml, "{line}");
            assert!(is_read_only(xml));
        }
    }

    #[test]
    fn only_known_commands_count_as_reading() {
        for (xml, expected) in [
            ("<request><license><info/></license></request>", true),
            ("<request><restart><system/></restart></request>", false),
            ("<request><license><info/></license><restart><system/></restart></request>", false),
            ("<request><license><info/><fetch/></license></request>", false),
            ("<test><security-policy-match/></test>", true),
            ("<test><vpn><ike-sa/></vpn></test>", false),
            ("<test><security-policy-match/><vpn><ike-sa/></vpn></test>", false),
            ("<test><routing><fib-lookup><ip>10.1.1.1</ip></fib-lookup></routing></test>", true),
            (
                "<test><routing><bgp><virtual-router>a<restart/></virtual-router></bgp></routing></test>",
                false,
            ),
            ("<test><routing><fib-lookup/><bgp/></routing></test>", false),
            ("<test><authentication><username>anna</username></authentication></test>", false),
            ("<test><url>app.example</url></test>", true),
            ("<clear><session><all/></session></clear>", false),
            ("<set><cli/></set>", false),
            ("<check><pending-changes/></check>", true),
            ("<check><data-access-passwd/></check>", false),
            ("not xml", false),
        ] {
            assert_eq!(is_read_only(xml), expected, "{xml}");
            assert_eq!(only_reads(&[("type", "op"), ("cmd", xml)]), expected, "{xml}");
        }
    }

    #[test]
    fn requests_that_only_read() {
        for (form, expected) in [
            (&[("type", "config"), ("action", "get"), ("xpath", "/config")][..], true),
            (&[("type", "config"), ("action", "delete"), ("xpath", "/config/shared")], false),
            (&[("type", "log"), ("log-type", "traffic")], true),
            (&[("type", "user-id"), ("cmd", "<uid-message/>")], false),
            (&[("type", "commit"), ("cmd", "<commit/>")], false),
            (&[("type", "import"), ("category", "configuration")], false),
            // Which one counts is up to the device.
            (&[("type", "config"), ("action", "get"), ("action", "delete")], false),
            (&[("type", "config"), ("action", "get"), (" action", "delete")], false),
            (&[("type", "config"), ("action", "get"), ("action[]", "delete")], false),
            (&[("type", "config"), ("action", "get"), ("Action", "delete")], false),
            (&[], false),
        ] {
            assert_eq!(only_reads(form), expected, "{form:?}");
        }
    }
}
