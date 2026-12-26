//! Answers as readable text, the way the console would show them.

use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;
use ts_rs::TS;
use vertex_panos::logs::{LogEntry, LogKind, LogQuery};
use vertex_panos::{Client, Error, cli_to_xml};
use vertex_xml::NodeRef;

/// Widest column of a table. Longer values are cut.
const WIDEST: usize = 44;

/// What a command printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub command: String,
    pub text: String,
    /// Why there is no text.
    pub error: Option<String>,
    /// The command exists only at the console and has to be run there.
    pub console: bool,
}

/// Text as it is, lists as tables, everything else as `name: value`.
pub fn render(node: NodeRef<'_>) -> String {
    if !node.has_children() {
        return node.text().to_owned();
    }
    let mut out = String::new();
    write(node, 0, &mut out);
    out
}

fn is_leaf(n: NodeRef<'_>) -> bool {
    !n.has_children()
}

fn label(n: NodeRef<'_>) -> String {
    match (n.tag(), n.name()) {
        ("entry", Some(name)) => name.to_owned(),
        (tag, Some(name)) => format!("{tag} {name}"),
        (tag, None) => tag.to_owned(),
    }
}

fn write(node: NodeRef<'_>, depth: usize, out: &mut String) {
    let children: Vec<NodeRef<'_>> = node.children().collect();
    let indent = "  ".repeat(depth);
    let mut i = 0;
    while i < children.len() {
        let c = children[i];
        // A run of similar elements with only values inside makes a table.
        let run = children[i..]
            .iter()
            .take_while(|n| n.tag() == c.tag() && !is_leaf(**n) && n.children().all(is_leaf))
            .count();
        if run >= 2 {
            table(&children[i..i + run], &indent, out);
            i += run;
            continue;
        }
        if is_leaf(c) {
            let text = c.text().trim();
            match c.tag() {
                "member" | "line" => out.push_str(&format!("{indent}{text}\n")),
                _ if text.contains('\n') => out.push_str(&format!("{indent}{}:\n{text}\n", label(c))),
                _ => out.push_str(&format!("{indent}{}: {text}\n", label(c))),
            }
        } else {
            out.push_str(&format!("{indent}{}:\n", label(c)));
            write(c, depth + 1, out);
        }
        i += 1;
    }
}

fn table(rows: &[NodeRef<'_>], indent: &str, out: &mut String) {
    let named = rows.iter().any(|r| r.name().is_some());
    let mut columns: Vec<&str> = Vec::new();
    for r in rows {
        for c in r.children() {
            if !columns.contains(&c.tag()) {
                columns.push(c.tag());
            }
        }
    }
    let head =
        named.then_some("name").into_iter().chain(columns.iter().copied()).map(str::to_owned).collect();
    let line = |r: &NodeRef<'_>| {
        let values = columns.iter().map(|c| r.text_at(c).unwrap_or_default().to_owned());
        named.then(|| r.name().unwrap_or_default().to_owned()).into_iter().chain(values).collect()
    };
    print(&head, &rows.iter().map(line).collect::<Vec<_>>(), indent, out);
}

fn print(head: &Vec<String>, rows: &[Vec<String>], indent: &str, out: &mut String) {
    let cut = |s: &str| -> String {
        let s = s.trim().replace('\n', " ");
        if s.chars().count() <= WIDEST { s } else { s.chars().take(WIDEST - 1).chain(['…']).collect() }
    };
    let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|v| cut(v)).collect()).collect();
    // Columns nobody filled in only take space.
    let shown: Vec<usize> = (0..head.len()).filter(|c| rows.iter().any(|l| !l[*c].is_empty())).collect();
    let width = |c: usize| rows.iter().chain([head]).map(|l| l[c].chars().count()).max().unwrap_or(0);
    let widths: Vec<usize> = shown.iter().map(|c| width(*c)).collect();
    let line = |l: &Vec<String>| {
        let cells: Vec<String> = shown.iter().zip(&widths).map(|(c, w)| format!("{:w$}", l[*c])).collect();
        format!("{indent}{}", cells.join("  ")).trim_end().to_owned() + "\n"
    };
    let rule: usize = widths.iter().sum::<usize>() + 2 * widths.len().saturating_sub(1);
    out.push_str(&line(head));
    out.push_str(&format!("{indent}{}\n", "-".repeat(rule)));
    out.extend(rows.iter().map(line));
}

