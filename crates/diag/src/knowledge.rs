//! Reference data: commands, counters, releases and known failures.

use crate::Grade;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use ts_rs::TS;
use vertex_panos::cli_to_xml;
use vertex_signal::Signature;

fn rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    let lines = text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
    lines.map(|l| l.split('|').map(str::trim).collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommandInfo {
    pub area: String,
    pub command: String,
    pub text: String,
    /// The command as the API expects it. Empty when it has blanks to fill in.
    pub xml: Option<String>,
    /// Exists only at the console.
    pub console: bool,
    /// Changes something on the device.
    pub changes: bool,
}

pub fn command_reference() -> &'static [CommandInfo] {
    static ALL: LazyLock<Vec<CommandInfo>> = LazyLock::new(|| {
        let read = |r: Vec<&str>| {
            let (console, line) = r.get(1)?.strip_prefix("! ").map_or((false, r[1]), |l| (true, l));
            let (changes, line) = line.strip_prefix("* ").map_or((false, line), |l| (true, l));
            let complete = !console && !line.contains('<');
            let given = r.get(3).map(|x| (*x).to_owned());
            Some(CommandInfo {
                area: r[0].to_owned(),
                command: line.to_owned(),
                text: r.get(2).copied().unwrap_or_default().to_owned(),
                xml: given.or_else(|| complete.then(|| cli_to_xml(line))),
                console,
                changes,
            })
        };
        rows(include_str!("../data/commands.txt")).filter_map(read).collect()
    });
    &ALL
}

/// What a counter means and what to do when it moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CounterInfo {
    pub name: String,
    pub meaning: String,
    pub advice: String,
}

pub fn counters() -> &'static [CounterInfo] {
    static ALL: LazyLock<Vec<CounterInfo>> = LazyLock::new(|| {
        let read = |r: Vec<&str>| match r.as_slice() {
            [name, meaning, advice] => Some(CounterInfo {
                name: (*name).to_owned(),
                meaning: (*meaning).to_owned(),
                advice: (*advice).to_owned(),
            }),
            _ => None,
        };
        rows(include_str!("../data/counters.txt")).filter_map(read).collect()
    });
    &ALL
}

pub fn counter(name: &str) -> Option<&'static CounterInfo> {
    counters().iter().find(|c| c.name == name)
}

/// How long a PAN-OS release is maintained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub release: String,
    pub published: String,
    pub standard_until: String,
    pub extended_until: Option<String>,
}

impl Release {
    fn all() -> &'static [Self] {
        static ALL: LazyLock<Vec<Release>> = LazyLock::new(|| {
            let read = |r: Vec<&str>| match r.as_slice() {
                [release, published, standard, extended] => Some(Release {
                    release: (*release).to_owned(),
                    published: (*published).to_owned(),
                    standard_until: (*standard).to_owned(),
                    extended_until: Some(*extended).filter(|e| !e.is_empty()).map(str::to_owned),
                }),
                _ => None,
            };
            rows(include_str!("../data/releases.txt")).filter_map(read).collect()
        });
        &ALL
    }

    /// The last day on which corrections are published.
    pub fn last_day(&self) -> Option<Date> {
        self.extended_until.as_deref().unwrap_or(&self.standard_until).parse().ok()
    }

    pub fn grade(&self, today: Date) -> Grade {
        let Some(last) = self.last_day() else { return Grade::Unknown };
        let left = today.until(last).map_or(0, |s| s.get_days());
        match left {
            ..=0 => Grade::Bad,
            1..=180 => Grade::Attention,
            _ => Grade::Good,
        }
    }
}

/// The release a version such as `11.1.6-h3` belongs to.
pub fn release(version: &str) -> Option<&'static Release> {
    let mut parts = version.split('.');
    let name = format!("{}.{}", parts.next()?, parts.next()?);
    Release::all().iter().find(|r| r.release == name)
}

/// Failures that can be recognised in the measurements of a device.
pub fn signatures() -> &'static [Signature] {
    static ALL: LazyLock<Vec<Signature>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../data/signatures.json")).unwrap_or_default());
    &ALL
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reference_data_is_complete() {
        let commands = command_reference();
        assert!(commands.len() > 180);
        let mut seen = BTreeSet::new();
        for c in commands {
            assert!(seen.insert(&c.command), "twice: {}", c.command);
            assert!(!c.text.is_empty() && !c.area.is_empty(), "{}", c.command);
            if let Some(xml) = &c.xml {
                let reads = vertex_panos::is_read_only(xml);
                // Anything the guard would stop has to be marked as a change.
                assert_eq!(reads, !c.changes, "{}: {xml}", c.command);
            }
        }
        assert!(counters().len() > 40);
        assert!(counter("flow_fwd_l3_noroute").is_some_and(|c| c.meaning.contains("route")));
        assert!(!signatures().is_empty());
    }

    #[test]
    fn knows_when_releases_end() {
        let day = |s: &str| s.parse::<Date>().unwrap();
        let r = release("10.2.9-h1").unwrap();
        assert_eq!(r.last_day(), Some(day("2027-03-31")));
        assert_eq!(r.grade(day("2026-01-01")), Grade::Good);
        assert_eq!(r.grade(day("2026-12-22")), Grade::Attention);
        assert_eq!(r.grade(day("2027-04-01")), Grade::Bad);
        assert_eq!(release("9.1.0").unwrap().grade(day("2026-12-22")), Grade::Bad);
        assert!(release("99.9.9").is_none() && release("").is_none());
    }
}
