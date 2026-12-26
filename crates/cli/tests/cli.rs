//! The program as a script would use it.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const FIREWALL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/firewall.xml");

fn vertex(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vertex")).args(args).env_remove("VERTEX_API_KEY").output().unwrap()
}

/// The exit code, what was printed, and what was said about it.
fn run(args: &[&str]) -> (i32, String, String) {
    let o = vertex(args);
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (o.status.code().unwrap(), text(&o.stdout), text(&o.stderr))
}

#[test]
fn an_audit_can_stop_a_pipeline() {
    let (code, out, _) = run(&["audit", FIREWALL]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Policy audit") && out.contains("Findings") && !out.contains('\u{1b}'), "{out}");
    let (code, _, why) = run(&["audit", FIREWALL, "--fail-on", "low"]);
    assert_eq!(code, 1);
    assert!(why.contains("at least of severity low"), "{why}");
    let (code, out, _) = run(&["audit", FIREWALL, "--format", "json"]);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["report"]["checks"].as_array().unwrap().len() > 40);
}

/// A lab that runs elsewhere, as `vertex lab` does, is asked like a real device.
/// Nobody may take the answer for one about a real device.
#[test]
fn what_is_simulated_says_so() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (at, finger, key, _lab) = runtime.block_on(async {
        let lab = vertex_lab::Lab::start(None).await.unwrap();
        lab.declare();
        let at = lab.endpoint("br1-fw").unwrap().address.to_string();
        let end: vertex_panos::Endpoint = at.parse().unwrap();
        let patience = std::time::Duration::from_secs(20);
        let finger = vertex_panos::inspect_certificate(&end, patience).await.unwrap().fingerprint;
        let trust = vertex_panos::Trust::Pinned(finger.parse().unwrap());
        let (user, password, _) = vertex_lab::ACCOUNTS[1];
        let key = vertex_panos::Client::keygen(end, trust, user, &password.into(), patience).await.unwrap();
        (format!("https://{at}"), finger, key, lab)
    });
    let folder = tempfile::tempdir().unwrap();
    let ask = |more: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vertex"));
        c.args(["audit", &at, "--fingerprint", &finger]).args(more);
        let o = c.env("VERTEX_API_KEY", secrecy::ExposeSecret::expose_secret(&key)).output().unwrap();
        let why = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(o.status.success() && why.contains("is simulated"), "{why}");
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    assert!(ask(&[]).contains("Policy audit (LAB)"));
    let v: serde_json::Value = serde_json::from_str(&ask(&["--format", "json"])).unwrap();
    assert_eq!(v["simulated"], true);
    for name in ["a.txt", "a.html", "a.md", "a.csv", "a.json", "a.sarif"] {
        let file = folder.path().join(name);
        ask(&["--out", file.to_str().unwrap()]);
        let text = std::fs::read_to_string(&file).unwrap();
        let marks = ["(LAB)", ",simulated", "\"simulated\": true"];
        assert!(
            marks.iter().any(|m| text.contains(m)),
            "{name}: {}",
            text.chars().take(2000).collect::<String>()
        );
    }
}

#[test]
fn results_are_written_in_the_form_the_name_asks_for() {
    let folder = tempfile::tempdir().unwrap();
    let starts: [(&str, &[u8]); 8] = [
        ("a.pdf", b"%PDF"),
        ("a.xlsx", b"PK"),
        ("a.docx", b"PK"),
        ("a.html", b"<!"),
        ("a.md", b"# "),
        ("a.csv", b"\xef\xbb\xbf"),
        ("a.sarif", b"{"),
        ("a.txt", b"Policy audit"),
    ];
    for (name, start) in starts {
        let file = folder.path().join(name);
        let (code, out, why) = run(&["audit", FIREWALL, "--out", file.to_str().unwrap()]);
        assert_eq!((code, out.as_str()), (0, ""), "{name}: {why}");
        assert!(std::fs::read(&file).unwrap().starts_with(start), "{name}");
    }
    let sarif: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.path().join("a.sarif")).unwrap()).unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    let odd = folder.path().join("a.odt");
    assert_eq!(run(&["audit", FIREWALL, "--out", odd.to_str().unwrap()]).0, 2);
    assert_eq!(run(&["audit", FIREWALL, "--format", "pdf"]).0, 2);
}

