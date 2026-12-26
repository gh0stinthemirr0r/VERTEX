#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use std::collections::BTreeSet;
use vertex_xml::{ChangeKind, Detail, Doc, NodeRef, XmlError, diff};

const CONFIG: &str = r#"<?xml version="1.0"?>
<config version="11.1.0" urldb="paloaltonetworks">
  <devices>
    <entry name="localhost.localdomain">
      <vsys>
        <entry name="vsys1">
          <rulebase><security><rules>
            <entry name="allow &amp; log" uuid="aa-1" dirtyId="4">
              <source><member>any</member></source>
              <description><![CDATA[a < b]]> &#233;t&#xE9;</description>
              <log-end>yes</log-end>
            </entry>
            <entry name="deny-all"><source/></entry>
          </rules></security></rulebase>
        </entry>
      </vsys>
    </entry>
  </devices>
</config>"#;

fn doc(s: &str) -> Doc {
    Doc::parse(s.as_bytes()).unwrap()
}

#[test]
fn reads_names_text_attributes_and_lines() {
    let d = doc(CONFIG);
    let rules = d.root().at("devices/entry/vsys/entry/rulebase/security/rules").unwrap();
    let rule = rules.entry("allow & log").unwrap();
    assert_eq!(rule.line(), 8);
    assert_eq!(rule.attr("uuid"), Some("aa-1"));
    assert_eq!(rule.attr("nope"), None);
    assert_eq!(rule.text_at("description"), Some("a < b été"));
    assert_eq!(rule.members_at("source").collect::<Vec<_>>(), vec!["any"]);
    assert!(rule.flag("log-end") && !rule.flag("log-start"));
    assert_eq!(
        rule.xpath(),
        "/config/devices/entry[@name='localhost.localdomain']/vsys/entry[@name='vsys1']/rulebase/security/rules/entry[@name='allow & log']"
    );
    assert_eq!(rule.path(), "vsys › vsys1 › rulebase › security › rules › allow & log");
    assert_eq!(d.root().descend().count(), d.len());
}