/// Keeps or drops lines like `| match` and `| except` at the console.
fn filter(text: &str, how: &str) -> String {
    let (keep, pattern) = match how.trim().split_once(' ') {
        Some(("match", p)) => (true, p),
        Some(("except", p)) => (false, p),
        _ => return text.to_owned(),
    };
    let pattern = pattern.trim().trim_matches('"');
    let literal = || RegexBuilder::new(&regex::escape(pattern)).case_insensitive(true).build();
    let Ok(r) = RegexBuilder::new(pattern).case_insensitive(true).build().or_else(|_| literal()) else {
        return text.to_owned();
    };
    text.lines().filter(|l| r.is_match(l) == keep).map(|l| format!("{l}\n")).collect()
}

/// Which words of a command are values, learned from the reference: a word is
/// one when some command there shows a blank such as `source <address>` after
/// the word before it.
struct Grammar {
    before_values: HashSet<&'static str>,
    /// Pairs in which the second word is a keyword all the same.
    keywords: HashSet<(&'static str, &'static str)>,
}

static GRAMMAR: LazyLock<Grammar> = LazyLock::new(|| {
    let mut g = Grammar { before_values: HashSet::new(), keywords: HashSet::new() };
    for c in crate::command_reference() {
        let words: Vec<&str> = c.command.split_whitespace().collect();
        for (i, w) in words.windows(2).enumerate() {
            if w[1].starts_with('<') {
                g.before_values.insert(w[0]);
            } else if i + 2 < words.len() {
                g.keywords.insert((w[0], w[1]));
            }
        }
    }
    g
});

/// The command as the API expects it.
pub(crate) fn to_xml(line: &str) -> String {
    let known = crate::command_reference().iter().find(|c| c.command == line.trim());
    if let Some(xml) = known.and_then(|k| k.xml.clone()) {
        return xml;
    }
    let mut out: Vec<String> = Vec::new();
    let mut before: Option<&str> = None;
    let mut rest = line.trim();
    while !rest.is_empty() {
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
        let (word, tail) = match quote {
            Some(q) => rest[1..].split_once(q).unwrap_or((&rest[1..], "")),
            None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
        };
        let expected = before
            .is_some_and(|b| GRAMMAR.before_values.contains(b) && !GRAMMAR.keywords.contains(&(b, word)));
        if quote.is_some() || expected {
            out.push(format!("\"{word}\""));
            before = None;
        } else {
            out.push(word.to_owned());
            before = Some(word);
        }
        rest = tail.trim_start();
    }
    cli_to_xml(&out.join(" "))
}

/// `show log system severity equal critical`: logs have their own interface,
/// which every release answers in the same way.
fn log_query(command: &str) -> Option<Result<LogQuery, String>> {
    let mut words = command.strip_prefix("show log ")?.split_whitespace();
    let kind = LogKind::parse(words.next()?)?;
    let mut filter = Vec::new();
    while let Some(field) = words.next() {
        let (how, value) = (words.next(), words.next());
        match (field, how, value) {
            ("direction", Some("equal"), Some(_)) => {}
            ("severity" | "subtype" | "action" | "eventid", Some("equal"), Some(v))
                if v.chars().all(|c| c.is_alphanumeric() || c == '-') =>
            {
                filter.push(format!("( {field} eq {v} )"));
            }
            _ => {
                return Some(Err(format!(
                    "Filtering by {field} is not possible here. Logs, under Observe, can do it."
                )));
            }
        }
    }
    Some(Ok(LogQuery { kind, filter: filter.join(" and "), limit: 100, skip: 0 }))
}