fn write(folder: &Path, name: &str, text: &str) -> String {
    let file = folder.join(name);
    std::fs::write(&file, text).unwrap();
    file.to_str().unwrap().to_owned()
}

#[test]
fn changes_are_judged_by_what_they_do() {
    let folder = tempfile::tempdir().unwrap();
    let xml = std::fs::read_to_string(FIREWALL).unwrap();
    let opened = write(
        folder.path(),
        "opened.xml",
        &xml.replace("<member>web-browsing</member>", "<member>any</member>"),
    );
    let (code, out, _) = run(&["diff", FIREWALL, FIREWALL, "--fail-on", "any"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Every session is treated as before"));
    let (code, out, why) = run(&["diff", FIREWALL, &opened, "--fail-on", "opened"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("Browsing") && why.contains("blocked is allowed"), "{out}{why}");
    // The other way round, nothing is opened, but traffic changes.
    assert_eq!(run(&["diff", &opened, FIREWALL, "--fail-on", "opened"]).0, 0);
    assert_eq!(run(&["diff", &opened, FIREWALL, "--fail-on", "traffic"]).0, 1);
    // A statement that no longer holds always counts.
    let guards =
        write(folder.path(), "g.txt", "No SSH for visitors: block zone guest -> zone outside any:22 ssh\n");
    let (code, _, why) = run(&["diff", FIREWALL, &opened, "--guards", &guards]);
    assert_eq!(code, 1);
    assert!(why.contains("1 statement is no longer true"), "{why}");
}

#[test]
fn sessions_and_statements_are_tested() {
    let session = "10.1.10.7 -> 198.51.100.7:443 ssl";
    assert_eq!(run(&["trace", FIREWALL, session, "--expect", "allowed"]).0, 0);
    let (code, _, why) = run(&["trace", FIREWALL, session, "--expect", "blocked"]);
    assert_eq!((code, why.trim()), (1, "The outcome is allowed."));
    let (code, _, why) = run(&["trace", FIREWALL, "10.1.1.5 -> [2001:db8::1]:443 ssl"]);
    assert!(code == 2 && why.contains("not one of each"), "{why}");
    assert_eq!(run(&["trace", FIREWALL, "nonsense"]).0, 2);
    let folder = tempfile::tempdir().unwrap();
    let good = write(
        folder.path(),
        "good.txt",
        "# both hold\nblock zone guest -> zone inside\nallow zone inside -> zone outside ssl\n",
    );
    let (code, out, _) = run(&["test", FIREWALL, &good]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Every guardrail holds"), "{out}");
    // A zone that nobody has could be a typing mistake.
    let wrong = write(folder.path(), "wrong.txt", "Visitors: block zone gest -> zone inside\n");
    let (code, _, why) = run(&["test", FIREWALL, &wrong]);
    assert_eq!((code, why.trim()), (0, "‘Visitors’ applies nowhere. There is no zone gest here."));
    let bad = write(folder.path(), "bad.txt", "block zone guest -> zone outside any:443\n");
    assert_eq!(run(&["test", FIREWALL, &bad]).0, 1);
    let broken = write(folder.path(), "broken.txt", "guests may not\n");
    let (code, _, why) = run(&["test", FIREWALL, &broken]);
    assert_eq!(code, 2);
    assert!(why.starts_with("Line 1"), "{why}");
}

#[test]
fn cleanup_prints_commands_to_run() {
    let (code, out, _) = run(&["cleanup", FIREWALL, "--commands"]);
    assert_eq!((code, out.trim()), (0, "delete rulebase security rules \"Browsing again\""));
    let (_, undo, _) = run(&["cleanup", FIREWALL, "--undo"]);
    assert!(undo.contains("set rulebase security rules \"Browsing again\" action allow"), "{undo}");
    // Plain text under the name of a Word file would open nowhere.
    let folder = tempfile::tempdir().unwrap();
    let (text, word) = (folder.path().join("a.set"), folder.path().join("a.docx"));
    assert_eq!(run(&["cleanup", FIREWALL, "--commands", "--out", text.to_str().unwrap()]).0, 0);
    let (code, _, why) = run(&["cleanup", FIREWALL, "--commands", "--out", word.to_str().unwrap()]);
    assert!(code == 2 && why.contains("plain text"), "{why}");
    assert!(text.exists() && !word.exists());
}

#[test]
fn rules_are_judged_before_they_are_filtered() {
    let (code, out, _) = run(&["rules", FIREWALL, "is:shadowed OR is:redundant", "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let names: Vec<&str> = v["rows"].as_array().unwrap().iter().filter_map(|r| r["name"].as_str()).collect();
    assert_eq!((code, names), (0, vec!["Browsing again"]));
}

/// Other programs go on with JSON, so no list in it ends with "3 more".
#[test]
fn json_names_everything() {
    let folder = tempfile::tempdir().unwrap();
    let hosts: Vec<String> = (0..30).map(|i| format!("198.51.100.{}", 2 * i + 1)).collect();
    let apps = ["telnet", "ftp", "tftp", "rsh", "rlogin", "imap", "pop3", "smtp"];
    let one = |tag: &str, all: &[&str]| {
        let all: String = all.iter().map(|m| format!("<member>{m}</member>")).collect();
        format!("<{tag}>{all}</{tag}>")
    };
    let sources: Vec<&str> = hosts.iter().map(String::as_str).collect();
    let rule = format!(
        "<entry name=\"Partners\">{}{}{}{}{}{}<action>allow</action></entry></rules></security>",
        one("from", &["outside"]),
        one("to", &["inside"]),
        one("source", &sources),
        one("destination", &["10.1.10.7"]),
        one("application", &apps),
        one("service", &["any"]),
    );
    let xml = std::fs::read_to_string(FIREWALL).unwrap().replace("</rules></security>", &rule);
    let file = write(folder.path(), "partners.xml", &xml);
    let guards = write(folder.path(), "g.txt", "block zone outside -> zone inside\n");
    let questions: [&[&str]; 4] = [
        &["rules", &file, "name:partners"],
        &["exposure", &file],
        &["test", &file, &guards],
        &["diff", FIREWALL, &file],
    ];
    for question in questions {
        let (_, out, why) = run(&[question, &["--format", "json"]].concat());
        let all = hosts.iter().all(|h| out.contains(&format!("\"{h}\"")));
        assert!(all && !out.contains(" more\""), "{question:?}: {why}{out}");
        // On a screen, the first ones say enough.
        let (_, out, _) = run(question);
        assert!(!out.contains(&hosts[29]) && out.contains(" more"), "{question:?}: {out}");
    }
    let details = |more: &[&str]| run(&[&["audit", &file], more].concat()).1;
    let named = |text: &str| apps.iter().filter(|a| text.contains(*a)).count();
    let finding = |text: String| text.lines().find(|l| l.contains("telnet")).unwrap().to_owned();
    assert_eq!(named(&finding(details(&["--format", "json"]))), apps.len());
    assert!(details(&["--format", "sarif"]).contains(" and 3 more"));
}

/// A Panorama with two groups below a shared one, and `n` rules in the first.
fn panorama(n: usize) -> String {
    let rule = |name: &str, from: &str, to: &str, app: &str| {
        let one = |tag: &str, v: &str| format!("<{tag}><member>{v}</member></{tag}>");
        format!(
            "<entry name=\"{name}\">{}{}{}{}{}{}<action>allow</action></entry>",
            one("from", from),
            one("to", to),
            one("source", "any"),
            one("destination", "any"),
            one("application", app),
            one("service", "application-default"),
        )
    };
    let many: String = (0..n).map(|i| rule(&format!("Rule {i}"), &format!("z{i}"), "out", "ssl")).collect();
    let group = |name: &str, rules: &str| {
        format!(
            "<entry name=\"{name}\"><pre-rulebase><security><rules>{rules}</rules></security></pre-rulebase></entry>"
        )
    };
    format!(
        "<config version=\"11.1.0\"><shared><pre-rulebase><security><rules>{}</rules></security></pre-rulebase></shared>\
         <devices><entry name=\"localhost.localdomain\"><device-group>{}{}</device-group></entry></devices>\
         <readonly><devices><entry name=\"localhost.localdomain\"><device-group/></entry></devices></readonly></config>",
        rule("Anything", "any", "any", "any"),
        group("North", &many),
        group("South", &rule("Mail", "in", "out", "smtp")),
    )
}

#[test]
fn every_place_and_every_rule_is_looked_at() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("panorama.xml");
    std::fs::write(&file, panorama(1200)).unwrap();
    let file = file.to_str().unwrap();
    // More than a page of a table, one sheet for each place.
    let (code, out, why) = run(&["rules", file, "--format", "csv"]);
    assert_eq!(code, 0, "{why}");
    assert!(
        out.contains("Rule 1199") && out.contains("Mail") && out.contains("North") && out.contains("South")
    );
    let (_, out, _) = run(&["rules", file, "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v[0]["place"], "North");
    assert_eq!(v[0]["result"]["rows"].as_array().unwrap().len(), 1203);
    let (_, out, _) = run(&["rules", file, "is:shadowed", "--target", "South"]);
    assert!(out.contains("South —") && out.contains("Mail"), "{out}");
    // One finding of a shared rule, and not one for each group.
    let (code, _, why) = run(&["audit", file, "--fail-on", "high"]);
    assert_eq!(code, 1);
    let (_, _, south) = run(&["audit", file, "--fail-on", "high", "--target", "South"]);
    assert_eq!(why, south);
    let (code, out, _) = run(&["exposure", file]);
    assert_eq!(code, 0);
    assert!(out.contains("Every place —"), "{out}");
    let (code, _, why) = run(&["trace", file, "10.1.1.1 -> 8.8.8.8:443 ssl"]);
    assert!(code == 2 && why.contains("--target: North, South"), "{why}");
}

#[test]
fn mistakes_are_explained() {
    let (code, _, why) = run(&["audit", "missing.xml"]);
    assert_eq!((code, why.trim()), (2, "There is no file missing.xml"));
    let (code, _, why) = run(&["rules", FIREWALL, "--target", "Nowhere"]);
    assert!(code == 2 && why.contains("vsys1"), "{why}");
    // A filter that cannot be answered finds nothing, which must not look like an answer.
    let (code, _, why) = run(&["rules", FIREWALL, "hits=0"]);
    assert!(code == 2 && why.contains("How often"), "{why}");
    let (code, _, why) = run(&["rules", FIREWALL, "is:useless"]);
    assert!(code == 2 && why.contains("shadowed"), "{why}");
    let (code, _, why) = run(&["audit", "https://127.0.0.1:1"]);
    assert!(code == 2 && why.contains("VERTEX_API_KEY"), "{why}");
}

/// One request over a plain connection, so that every header is ours.
fn ask(port: u16, head: &str, body: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "{head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn the_browser_door_opens_only_for_its_owner() {
    let folder = tempfile::tempdir().unwrap();
    write(folder.path(), "index.html", "<title>VERTEX</title>");
    let token = "a-token-only-this-test-knows";
    // It is ended by force, so it cannot clear what it keeps here itself.
    let spare = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vertex"))
        .args(["serve", "--temporary", "--ui", folder.path().to_str().unwrap()])
        .envs(["TMP", "TEMP", "TMPDIR"].map(|n| (n, spare.path())))
        .env("VERTEX_TOKEN", token)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let address =
        lines.find_map(|l| l.unwrap().trim().strip_prefix("http://127.0.0.1:").map(str::to_owned)).unwrap();
    let port: u16 = address.split('/').next().unwrap().parse().unwrap();
    let host = format!("Host: 127.0.0.1:{port}");
    let status = |t: String| t.split(' ').nth(1).unwrap().to_owned();
    let page = ask(port, &format!("GET / HTTP/1.1\r\n{host}"), "");
    assert!(
        page.contains("<title>VERTEX</title>")
            && page.contains("content-security-policy: default-src 'self'")
    );
    assert_eq!(status(ask(port, "GET / HTTP/1.1\r\nHost: attacker.example", "")), "421");
    assert_eq!(status(ask(port, &format!("GET /../secret.txt HTTP/1.1\r\n{host}"), "")), "404");
    let rpc = format!("POST /rpc/app.info HTTP/1.1\r\n{host}");
    assert_eq!(status(ask(port, &rpc, "{}")), "401");
    assert_eq!(status(ask(port, &format!("{rpc}\r\nAuthorization: Bearer wrong"), "{}")), "401");
    assert_eq!(status(ask(port, &format!("GET /events HTTP/1.1\r\n{host}"), "")), "401");
    let good = ask(port, &format!("{rpc}\r\nAuthorization: Bearer {token}"), "{}");
    assert!(good.contains("\"version\""), "{good}");
    child.kill().unwrap();
    child.wait().unwrap();
}