#[test]
fn quotes_awkward_names_in_xpath() {
    let d = doc(r#"<a><entry name="it's"/><entry name="it's &quot;x&quot;"/></a>"#);
    let paths: Vec<String> = d.root().entries().map(|e| e.xpath()).collect();
    assert_eq!(paths[0], r#"/a/entry[@name="it's"]"#);
    assert_eq!(paths[1], r#"/a/entry[@name=concat('it', "'", 's "x"')]"#);
}

#[test]
fn round_trips_through_its_own_writer() {
    let d = doc(CONFIG);
    for text in [d.root().to_xml(), d.root().to_compact_xml()] {
        let again = doc(&text);
        assert_eq!(again.fingerprint(), d.fingerprint());
        assert!(diff(d.root(), again.root()).is_empty());
    }
}

#[test]
fn rejects_malformed_and_hostile_input() {
    for bad in ["", "   ", "<a><b></a>", "<a>", "<a/><b/>", "not xml <"] {
        assert!(Doc::parse(bad.as_bytes()).is_err(), "{bad:?} should fail");
    }
    let deep = "<a>".repeat(100_000);
    assert!(matches!(Doc::parse(deep.as_bytes()), Err(XmlError::TooDeep { .. })));
    // A DTD entity must be shown as written, never expanded.
    let bomb = r#"<!DOCTYPE a [<!ENTITY x "boom">]><a>&x;</a>"#;
    assert_eq!(doc(bomb).root().text(), "&x;");
    match Doc::parse(b"<a>\n<b>\n</c></a>") {
        Err(XmlError::Syntax { line, .. }) => assert_eq!(line, 3),
        other => unreachable!("expected a syntax error, got {:?}", other.err()),
    }
    // One bad byte in a description must not lose the document.
    assert!(Doc::parse(b"<a><d>caf\xe9</d></a>").is_ok());
}

#[test]
fn characters_that_act_are_replaced() {
    let evil = "a\u{1b}[31mb\u{9b}8mc\u{7f}";
    let source = format!("<r><entry name=\"{evil}\"><t>x{evil}&#27;[2J é\tü</t></entry></r>");
    let d = doc(&source);
    let e = d.root().children().next().unwrap();
    assert_eq!(e.name(), Some("a\u{fffd}[31mb\u{fffd}8mc\u{fffd}"));
    let t = e.children().next().unwrap();
    assert_eq!(t.text(), "xa\u{fffd}[31mb\u{fffd}8mc\u{fffd}\u{fffd}[2J é\tü");
}

#[test]
fn ignores_edit_metadata_and_member_order() {
    let a = doc(
        r#"<r><entry name="x" dirtyId="1" time="t1"><s><member>a</member><member>b</member></s></entry></r>"#,
    );
    let b = doc(r#"<r><entry name="x" dirtyId="9"><s><member>b</member><member>a</member></s></entry></r>"#);
    assert!(diff(a.root(), b.root()).is_empty());
}

#[test]
fn reports_each_kind_of_change_once() {
    let a = doc(r#"<rules>
        <entry name="one"><action>allow</action><source><member>a</member><member>b</member></source></entry>
        <entry name="two"/><entry name="three"/><entry name="gone"/></rules>"#);
    let b = doc(r#"<rules>
        <entry name="three"/>
        <entry name="one"><action>deny</action><source><member>b</member><member>c</member></source></entry>
        <entry name="two"/><entry name="new"/></rules>"#);
    let changes = diff(a.root(), b.root());
    let name = |id: Option<u32>, d: &Doc| d.node(id.unwrap()).unwrap().name().unwrap_or("").to_owned();
    assert_eq!(changes.len(), 5, "{changes:#?}");
    assert_eq!(changes[0].detail, Detail::Value { before: "allow".into(), after: "deny".into() });
    assert_eq!(changes[1].detail, Detail::Members { added: vec!["c".into()], removed: vec!["a".into()] });
    assert_eq!((changes[2].kind, name(changes[2].before, &a)), (ChangeKind::Removed, "gone".into()));
    assert_eq!((changes[3].kind, name(changes[3].after, &b)), (ChangeKind::Added, "new".into()));
    // Only "three" moved: "one" and "two" kept their relative order.
    assert_eq!((changes[4].kind, name(changes[4].after, &b)), (ChangeKind::Moved, "three".into()));
    assert_eq!(changes[4].detail, Detail::Position { before: 2, after: 0 });
}

/// Everything a diff should notice, in a comparable form.
fn canonical(n: NodeRef<'_>) -> String {
    let kids: Vec<String> = n.children().map(canonical).collect();
    let members = !kids.is_empty() && n.children().all(|c| c.tag() == "member");
    let body =
        if members { kids.into_iter().collect::<BTreeSet<_>>().into_iter().collect() } else { kids.concat() };
    format!("<{}:{}:{}>{body}</>", n.tag(), n.name().unwrap_or(""), n.text())
}

fn arb_rules() -> impl Strategy<Value = String> {
    let rule = (0u8..6, prop::collection::vec(0u8..4, 0..4), prop::bool::ANY);
    prop::collection::vec(rule, 0..6).prop_map(|rules| {
        let mut seen = BTreeSet::new();
        let mut out = String::from("<rules>");
        for (name, members, allow) in rules {
            if !seen.insert(name) {
                continue;
            }
            out.push_str(&format!("<entry name=\"r{name}\"><source>"));
            for m in members {
                out.push_str(&format!("<member>m{m}</member>"));
            }
            out.push_str(&format!(
                "</source><action>{}</action></entry>",
                if allow { "allow" } else { "deny" }
            ));
        }
        out + "</rules>"
    })
}

proptest! {
    #[test]
    fn diff_is_empty_exactly_when_configuration_is_equal(a in arb_rules(), b in arb_rules()) {
        let (a, b) = (doc(&a), doc(&b));
        prop_assert!(diff(a.root(), a.root()).is_empty());
        prop_assert_eq!(diff(a.root(), b.root()).is_empty(), canonical(a.root()) == canonical(b.root()));
    }
}