async fn logs(client: &Client, query: &LogQuery) -> Result<String, Error> {
    let found = client.logs(query).await?;
    let head: Vec<String> = query.kind.columns().iter().map(|c| (*c).to_owned()).collect();
    let line = |e: &LogEntry| head.iter().map(|c| e.get(c).unwrap_or_default().to_owned()).collect();
    let mut out = String::new();
    if !found.is_empty() {
        print(&head, &found.iter().map(line).collect::<Vec<_>>(), "", &mut out);
    }
    Ok(out)
}

/// Runs a command as typed at the console, a filter after `|` included.
pub async fn run_command(client: &Client, line: &str) -> Output {
    let (command, how) = line.split_once(" | ").map_or((line, None), |(c, f)| (c.trim(), Some(f)));
    let mut out = Output { command: line.to_owned(), text: String::new(), error: None, console: false };
    let known = crate::command_reference().iter().find(|c| c.command == command.trim());
    let word = command.split_whitespace().next().unwrap_or_default();
    let only_there = [
        "debug",
        "less",
        "tail",
        "grep",
        "view-pcap",
        "ping",
        "traceroute",
        "ssh",
        "scp",
        "tftp",
        "configure",
    ];
    if known.is_some_and(|k| k.console) || only_there.contains(&word) {
        out.console = true;
        out.error = Some("This command exists only at the console.".into());
        return out;
    }
    let answer = match log_query(command) {
        Some(Ok(q)) => logs(client, &q).await,
        Some(Err(why)) => {
            out.error = Some(why);
            return out;
        }
        None => client.op(&to_xml(command)).await.map(|r| render(r.result())),
    };
    match answer {
        Ok(text) => out.text = how.map_or(text.clone(), |f| filter(&text, f)),
        Err(Error::ReadOnly) => {
            out.error = Some("This command changes something, and the connection is read-only.".into());
        }
        Err(e) => out.error = Some(e.to_string()),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use vertex_xml::Doc;

    #[test]
    fn lists_become_tables() {
        let doc = Doc::parse(
            b"<result><total>2</total><entries><entry><ip>10.0.0.1</ip><mac>02:00</mac><port/></entry><entry><ip>10.0.0.20</ip><mac/><port/></entry></entries><note>line one\nline two</note></result>",
        )
        .unwrap();
        let text = render(doc.root());
        assert_eq!(
            text,
            "total: 2\nentries:\n  ip         mac\n  ----------------\n  10.0.0.1   02:00\n  10.0.0.20\nnote:\nline one\nline two\n"
        );
        assert_eq!(filter(&text, "match 10\\.0"), "  10.0.0.1   02:00\n  10.0.0.20\n");
        assert_eq!(
            filter(&text, "except 10"),
            "total: 2\nentries:\n  ip         mac\n  ----------------\nnote:\nline one\nline two\n"
        );
        assert_eq!(filter("a(b\nc\n", "match a(b"), "a(b\n");
    }

    #[test]
    fn values_are_told_from_keywords() {
        for (line, xml) in [
            (
                "show session all filter application web-browsing",
                "<show><session><all><filter><application>web-browsing</application></filter></all></session></show>",
            ),
            (
                "test routing fib-lookup virtual-router main ip 10.1.1.1",
                "<test><routing><fib-lookup><virtual-router>main</virtual-router><ip>10.1.1.1</ip></fib-lookup></routing></test>",
            ),
            ("show system info", "<show><system><info></info></system></show>"),
        ] {
            assert_eq!(to_xml(line), xml, "{line}");
        }
        assert_eq!(
            log_query("show log system severity equal critical direction equal backward")
                .unwrap()
                .unwrap()
                .filter,
            "( severity eq critical )"
        );
        assert!(
            log_query("show log traffic rule equal x").unwrap().is_err() && log_query("show clock").is_none()
        );
    }
}
