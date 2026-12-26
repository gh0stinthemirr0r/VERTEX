//! Reports: any result as a file for somebody who has no VERTEX.

use super::audit::{Accepted, AuditResult};
use super::change::{Cleanup, CleanupRequest, CompareRequest, Compared, Edit};
use super::device::{CompareFacts, ComparedFacts, DeviceCheck};
use super::guards::{GuardCheck, GuardResult, GuardState};
use super::policy::{AskPolicy, Names, ReachQuestion, RulePage, RuleRow, Verdict};
use super::trace::{PathRequest, TraceRequest};
use super::{FileOut, moment, second};
use crate::app::Call;
use crate::fault::{Fault, Result};
use crate::models::On;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use ts_rs::TS;
use vertex_diag::Grade;
use vertex_engine::audit::{CheckInfo, CheckState, Finding, Severity};
use vertex_engine::{
    Answer, CleanupReason, EffectChange, Extent, Outcome, Question, Region, Stage, StepStatus, Trace,
};
use vertex_estate::{Action, ScopeId};
use vertex_net::{grouped, plural};
use vertex_report::{Bar, Block, Cell, Column, Document, Format, Kind, Table, Tile, Tone};
use vertex_store::{Snapshot, now};
use vertex_tools::syslog::{SyslogMessage, SyslogStatus};

/// What to write about.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(rename = "ReportSubject")]
pub enum Subject {
    Audit {
        on: On,
        /// Every place of the configuration, not just the one that is open.
        everywhere: bool,
    },
    Rules {
        on: On,
        everywhere: bool,
        filter: Option<String>,
    },
    Exposure {
        on: On,
        everywhere: bool,
    },
    /// Which rule decides which part of some traffic.
    Ask {
        request: AskPolicy,
    },
    /// Everything one address can reach.
    Reachable {
        request: ReachQuestion,
    },
    Cleanup {
        request: CleanupRequest,
    },
    /// Whether the guardrails hold, with the proof's extent.
    Guards {
        request: GuardCheck,
    },
    Comparison {
        request: CompareRequest,
    },
    Trace {
        request: TraceRequest,
    },
    Path {
        request: PathRequest,
    },
    /// Health and inventory of devices, asked now.
    Fleet {
        sources: Vec<String>,
    },
    /// A device before and after something.
    Facts {
        request: CompareFacts,
    },
    Case {
        id: String,
    },
    /// Messages that have arrived here and fit, the newest first.
    Syslog {
        search: String,
        kind: String,
    },
    /// Anything a window shows, put together there.
    Given {
        document: Document,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ReportRequest {
    pub what: Subject,
    pub format: Format,
    /// Sent back to the window if absent.
    #[serde(default)]
    pub path: Option<String>,
    /// At the foot of every page, such as how confidential it is.
    #[serde(default)]
    pub note: Option<String>,
}

pub async fn write(call: &Call, q: ReportRequest) -> Result<FileOut> {
    // Somebody works on these with filters and formulas, so they get one long
    // list, and nothing in it is shortened.
    let data = matches!(q.format, Format::Xlsx | Format::Csv | Format::Json);
    let mut d = document(call, q.what, data).await?;
    if d.made.is_empty() {
        d.made = format!("Made {} with VERTEX {}", moment(now()), env!("CARGO_PKG_VERSION"));
    }
    if let Some(note) = q.note.filter(|n| !n.trim().is_empty()) {
        d.note = note;
    }
    let slug: String =
        d.title.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let slug = slug.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let day = jiff::ZonedDateTime::now().strftime("%Y-%m-%d");
    let mark = if d.simulated { "-lab" } else { "" };
    let name = format!("{slug}{mark}-{day}.{}", q.format.extension());
    call.work(move || FileOut::give(name, &d.write(q.format)?, q.path.as_deref())).await
}

/// Puts a report together without writing it, for a preview.
pub async fn preview(call: &Call, what: Subject) -> Result<Document> {
    document(call, what, false).await
}

async fn document(call: &Call, what: Subject, data: bool) -> Result<Document> {
    let sources = match &what {
        Subject::Audit { on, .. } | Subject::Rules { on, .. } | Subject::Exposure { on, .. } => {
            vec![on.source.clone()]
        }
        Subject::Ask { request } => vec![request.on.source.clone()],
        Subject::Reachable { request } => vec![request.on.source.clone()],
        Subject::Cleanup { request } => vec![request.on.source.clone()],
        Subject::Guards { request } => vec![request.on.source.clone()],
        Subject::Trace { request } => vec![request.on.source.clone()],
        Subject::Path { request } => vec![request.on.source.clone()],
        Subject::Comparison { request } => {
            vec![request.before.source.clone(), request.after.source.clone()]
        }
        Subject::Fleet { sources } => sources.clone(),
        // These know it themselves, and nothing in the lab sends messages here.
        Subject::Facts { .. } | Subject::Case { .. } | Subject::Given { .. } | Subject::Syslog { .. } => {
            Vec::new()
        }
    };
    let simulated = from_lab(call, &sources);
    let mut d = put_together(call, what, data).await?;
    d.simulated |= simulated;
    Ok(d)
}

/// Whether nothing of this comes from a real device. Where both are in one
/// report, the names tell them apart.
fn from_lab(call: &Call, sources: &[String]) -> bool {
    !sources.is_empty() && sources.iter().all(|s| call.source(s).is_ok_and(|s| s.lab))
}

async fn put_together(call: &Call, what: Subject, data: bool) -> Result<Document> {
    let extent = if data { Extent::WHOLE } else { Extent::SCREEN };
    Ok(match what {
        Subject::Given { document } => document,
        Subject::Audit { on, everywhere } => {
            let m = from(call, &call.app.model(&on).await?.snapshot);
            audit(&super::audit::each(call, on, everywhere, data).await?, &m, data)
        }
        Subject::Rules { on, everywhere, filter } => {
            let m = from(call, &call.app.model(&on).await?.snapshot);
            let mut found = Vec::new();
            for (place, on) in super::change::each_place(call, &on, everywhere).await? {
                found.push((place, super::policy::all_rules(call, on, filter.clone(), data).await?));
            }
            rules(&found, filter.as_deref(), &m, data)
        }
        Subject::Exposure { on, everywhere } => {
            let m = from(call, &call.app.model(&on).await?.snapshot);
            let mut found = Vec::new();
            for (place, on) in super::change::each_place(call, &on, everywhere).await? {
                found.push((place, super::policy::exposure_with(call, on, extent).await?));
            }
            exposure(&found, &m, data)
        }
        Subject::Ask { request } => {
            let model = call.app.model(&request.on).await?;
            let (place, _) = super::change::place(&model, request.on.target.as_ref())?;
            let mut d =
                Document::new("Who reaches what", format!("{place} — {}", from(call, &model.snapshot)));
            d.blocks.push(asked(&request.question));
            let a = super::policy::ask_with(call, request, extent).await?;
            d.blocks.push(verdict(&a));
            answered(&mut d, &a, data);
            d
        }
        Subject::Reachable { request } => {
            let model = call.app.model(&request.on).await?;
            let (place, _) = super::change::place(&model, request.on.target.as_ref())?;
            let title = format!("What {} may reach", request.host);
            let mut d = Document::new(title, format!("{place} — {}", from(call, &model.snapshot)));
            answered(&mut d, &super::policy::reachable_with(call, request, extent).await?, data);
            d
        }
        Subject::Cleanup { request } => {
            let m = from(call, &call.app.model(&request.on).await?.snapshot);
            cleanup(&super::change::cleanup(call, request).await?, &m)
        }
        Subject::Guards { request } => {
            let m = from(call, &call.app.model(&request.on).await?.snapshot);
            let request = GuardCheck { whole: Some(data), ..request };
            guards(&super::guards::check(call, request).await?, &m, data)
        }
        Subject::Comparison { request } => {
            let mut c = super::change::compare_with(call, request, data).await?;
            c.before_name = call.label_of(&c.before.source);
            c.after_name = call.label_of(&c.after.source);
            comparison(&c, data)
        }
        Subject::Trace { request } => {
            let m = from(call, &call.app.model(&request.on).await?.snapshot);
            let t = super::trace::packet(call, request).await?;
            let mut d = Document::new("Trace", m);
            if data {
                d.table(with_outcome(&t.trace), "");
                missed(&mut d, near_misses(&t.trace));
                return Ok(d);
            }
            d.text(format!("{}.", t.trace.packet));
            follow(&mut d, &t.trace);
            d
        }
        Subject::Path { request } => {
            let m = from(call, &call.app.model(&request.on).await?.snapshot);
            let packet = request.packet.to_string();
            let p = super::trace::path(call, request).await?;
            let mut d = Document::new("Path", m);
            if data {
                let of = |make: fn(&Trace) -> Table| {
                    together("Device", p.hops.iter().map(|h| (h.device.clone(), make(&h.trace))).collect())
                };
                let mut steps = of(with_outcome);
                steps.title = "Steps".into();
                let (name, tone) = outcome(p.outcome);
                let whole: [Cell; 5] = [
                    "".into(),
                    "The whole way".into(),
                    Cell::toned(name, tone),
                    p.ending.as_str().into(),
                    "".into(),
                ];
                steps.rows.push(whole.into());
                d.table(steps, "");
                missed(&mut d, of(near_misses));
                return Ok(d);
            }
            d.text(format!("{packet}."));
            d.blocks.push(callout(p.outcome, &p.ending));
            for h in &p.hops {
                d.heading(1, h.device.clone());
                follow(&mut d, &h.trace);
            }
            d
        }
        Subject::Fleet { sources } => {
            let mut all = super::device::check_fleet(call, sources).await?;
            for c in &mut all {
                c.name = call.label_of(&c.source);
            }
            fleet(&all)
        }
        Subject::Facts { request } => {
            let c = super::device::compare_kept(call, request).await?;
            let mut d = facts(&c);
            d.simulated = from_lab(call, &[c.before.source, c.after.source]);
            d
        }
        Subject::Case { id } => case(&super::cases::get(call, id).await?, data),
        Subject::Syslog { search, kind } => {
            let nothing = || Fault::input("Nothing is received here at the moment");
            let (found, status) = {
                let slot = call.desk.syslog.lock().await;
                let l = slot.as_ref().ok_or_else(nothing)?;
                (l.messages(&search, &kind, usize::MAX), l.status())
            };
            let mut d = call.work(move || Ok(messages(&found, &status, data))).await?;
            let narrowed =
                [(kind, "kind"), (search, "with")].into_iter().filter(|(what, _)| !what.is_empty());
            d.subtitle.extend(narrowed.map(|(what, how)| format!(", {how} ‘{what}’")));
            d
        }
    })
}

/// One long list out of the same table of several places, for filters. Every
/// row says where it belongs.
fn together(what: &str, tables: Vec<(String, Table)>) -> Table {
    let mut out = Table::default();
    for (at, t) in tables {
        if out.columns.is_empty() {
            out.columns.push(Column { name: what.into(), kind: Kind::Text });
            out.columns.extend(t.columns);
        }
        out.rows.extend(t.rows.into_iter().map(|mut r| {
            r.insert(0, at.as_str().into());
            r
        }));
    }
    out
}

/// Where a report comes from, in words.
fn from(call: &Call, s: &Snapshot) -> String {
    format!("{}, configuration read {}", call.label_of(&s.source), moment(s.taken_at))
}

#[allow(clippy::needless_pass_by_value, reason = "numbers and texts read better without a reference")]
fn tile(label: &str, value: impl std::fmt::Display, note: &str, tone: Tone) -> Tile {
    Tile { label: label.into(), value: value.to_string(), note: note.into(), tone }
}

fn alarming(n: usize, tone: Tone) -> Tone {
    if n > 0 { tone } else { Tone::Good }
}

pub(crate) fn score_tone(score: Option<u8>) -> Tone {
    match score {
        None => Tone::Plain,
        Some(90..) => Tone::Good,
        Some(70..) => Tone::Note,
        Some(50..) => Tone::Warning,
        Some(_) => Tone::Bad,
    }
}

fn severity(s: Severity) -> (&'static str, Tone) {
    match s {
        Severity::Critical => ("Critical", Tone::Bad),
        Severity::High => ("High", Tone::Bad),
        Severity::Medium => ("Medium", Tone::Warning),
        Severity::Low => ("Low", Tone::Note),
        Severity::Info => ("Info", Tone::Plain),
    }
}

/// A word such as `managementPlane` as people write it.
fn words(id: &str) -> String {
    let mut out = String::new();
    for c in id.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else if out.is_empty() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn tag(v: &impl Serialize) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(words)).unwrap_or_default()
}

/// What a report of several places says about where it looked.
const EVERYWHERE: &str = "every place";

/// A check in all places that were looked at, with each finding once.
struct Checked<'a> {
    check: &'a CheckInfo,
    /// Finding, what it is about, and the places it was found in.
    findings: Vec<(&'a Finding, &'a str, Vec<&'a str>)>,
    places: Vec<(&'a str, &'a CheckState)>,
    /// Firewalls it could not be answered for.
    unknown: BTreeSet<&'a str>,
    /// What else it leaves out, by place.
    notes: Vec<(&'a str, &'a str)>,
}

/// What a finding is about, where the firewall is told next to it.
fn without_firewall<'a>(f: &Finding, subject: &'a str) -> &'a str {
    f.firewall().and_then(|x| subject.strip_suffix(x)?.strip_suffix(" on ")).unwrap_or(subject)
}

impl Checked<'_> {
    fn state(&self) -> Cell {
        let failed: Vec<&str> =
            self.places.iter().filter(|(_, s)| *s == &CheckState::Failed).map(|(p, _)| *p).collect();
        let tone = severity(self.check.severity).1;
        let but = match self.unknown.len() {
            0 if self.notes.is_empty() => String::new(),
            0 => ", as far as it is known".to_owned(),
            n => format!(", not known for {}", plural(n, "firewall", "firewalls")),
        };
        if !failed.is_empty() {
            if failed.len() == self.places.len() {
                return Cell::toned(format!("Failed{but}"), tone);
            }
            return Cell::toned(format!("Failed in {}{but}", failed.join(", ")), tone);
        }
        let mut skipped = self.places.iter().map(|(_, s)| match s {
            CheckState::Skipped { reason } => Some(reason),
            _ => None,
        });
        match skipped.by_ref().collect::<Option<Vec<_>>>().as_deref() {
            Some([reason, ..]) => Cell::toned(format!("Not checked: {reason}"), Tone::Plain),
            _ => Cell::toned(format!("Passed{but}"), if but.is_empty() { Tone::Good } else { Tone::Plain }),
        }
    }
}

/// Puts the results of several places together. A rule of a parent group is
/// part of the policy of every group below, and is found there each time.
fn gather(all: &[AuditResult]) -> Vec<Checked<'_>> {
    let Some(first) = all.first() else { return Vec::new() };
    let one = |i: usize| {
        let mut out = Checked {
            check: &first.report.checks[i].check,
            findings: Vec::new(),
            places: Vec::new(),
            unknown: BTreeSet::new(),
            notes: Vec::new(),
        };
        let mut known: FxHashMap<(&str, &str, Severity), usize> = FxHashMap::default();
        for r in all {
            let (c, place) = (&r.report.checks[i], r.target.as_str());
            out.places.push((place, &c.state));
            out.unknown.extend(c.unknown.iter().map(String::as_str));
            out.notes.extend(c.note.iter().map(|n| (place, n.as_str())));
            for (f, subject) in c.findings.iter().zip(&r.subjects[i]) {
                let n = *known.entry((subject, &f.detail, f.severity)).or_insert(out.findings.len());
                match out.findings.get_mut(n) {
                    Some(known) => known.2.push(place),
                    None => out.findings.push((f, subject, vec![place])),
                }
            }
        }
        out
    };
    (0..first.report.checks.len()).map(one).collect()
}

/// Findings with where they are and whom they concern: places, or firewalls.
/// What is the same on several firewalls is told once.
fn for_people<'a>(
    found: &[(&'a Finding, &'a str, Vec<&'a str>)],
) -> Vec<(&'a Finding, &'a str, Vec<&'a str>)> {
    let mut out: Vec<(&Finding, &str, Vec<&str>)> = Vec::new();
    let mut known: FxHashMap<(&str, &str, Severity), usize> = FxHashMap::default();
    for (f, subject, places) in found {
        let at = without_firewall(f, subject);
        let Some(name) = f.firewall() else {
            out.push((f, at, places.clone()));
            continue;
        };
        let n = *known.entry((at, &f.detail, f.severity)).or_insert(out.len());
        match out.get_mut(n) {
            Some(same) => same.2.push(name),
            None => out.push((f, at, vec![name])),
        }
    }
    out
}

fn audit(all: &[AuditResult], s: &str, data: bool) -> Document {
    let checks = gather(all);
    let several = all.len() > 1;
    let place = if several { EVERYWHERE } else { all.first().map_or("", |r| r.target.as_str()) };
    let mut d = Document::new("Policy audit", looked_at(place, s));
    let count = |s: Severity| checks.iter().flat_map(|c| &c.findings).filter(|f| f.0.severity == s).count();
    let (critical, high, medium) =
        (count(Severity::Critical), count(Severity::High), count(Severity::Medium));
    let accepted: BTreeMap<(&str, &str), &Accepted> = all
        .iter()
        .flat_map(|r| &r.accepted)
        .map(|a| ((a.check_title.as_str(), a.exception.subject.as_str()), a))
        .collect();
    let worst = all.iter().min_by_key(|r| r.report.score.unwrap_or(u8::MAX));
    let score = worst.and_then(|r| r.report.score);
    let shown = score.map_or_else(|| "–".to_owned(), |s| s.to_string());
    let mut tiles = vec![match worst {
        Some(r) if several => {
            tile("Lowest score", shown, &format!("of 100, in {}", r.target), score_tone(score))
        }
        _ => tile("Score", shown, "of 100", score_tone(score)),
    }];
    tiles.extend([
        tile("Critical", critical, "findings", alarming(critical, Tone::Bad)),
        tile("High", high, "findings", alarming(high, Tone::Bad)),
        tile("Medium", medium, "findings", alarming(medium, Tone::Warning)),
        tile("Accepted", accepted.len(), "exceptions", Tone::Plain),
    ]);
    d.blocks.push(Block::Tiles { tiles });
    if several {
        let mut t =
            Table::new("Places", &["Place", "#Score", "#Critical", "#High", "#Medium", "#Low", "#Info"]);
        for r in all {
            let count = |s: Severity| {
                let n = r.report.checks.iter().flat_map(|c| &c.findings).filter(|f| f.severity == s).count();
                let tone = if n > 0 && s >= Severity::Medium { severity(s).1 } else { Tone::Plain };
                Cell::toned(n.to_string(), tone)
            };
            let score = r.report.score;
            t.row([
                r.target.as_str().into(),
                Cell::toned(score.map_or_else(|| "–".to_owned(), |s| s.to_string()), score_tone(score)),
                count(Severity::Critical),
                count(Severity::High),
                count(Severity::Medium),
                count(Severity::Low),
                count(Severity::Info),
            ]);
        }
        d.table(t, "");
    } else if let Some(r) = all.first() {
        let bars = r.report.areas.iter().filter_map(|a| {
            let score = a.score?;
            let tone = score_tone(a.score);
            let text = format!("{score} — {} passed, {} failed", a.passed, a.failed);
            Some(Bar { label: tag(&a.area), value: f64::from(score), text, tone })
        });
        d.blocks.push(Block::Bars { title: "Score by area".into(), bars: bars.collect(), most: Some(100.0) });
    }

    d.heading(1, "Findings");
    let mut failed: Vec<&Checked<'_>> = checks.iter().filter(|c| !c.findings.is_empty()).collect();
    failed.sort_by_key(|c| std::cmp::Reverse(c.check.severity));
    let pushed = |c: &Checked<'_>| c.findings.iter().any(|f| f.0.pushed);
    let origin = |f: &Finding| if f.pushed { "Panorama" } else { "This firewall" };
    if failed.is_empty() {
        let passed = |c: &Checked<'_>| c.places.iter().all(|(_, s)| *s == &CheckState::Passed);
        let sure = checks.iter().all(|c| passed(c) && c.unknown.is_empty() && c.notes.is_empty());
        let some = "No check found anything. Not everything could be checked, as the list below shows.";
        d.text(if sure { "Every check passed." } else { some });
    } else if failed.iter().any(|c| pushed(c)) {
        d.text("What this firewall has from Panorama can only be changed there.");
    }
    let refs = |c: &CheckInfo| {
        let all: Vec<String> =
            c.references.iter().map(|x| format!("{} {}", x.framework, x.control)).collect();
        all.join(", ")
    };
    let part_of = |places: &[&str]| {
        if places.len() == all.len() { EVERYWHERE.to_owned() } else { places.join(", ") }
    };
    if data {
        let mut columns = vec!["Severity", "Check", "Area", "`Where", "Detail", "What to do", "References"];
        let firewalls = failed.iter().flat_map(|c| &c.findings).any(|f| f.0.firewall().is_some());
        if several {
            columns.insert(4, "Part of the policy of");
        }
        if firewalls {
            columns.insert(4, "Firewall");
        }
        let origins = failed.iter().any(|c| pushed(c));
        if origins {
            columns.insert(4, "Comes from");
        }
        let mut t = Table::new("Findings", &columns);
        for c in &failed {
            for (f, subject, places) in &c.findings {
                let (name, tone) = severity(f.severity);
                let mut cells = vec![
                    Cell::toned(name, tone),
                    c.check.title.as_str().into(),
                    tag(&c.check.area).into(),
                    without_firewall(f, subject).into(),
                    f.detail.as_str().into(),
                    c.check.fix.as_str().into(),
                    refs(c.check).into(),
                ];
                if several {
                    cells.insert(4, part_of(places).into());
                }
                if firewalls {
                    cells.insert(4, f.firewall().unwrap_or_default().into());
                }
                if origins {
                    cells.insert(4, origin(f).into());
                }
                t.rows.push(cells);
            }
        }
        if !t.rows.is_empty() {
            d.table(t, "");
        }
        failed.clear();
    }
    for c in failed {
        d.heading(2, c.check.title.clone());
        let refs = refs(c.check);
        let mut facts = vec![
            ("Severity".to_owned(), severity(c.check.severity).0.to_owned()),
            ("Why it matters".to_owned(), c.check.why.clone()),
            ("What to do".to_owned(), c.check.fix.clone()),
        ];
        if !refs.is_empty() {
            facts.push(("References".to_owned(), refs));
        }
        d.blocks.push(Block::Facts { items: facts });
        let mut columns = vec!["Severity", "`Where", "Detail"];
        let firewalls = c.findings.iter().any(|f| f.0.firewall().is_some());
        if firewalls {
            columns.push("Firewalls");
        } else if several {
            columns.push("Part of the policy of");
        }
        if pushed(c) {
            columns.push("Comes from");
        }
        let mut t = Table::new(c.check.title.clone(), &columns);
        for (f, at, of) in for_people(&c.findings) {
            let (name, tone) = severity(f.severity);
            let mut cells = vec![Cell::toned(name, tone), at.into(), f.detail.as_str().into()];
            if firewalls {
                cells.push(of.join(", ").into());
            } else if several {
                cells.push(part_of(&of).into());
            }
            if pushed(c) {
                cells.push(origin(f).into());
            }
            t.rows.push(cells);
        }
        d.table(t, "");
        if !c.unknown.is_empty() {
            let of: Vec<&str> = c.unknown.iter().copied().collect();
            d.text(format!("No template sets this for {}. They may have it themselves.", of.join(", ")));
        }
        for (place, note) in &c.notes {
            d.text(if several { format!("{place}: {note}") } else { (*note).to_owned() });
        }
    }
    if !accepted.is_empty() {
        d.heading(1, "Accepted exceptions");
        let mut t = Table::new("Accepted exceptions", &["Check", "`Where", "Reason", "By", "Until"]);
        for a in accepted.values() {
            let x = &a.exception;
            t.row([
                a.check_title.as_str().into(),
                x.subject.as_str().into(),
                x.reason.as_str().into(),
                x.by.as_str().into(),
                x.until.clone().unwrap_or_else(|| "further notice".into()).into(),
            ]);
        }
        d.table(t, "");
    }
    d.heading(1, "All checks");
    let mut t = Table::new("All checks", &["Check", "Area", "Result", "#Findings"]);
    for c in &checks {
        t.row([
            c.check.title.as_str().into(),
            tag(&c.check.area).into(),
            c.state(),
            c.findings.len().to_string().into(),
        ]);
    }
    d.table(t, "");
    // Those with findings have said it next to them.
    for c in checks.iter().filter(|c| data || c.findings.is_empty()) {
        for (place, note) in &c.notes {
            let at = if several { format!(" in {place}") } else { String::new() };
            d.text(format!("{}{at}: {note}", c.check.title));
        }
    }
    d
}

fn list(n: &Names, not: bool) -> String {
    let more = n.count as usize - n.first.len().min(n.count as usize);
    let mut out = n.first.join(", ");
    if more > 0 {
        out.push_str(&format!(" and {} more", grouped(more as u64)));
    }
    if not { format!("not {out}") } else { out }
}

fn action(a: Action) -> Cell {
    let tone = if a.is_allow() { Tone::Good } else { Tone::Bad };
    Cell::toned(a.as_str(), tone)
}

fn rules(found: &[(String, RulePage)], filter: Option<&str>, s: &str, data: bool) -> Document {
    let mut d = Document::new("Security rules", under(found, s));
    let filter = filter.map(str::trim).filter(|f| !f.is_empty());
    if let Some(f) = filter {
        d.text(format!("Rules matching: {f}"));
    }
    let uncounted: BTreeSet<&str> =
        found.iter().flat_map(|(_, p)| &p.uncounted).map(String::as_str).collect();
    if !uncounted.is_empty() {
        let (tone, title) = (Tone::Warning, "Matches were not counted everywhere".to_owned());
        let names: Vec<&str> = uncounted.into_iter().collect();
        let text = format!(
            "Not counted: {}. A rule without a number of hits may be in use there.",
            names.join(", ")
        );
        d.blocks.push(Block::Callout { tone, title, text });
    }
    let several = found.len() > 1;
    let without: Vec<&str> =
        found.iter().filter(|(_, r)| r.rows.is_empty()).map(|(p, _)| p.as_str()).collect();
    let separate = if data && several { &[] } else { found };
    // When it matched last is what this filter asks for.
    let last = filter.is_some_and(|f| f.contains("idle"));
    if separate.len() < found.len() && without.len() < found.len() {
        let each = found.iter().map(|(p, r)| (p.clone(), rule_table("", &r.rows, data, last)));
        let mut all = together("Place", each.collect());
        all.title = "Security rules".into();
        d.table(all, "");
    }
    for (place, page) in separate.iter().filter(|(_, r)| !r.rows.is_empty()) {
        if several {
            d.heading(1, place.clone());
        }
        d.table(rule_table(if several { place } else { "Security rules" }, &page.rows, data, last), "");
    }
    if without.len() == found.len() {
        d.text(if filter.is_some() { "No rule matches." } else { "There are no rules." });
    } else if !without.is_empty() {
        d.text(format!("No rule matches in {}.", without.join(", ")));
    }
    d
}

/// The line under the title: where was looked, and in which configuration.
fn looked_at(place: &str, s: &str) -> String {
    let place = if place == EVERYWHERE { "Every place" } else { place };
    format!("{place} — {s}")
}

fn under<T>(found: &[(String, T)], s: &str) -> String {
    match found {
        [(place, _)] => looked_at(place, s),
        _ => looked_at(EVERYWHERE, s),
    }
}

/// Rules as a table, for those who read it without what fills no page.
fn rule_table(title: &str, rows: &[RuleRow], data: bool, last: bool) -> Table {
    let mut t = Table::new(
        title,
        &[
            "#No.",
            "Name",
            "Written in",
            "Part",
            "State",
            "From",
            "To",
            "`Source",
            "`Destination",
            "Users",
            "Applications",
            "Services",
            "URL categories",
            "Only if",
            "Action",
            "Inspection",
            "Log",
            "Log forwarding",
            "Finding",
            "#Hits",
            "Last hit",
            "Tags",
            "Description",
        ],
    );
    for r in rows {
        let log = match (r.log_start, r.log_end) {
            (false, false) => "none",
            (true, false) => "at the start",
            (false, true) => "at the end",
            (true, true) => "at the start and the end",
        };
        // That a rule is needed is no finding.
        let verdict = r.verdict.filter(|v| *v != Verdict::Needed).map(|v| tag(&v)).unwrap_or_default();
        t.row([
            (r.position + 1).to_string().into(),
            r.name.as_str().into(),
            r.scope.as_str().into(),
            tag(&r.section).into(),
            if r.disabled { "Disabled" } else { "On" }.into(),
            list(&r.from, false).into(),
            list(&r.to, false).into(),
            list(&r.source, r.negate_source).into(),
            list(&r.destination, r.negate_destination).into(),
            list(&r.users, false).into(),
            list(&r.applications, false).into(),
            list(&r.services, false).into(),
            list(&r.categories, false).into(),
            r.only_if.join(" and ").into(),
            action(r.action),
            r.inspection.join(", ").into(),
            log.into(),
            r.log_forwarding.as_deref().unwrap_or_default().into(),
            verdict.into(),
            r.hits.map(|h| format!("{h}")).unwrap_or_default().into(),
            r.last_hit.map(|s| moment(s * 1000)).unwrap_or_default().into(),
            r.tags.join(", ").into(),
            r.description.as_deref().unwrap_or_default().into(),
        ]);
    }
    if !data {
        for name in ["Part", "Log", "Log forwarding", "Tags", "Description"] {
            t.leave_out(name);
        }
        if !last {
            t.leave_out("Last hit");
        }
        // A rule that has them would seem to say more than it does.
        t.leave_out_idle("URL categories");
        t.leave_out_idle("Only if");
    }
    t
}

/// Says that something is missing, which nobody would notice otherwise.
fn missing(why: impl Into<String>) -> Block {
    let title = "Not everything is listed".into();
    Block::Callout { tone: Tone::Warning, title, text: why.into() }
}

/// What a question asks about.
fn asked(q: &Question) -> Block {
    let any = |l: &[String]| if l.is_empty() { "any".to_owned() } else { l.join(", ") };
    let side = |zones: &[String], addresses: &[String], except: &[String]| {
        let mut out = match (zones, addresses) {
            ([], []) => "anywhere".to_owned(),
            ([], _) => addresses.join(", "),
            (_, []) => format!("zone {}", zones.join(", ")),
            _ => format!("{} in zone {}", addresses.join(", "), zones.join(", ")),
        };
        if !except.is_empty() {
            out.push_str(&format!(", except {}", except.join(", ")));
        }
        out
    };
    let mut items = vec![
        ("From".to_owned(), side(&q.from, &q.source, &q.source_except)),
        ("To".to_owned(), side(&q.to, &q.destination, &q.destination_except)),
        ("Applications".to_owned(), any(&q.applications)),
        ("Services".to_owned(), any(&q.services)),
        ("Users".to_owned(), any(&q.users)),
    ];
    if !q.resident {
        items.push(("Source addresses".to_owned(), "Forged ones count too".to_owned()));
    }
    Block::Facts { items }
}

/// What becomes of it, as far as that can be said in one line.
fn verdict(a: &Answer) -> Block {
    let allowed = a.decided.iter().filter(|d| d.action.is_some_and(Action::is_allow)).count();
    let title = match (allowed, a.decided.len() - allowed) {
        (1.., 1..) => "Part of it is allowed",
        (0, _) if a.complete => "None of it is allowed",
        (0, _) => "Nothing listed here is allowed",
        _ if a.complete => "All of it is allowed",
        _ => "At least part of it is allowed",
    };
    Block::Callout { tone: Tone::Note, title: title.into(), text: String::new() }
}

/// What else has to be so for some traffic, besides where it goes and what it is.
fn condition(r: &Region) -> String {
    let mut out = Vec::new();
    for (what, list) in [("users", &r.users), ("URL categories", &r.categories)] {
        if !list.is_empty() && list != &["any"] {
            out.push(format!("{what} {}", list.join(", ")));
        }
    }
    out.extend(r.conditions.iter().cloned());
    if r.passes_by {
        out.push("does not come through here".to_owned());
    }
    out.join("; ")
}

/// The rules that decide, each with the traffic it decides about.
fn answered(d: &mut Document, a: &Answer, data: bool) {
    if !a.nowhere.is_empty() {
        let are = if a.nowhere.len() == 1 { "is" } else { "are" };
        let names = a.nowhere.join(" and ");
        d.text(format!("No route here tells where {names} {are}, so this is about every zone."));
    }
    if !a.complete {
        d.blocks.push(missing(
            "There are too many parts to list all of them. Ask about less traffic to see the rest.",
        ));
    }
    let mut t = Table::new(
        "Rules",
        &[
            "#No.",
            "Rule",
            "Action",
            "From",
            "`Source",
            "To",
            "`Destination",
            "Applications",
            "`Services",
            "Condition",
            "Inspected",
            "Logged",
        ],
    );
    let yes = |b: bool, bad: Tone| if b { Cell::toned("yes", Tone::Good) } else { Cell::toned("no", bad) };
    for d in &a.decided {
        let number = d.position.map(|p| (p + 1).to_string()).unwrap_or_default();
        let rule = d.rule.as_ref().map_or("no rule", |r| r.name.as_str());
        let done = d.action.map_or_else(|| "none".into(), action);
        let allows = d.action.is_some_and(Action::is_allow);
        for r in &d.regions {
            t.row([
                number.as_str().into(),
                rule.into(),
                done.clone(),
                r.from.join(", ").into(),
                r.source.join(", ").into(),
                r.to.join(", ").into(),
                r.destination.join(", ").into(),
                r.applications.join(", ").into(),
                r.services.join(", ").into(),
                condition(r).into(),
                if allows { yes(d.inspected, Tone::Bad) } else { "".into() },
                yes(d.logged, Tone::Warning),
            ]);
        }
        if d.more > 0 {
            let mut row = vec![number.as_str().into(), rule.into(), done.clone()];
            row.push(format!("and {}", plural(d.more as usize, "more part", "more parts")).into());
            row.resize(t.columns.len(), Cell::default());
            t.rows.push(row);
        }
    }
    if !data {
        t.leave_out_idle("Condition");
    }
    d.table(t, "No rule lets anything through.");
}

/// Messages somebody would still read through on paper.
const READ_THROUGH: usize = 2000;

fn messages(found: &[Arc<SyslogMessage>], s: &SyslogStatus, data: bool) -> Document {
    const SEVERITIES: [(&str, Tone); 8] = [
        ("Emergency", Tone::Bad),
        ("Alert", Tone::Bad),
        ("Critical", Tone::Bad),
        ("Error", Tone::Bad),
        ("Warning", Tone::Warning),
        ("Notice", Tone::Plain),
        ("Information", Tone::Plain),
        ("Debug", Tone::Plain),
    ];
    let mut d = Document::new("Syslog messages", format!("Received on {}", s.address));
    let shown = if data { found.len() } else { found.len().min(READ_THROUGH) };
    if shown < found.len() {
        let all = plural(found.len(), "message", "messages");
        let shown = grouped(shown as u64);
        d.blocks.push(missing(format!(
            "These are the newest {shown} of {all}. A file for Excel, CSV or JSON has all of them."
        )));
    }
    if s.received > s.kept {
        let all = plural(s.received as usize, "message has", "messages have");
        let kept = grouped(s.kept.into());
        d.blocks.push(missing(format!("{all} arrived, and only the newest {kept} are kept.")));
    }
    let mut t = Table::new(
        "Messages",
        &[
            "Time",
            "Severity",
            "From",
            "`Address",
            "Kind",
            "`Source",
            "`Destination",
            "#Port",
            "Application",
            "User",
            "Action",
            "Rule",
            "`As it was sent",
        ],
    );
    for m in &found[..shown] {
        let (severity, tone) = SEVERITIES[usize::from(m.severity.min(7))];
        let field = |name: &str| -> Cell { m.fields.get(name).unwrap_or_default().into() };
        t.row([
            second(m.at).into(),
            Cell::toned(severity, tone),
            m.host.as_str().into(),
            m.from.as_str().into(),
            m.kind.as_str().into(),
            field("src"),
            field("dst"),
            field("dport"),
            field("app"),
            field("srcuser"),
            field("action"),
            field("rule"),
            m.text.as_str().into(),
        ]);
    }
    d.table(t, "No message fits.");
    d
}

const NO_WAY_IN: &str = "Nothing can be reached from outside.";

fn exposure(found: &[(String, vertex_engine::Exposure)], s: &str, data: bool) -> Document {
    let mut d = Document::new("What can be reached from outside", under(found, s));
    let several = found.len() > 1;
    let mut lists = Vec::new();
    for (place, e) in found {
        if several {
            d.heading(1, place.clone());
        }
        let Some(mut t) = ways_in(&mut d, e, several.then_some(place), data) else { continue };
        if several && data {
            lists.push((place.clone(), t));
        } else {
            t.title = if several { place.clone() } else { "Ways in".into() };
            d.table(t, NO_WAY_IN);
        }
    }
    if !lists.is_empty() {
        let mut all = together("Place", lists);
        all.title = "Ways in".into();
        d.table(all, NO_WAY_IN);
    }
    d
}

/// All ways in, unless it is not known where outside is.
fn ways_in(
    d: &mut Document,
    e: &vertex_engine::Exposure,
    place: Option<&String>,
    data: bool,
) -> Option<Table> {
    let here = place.map(|p| format!(" of {p}")).unwrap_or_default();
    if e.external.is_empty() {
        let text = format!(
            "What can be reached from outside cannot be said. None of the zones here has a default route, a \
             provider as neighbour or a name that says so. Say which of them lead outside: {}.",
            e.zones.join(", ")
        );
        d.blocks.push(Block::Callout {
            tone: Tone::Warning,
            title: format!("No zone{here} is known to lead outside"),
            text,
        });
        return None;
    }
    d.text(format!("Zones that count as outside: {}.", e.external.join(", ")));
    if !e.complete {
        let why = format!("The policy{here} is too large to list every case. What is listed is correct.");
        d.blocks.push(missing(why));
    }
    let open = e.exposed.iter().filter(|x| x.anyone).count();
    let blind = e.exposed.iter().filter(|x| !x.inspected).count();
    d.blocks.push(Block::Tiles {
        tiles: vec![
            tile("Ways in", e.exposed.len(), "", Tone::Plain),
            tile("Open to anyone", open, "", alarming(open, Tone::Warning)),
            tile("Not inspected", blind, "", alarming(blind, Tone::Bad)),
        ],
    });
    let mut t = Table::new(
        "",
        &[
            "Rule",
            "Who",
            "`Reached address",
            "`Leads to",
            "NAT rule",
            "Applications",
            "`Services",
            "Condition",
            "Inspected",
            "Logged",
        ],
    );
    for (x, region) in e.exposed.iter().flat_map(|x| x.regions.iter().map(move |r| (x, r))) {
        let yes =
            |b: bool, bad: Tone| if b { Cell::toned("yes", Tone::Good) } else { Cell::toned("no", bad) };
        let port = x.server_port.map(|p| format!(" port {p}")).unwrap_or_default();
        t.row([
            x.rule.as_ref().map_or("default", |r| r.name.as_str()).into(),
            match region.source.join(", ") {
                all if all == "any" => "anyone".into(),
                some => some.into(),
            },
            region.destination.join(", ").into(),
            match &x.service {
                Some(s) if x.firewalls.is_empty() => format!("the firewall itself: {s}").into(),
                Some(s) => format!("{}: {s}", x.firewalls.join(", ")).into(),
                None => format!("{}{port}", x.server.join(", ")).into(),
            },
            x.nat.as_ref().map_or("", |r| r.name.as_str()).into(),
            region.applications.join(", ").into(),
            region.services.join(", ").into(),
            condition(region).into(),
            yes(x.inspected, Tone::Bad),
            yes(x.logged, Tone::Warning),
        ]);
    }
    if !data {
        t.leave_out("NAT rule");
        t.leave_out_idle("Condition");
    }
    Some(t)
}

fn cleanup(c: &Cleanup, s: &str) -> Document {
    let mut d = Document::new("Policy cleanup", looked_at(&c.scope, s));
    let p = &c.plan;
    d.blocks.push(Block::Tiles {
        tiles: vec![
            tile("Rules", p.rules.len(), "can go", Tone::Plain),
            tile("Objects", p.objects.len(), "can go", Tone::Plain),
            tile("Kept", p.kept.len(), "for a reason", Tone::Plain),
        ],
    });
    if p.proven {
        d.blocks.push(Block::Callout {
            tone: Tone::Good,
            title: "Nothing changes for any traffic".into(),
            text: format!("Proven for every possible session in: {}.", p.checked.join(", ")),
        });
    }
    d.heading(1, "Rules");
    let place = |s: ScopeId| c.places.get(s.0 as usize).map_or("", String::as_str);
    let mut t = Table::new("Rules", &["Rule", "Written in", "Why it can go"]);
    for r in &p.rules {
        let why = match r.reason {
            CleanupReason::Shadowed => "Rules above it decide everything it could match",
            CleanupReason::Redundant => "Without it, other rules do the same",
            CleanupReason::Expired => "Its schedule is over",
            CleanupReason::Disabled => "It is turned off",
        };
        t.row([r.rule.name.as_str().into(), place(r.rule.at.scope).into(), why.into()]);
    }
    d.table(t, "No rule can go.");
    if !p.kept.is_empty() {
        d.heading(1, "Kept");
        let mut t = Table::new("Kept", &["Rule", "Why"]);
        for k in &p.kept {
            t.row([k.rule.name.as_str().into(), k.why.as_str().into()]);
        }
        d.table(t, "");
    }
    if !p.elsewhere.is_empty() || !p.pushed.is_empty() {
        d.heading(1, "Without effect, but written elsewhere");
        let mut t = Table::new("Elsewhere", &["Rule", "Written in"]);
        for r in &p.elsewhere {
            t.row([r.rule.name.as_str().into(), place(r.rule.at.scope).into()]);
        }
        for r in &p.pushed {
            t.row([r.rule.name.as_str().into(), "Panorama".into()]);
        }
        d.table(t, "");
    }
    if !p.objects.is_empty() {
        d.heading(1, "Objects nothing uses");
        let mut t = Table::new("Objects", &["Kind", "`Name", "Written in"]);
        for o in &p.objects {
            t.row([o.kind.as_str().into(), o.name.as_str().into(), place(o.scope).into()]);
        }
        d.table(t, "");
    }
    if !p.commands.is_empty() {
        d.heading(1, "Commands");
        d.blocks.push(Block::Code { text: p.commands.join("\n") });
        d.heading(1, "To undo it");
        d.blocks.push(Block::Code { text: p.rollback.join("\n") });
    }
    d
}

fn change(k: EffectChange) -> (&'static str, Tone) {
    match k {
        EffectChange::Opened => ("Now allowed", Tone::Bad),
        EffectChange::Closed => ("Now blocked", Tone::Warning),
        EffectChange::Inspection => ("Inspected differently", Tone::Warning),
        EffectChange::BlockStyle => ("Blocked differently", Tone::Note),
        EffectChange::Handling => ("Marked or handled differently", Tone::Note),
        EffectChange::Logging => ("Logged differently", Tone::Note),
    }
}

fn guard_state(s: GuardState) -> Cell {
    match s {
        GuardState::Holds => Cell::toned("Holds", Tone::Good),
        GuardState::Broken => Cell::toned("Broken", Tone::Bad),
        GuardState::Unclear => Cell::toned("Unclear", Tone::Warning),
        GuardState::Elsewhere => Cell::toned("Not here", Tone::Plain),
    }
}

/// Some traffic in one line.
fn traffic(r: &Region) -> String {
    let side = |zones: &[String], addresses: &[String]| {
        let said = |l: &[String]| (!l.is_empty() && l != ["any"]).then(|| l.join(", "));
        match (said(zones), said(addresses)) {
            (None, None) => "any".to_owned(),
            (Some(one), None) | (None, Some(one)) => one,
            (Some(z), Some(a)) => format!("{z} {a}"),
        }
    };
    let mut out = format!("{} → {}", side(&r.from, &r.source), side(&r.to, &r.destination));
    let what: Vec<&str> =
        r.applications.iter().chain(&r.services).map(String::as_str).filter(|n| *n != "any").collect();
    if !what.is_empty() {
        out.push_str(&format!(" ({})", what.join(", ")));
    }
    let only = condition(r);
    if !only.is_empty() {
        out.push_str(&format!("; {only}"));
    }
    out
}

/// What there is to say about a statement: why it cannot be decided, and the
/// rules that go against it. For people with one example each, for a file with
/// all of their traffic.
fn against(g: &GuardResult, data: bool) -> String {
    let (rules, parts) = if data { (usize::MAX, usize::MAX) } else { (12, 1) };
    let mut out: Vec<String> = Some(g.note.clone()).filter(|n| !n.is_empty()).into_iter().collect();
    for d in g.against.iter().take(rules) {
        let rule = d.rule.as_ref().map_or("no rule", |r| r.name.as_str());
        let mut lines: Vec<String> =
            d.regions.iter().take(parts).map(|r| format!("{rule}: {}", traffic(r))).collect();
        let more = d.regions.len() - lines.len() + d.more as usize;
        if let Some(last) = lines.last_mut().filter(|_| more > 0) {
            last.push_str(&format!(" and {} more", grouped(more as u64)));
        }
        out.append(&mut lines);
    }
    let more = g.against.len().saturating_sub(rules);
    if more > 0 {
        out.push(format!("and {}", plural(more, "more rule", "more rules")));
    }
    out.join("\n")
}

fn guard_table(all: &[GuardResult], compared: bool, data: bool) -> Table {
    let last = if compared { "Before" } else { "Why it matters" };
    let mut t =
        Table::new("Guardrails", &["Guardrail", "`Statement", "Place", "Result", "`Against it", last]);
    for g in all {
        t.row([
            g.guard.name.as_str().into(),
            g.statement.as_str().into(),
            g.place.as_str().into(),
            guard_state(g.state),
            against(g, data).into(),
            if compared {
                g.before.map_or_else(|| "".into(), guard_state)
            } else {
                g.guard.reason.as_str().into()
            },
        ]);
    }
    t
}

fn guards(all: &[GuardResult], s: &str, data: bool) -> Document {
    let mut d = Document::new("Guardrails", s);
    let of = |s: GuardState| all.iter().filter(|g| g.state == s).count();
    let (broken, unclear, holds) = (of(GuardState::Broken), of(GuardState::Unclear), of(GuardState::Holds));
    d.blocks.push(Block::Tiles {
        tiles: vec![
            tile("Hold", holds, "", Tone::Plain),
            tile("Broken", broken, "", alarming(broken, Tone::Bad)),
            tile("Unclear", unclear, "", alarming(unclear, Tone::Warning)),
        ],
    });
    if broken + unclear == 0 && holds > 0 {
        d.blocks.push(Block::Callout {
            tone: Tone::Good,
            title: "Every guardrail holds".into(),
            text: "This was proven for all possible sessions, not sampled.".into(),
        });
    }
    // A statement about zones that exist somewhere else says nothing here.
    let judged = |g: &GuardResult| {
        all.iter().any(|o| o.guard.name == g.guard.name && o.state != GuardState::Elsewhere)
    };
    let rows: Vec<GuardResult> =
        all.iter().filter(|g| g.state != GuardState::Elsewhere || !judged(g)).cloned().collect();
    d.table(guard_table(&rows, false, data), "There are no guardrails for this place.");
    d
}

fn comparison(c: &Compared, data: bool) -> Document {
    let mut d = Document::new("Configuration comparison", c.after_name.clone());
    d.blocks.push(Block::Facts {
        items: vec![
            ("Before".into(), format!("{}, {}", c.before_name, moment(c.before.taken_at))),
            ("After".into(), format!("{}, {}", c.after_name, moment(c.after.taken_at))),
        ],
    });
    d.heading(1, "What it means for traffic");
    let equal = c.policies.iter().all(|p| p.equivalent);
    let places = c.gone.len() + c.new.len();
    if equal {
        let (tone, title, text) = match (c.also.is_empty(), places) {
            (true, 0) => (
                Tone::Good,
                "Every session is treated as before",
                "This was proven for all possible sessions, not sampled. No other rules, no definitions that rules use and no networks have changed either.",
            ),
            (true, _) => (
                Tone::Note,
                "Every session is treated as before in every place that is on both sides",
                "This was proven for all possible sessions, not sampled. Other places exist on one side only.",
            ),
            (false, _) => (
                Tone::Warning,
                "The security rules treat every session as before, but other things have changed",
                "The first was proven for all possible sessions. What else has changed is listed below. It can change what happens to traffic, and it was not compared session by session.",
            ),
        };
        d.blocks.push(Block::Callout { tone, title: title.into(), text: text.into() });
    }
    if places > 0 {
        let mut items = Vec::new();
        for (when, names) in [("Only before", &c.gone), ("Only after", &c.new)] {
            if !names.is_empty() {
                items.push((when.to_owned(), names.join("\n")));
            }
        }
        d.blocks.push(Block::Facts { items });
    }
    let mut lists = Vec::new();
    for p in c.policies.iter().filter(|p| !p.equivalent) {
        if !data {
            d.heading(2, p.name.clone());
        }
        if !p.complete {
            let why = format!("{} has more differences than these. What is listed is correct.", p.name);
            d.blocks.push(missing(why));
        }
        let mut t = Table::new(p.name.clone(), &["Effect", "`Traffic", "Rule before", "Rule after"]);
        for r in &p.rows {
            let (name, tone) = change(r.kind);
            let mut traffic: Vec<String> = r.regions.iter().map(Region::sentence).collect();
            if r.more > 0 {
                traffic.push(format!("and {} more", grouped(u64::from(r.more))));
            }
            t.row([
                Cell::toned(name, tone),
                traffic.join("\n").into(),
                r.before_name.as_str().into(),
                r.after_name.as_str().into(),
            ]);
        }
        if data {
            lists.push((p.name.clone(), t));
        } else {
            d.table(t, "");
        }
    }
    if !lists.is_empty() {
        let mut all = together("Place", lists);
        all.title = "Traffic".into();
        d.table(all, "");
    }
    if !c.also.is_empty() {
        d.heading(1, "What else has changed and can matter for traffic");
        d.text("This was not compared session by session.");
        let mut t = Table::new("Also changed", &["What", "`Which", "`In"]);
        for a in &c.also {
            let more = grouped(u64::from(a.more));
            let more = if a.more > 0 { format!(" and {more} more") } else { String::new() };
            t.row([a.what.as_str().into(), (a.names.join(", ") + &more).into(), a.places.join(", ").into()]);
        }
        d.table(t, "");
    }
    if !c.guards.is_empty() {
        d.heading(1, "Guardrails");
        d.table(guard_table(&c.guards, true, data), "");
    }
    if !c.lists.is_empty() {
        d.heading(1, "Address lists");
        let mut t = Table::new("Address lists", &["List", "`Added", "`Removed"]);
        for l in &c.lists {
            t.row([l.name.as_str().into(), l.added.join(", ").into(), l.removed.join(", ").into()]);
        }
        d.table(t, "");
    }
    d.heading(1, "What was written differently");
    let mut t = Table::new("Changes", &["Change", "Area", "`Where", "Part", "`Before", "`After"]);
    for x in &c.changes {
        let edit = match x.edit {
            Edit::Added => Cell::toned("Added", Tone::Good),
            Edit::Removed => Cell::toned("Removed", Tone::Bad),
            Edit::Changed => Cell::toned("Changed", Tone::Note),
            Edit::Moved => Cell::toned("Moved", Tone::Plain),
        };
        let short = |own: &Option<String>, members: &[String]| {
            let text = own.clone().unwrap_or_else(|| members.join(", "));
            if data || text.chars().count() <= 300 {
                text
            } else {
                text.chars().take(300).chain(['…']).collect()
            }
        };
        t.row([
            edit,
            x.area.as_str().into(),
            x.owner.as_str().into(),
            x.field.as_str().into(),
            short(&x.before, &x.removed).into(),
            short(&x.after, &x.added).into(),
        ]);
    }
    d.table(t, "Nothing.");
    if c.more > 0 {
        let more = plural(c.more as usize, "more change was", "more changes were");
        d.blocks.push(missing(format!("{more} written, too many to list. What is listed is correct.")));
    }
    d
}

fn outcome(o: Outcome) -> (&'static str, Tone) {
    match o {
        Outcome::Allowed => ("Allowed", Tone::Good),
        Outcome::Blocked => ("Blocked", Tone::Bad),
        Outcome::Dropped => ("Dropped", Tone::Bad),
        Outcome::Unclear => ("Not certain", Tone::Warning),
    }
}

fn callout(o: Outcome, text: &str) -> Block {
    let (title, tone) = outcome(o);
    Block::Callout { tone, title: title.into(), text: text.to_owned() }
}

fn stage(s: Stage) -> &'static str {
    match s {
        Stage::Application => "Application",
        Stage::Ingress => "Arrives",
        Stage::PolicyForwarding => "Policy forwarding",
        Stage::Route => "Route",
        Stage::Nat => "NAT",
        Stage::RouteAfterNat => "Route after NAT",
        Stage::Security => "Security",
        Stage::Decryption => "Decryption",
    }
}

fn follow(d: &mut Document, t: &Trace) {
    d.blocks.push(callout(t.outcome, &t.summary));
    if !t.caveats.is_empty() {
        d.blocks.push(Block::List { items: t.caveats.clone() });
    }
    d.table(steps(t), "");
    missed(d, near_misses(t));
}

fn missed(d: &mut Document, mut t: Table) {
    if !t.rows.is_empty() {
        t.title = "Rules that almost matched".into();
        d.heading(2, t.title.clone());
        d.table(t, "");
    }
}

/// The steps between what was asked and what came out.
fn with_outcome(t: &Trace) -> Table {
    let mut table = steps(t);
    let (name, tone) = outcome(t.outcome);
    let asked: [Cell; 4] = ["Session".into(), "".into(), t.packet.to_string().into(), "".into()];
    table.rows.insert(0, asked.into());
    table.row([
        "Outcome".into(),
        Cell::toned(name, tone),
        t.summary.as_str().into(),
        t.caveats.join("\n").into(),
    ]);
    table
}

fn steps(t: &Trace) -> Table {
    let mut table = Table::new("Steps", &["Step", "Result", "What happened", "Detail"]);
    for s in &t.steps {
        let (name, tone) = match s.status {
            StepStatus::Skipped => ("skipped", Tone::Plain),
            StepStatus::Passed => ("passed", Tone::Good),
            StepStatus::Changed => ("changed", Tone::Note),
            StepStatus::Stopped => ("stopped", Tone::Bad),
            StepStatus::Unclear => ("unclear", Tone::Warning),
        };
        table.row([
            stage(s.stage).into(),
            Cell::toned(name, tone),
            s.title.as_str().into(),
            s.details.join("\n").into(),
        ]);
    }
    table
}

fn near_misses(t: &Trace) -> Table {
    let mut table = Table::new("", &["Rule", "What differs", "`It wants", "`This has"]);
    for n in &t.near_misses {
        table.row([
            n.rule.name.as_str().into(),
            n.field.as_str().into(),
            n.wanted.as_str().into(),
            n.got.as_str().into(),
        ]);
    }
    table
}

fn grade(g: Grade) -> (&'static str, Tone) {
    match g {
        Grade::Good => ("Good", Tone::Good),
        Grade::Unknown => ("Not known", Tone::Plain),
        Grade::Attention => ("Attention", Tone::Warning),
        Grade::Bad => ("Bad", Tone::Bad),
    }
}

fn fleet(all: &[DeviceCheck]) -> Document {
    let devices = plural(all.len(), "device", "devices");
    let mut d = Document::new("Fleet health", format!("{devices}, asked {}", moment(now())));
    let bad = all.iter().filter(|c| c.health.iter().any(|h| h.grade == Grade::Bad)).count();
    let silent = all.iter().filter(|c| c.facts.is_none()).count();
    d.blocks.push(Block::Tiles {
        tiles: vec![
            tile("Devices", all.len(), "", Tone::Plain),
            tile("With problems", bad, "", alarming(bad, Tone::Bad)),
            tile("Not reached", silent, "", alarming(silent, Tone::Warning)),
        ],
    });
    d.heading(1, "Inventory");
    let mut t = Table::new(
        "Inventory",
        &["Device", "Model", "`Serial", "PAN-OS", "Supported until", "Content", "Pair", "Up since", "Result"],
    );
    for c in all {
        let info = c.facts.as_ref().and_then(|f| f.info.clone()).unwrap_or_default();
        let pair =
            c.facts.as_ref().and_then(|f| f.pair.as_ref()).map(|p| p.state.clone()).unwrap_or_default();
        let worst = c.health.iter().map(|h| h.grade).max().unwrap_or(Grade::Unknown);
        let result = match &c.problem {
            Some(p) => Cell::toned(p.clone(), Tone::Warning),
            None => Cell::toned(grade(worst).0, grade(worst).1),
        };
        t.row([
            c.name.as_str().into(),
            info.model.into(),
            info.serial.into(),
            info.version.into(),
            c.release.as_ref().map(|r| r.standard_until.clone()).unwrap_or_default().into(),
            info.applications.unwrap_or_default().into(),
            pair.into(),
            info.uptime.into(),
            result,
        ]);
    }
    d.table(t, "No devices.");
    d.heading(1, "What needs attention");
    let mut t = Table::new("Attention", &["Device", "Grade", "Area", "Subject", "Found", "What to do"]);
    let mut open: Vec<(&DeviceCheck, &vertex_diag::Health)> = all
        .iter()
        .flat_map(|c| c.health.iter().map(move |h| (c, h)))
        .filter(|(_, h)| h.grade >= Grade::Attention)
        .collect();
    open.sort_by_key(|(_, h)| std::cmp::Reverse(h.grade));
    for (c, h) in open {
        let (name, tone) = grade(h.grade);
        t.row([
            c.name.as_str().into(),
            Cell::toned(name, tone),
            h.area.as_str().into(),
            h.title.as_str().into(),
            h.summary.as_str().into(),
            h.advice.as_str().into(),
        ]);
    }
    d.table(t, "Nothing.");
    d
}

fn facts(c: &ComparedFacts) -> Document {
    let mut d = Document::new("Before and after", c.before.name.clone());
    d.blocks.push(Block::Facts {
        items: vec![
            ("Before".into(), format!("{}, {}", c.before.label, moment(c.before.at))),
            ("After".into(), format!("{}, {}", c.after.label, moment(c.after.at))),
        ],
    });
    let mut t = Table::new("Differences", &["Weight", "Area", "What", "Before", "After", "Detail"]);
    for x in &c.differences {
        let (name, tone) = match x.severity {
            vertex_signal::Severity::Critical => ("Critical", Tone::Bad),
            vertex_signal::Severity::Warning => ("Warning", Tone::Warning),
            vertex_signal::Severity::Notice => ("Notice", Tone::Note),
        };
        t.row([
            Cell::toned(name, tone),
            x.area.as_str().into(),
            x.title.as_str().into(),
            x.before.as_str().into(),
            x.after.as_str().into(),
            x.details.join("\n").into(),
        ]);
    }
    d.table(t, "The device is in the same state as before.");
    d
}

fn case(c: &super::cases::Case, data: bool) -> Document {
    let mut d = Document::new(c.title.clone(), c.reference.clone());
    let mut items = vec![
        ("State".into(), tag(&c.state)),
        ("Opened".into(), moment(c.created_at)),
        ("Last change".into(), moment(c.changed_at)),
    ];
    if !c.contact.is_empty() {
        items.push(("Contact".into(), c.contact.clone()));
    }
    d.blocks.push(Block::Facts { items });
    if !c.summary.is_empty() {
        d.heading(1, "Summary");
        d.text(c.summary.clone());
    }
    d.heading(1, "Course of the investigation");
    if c.items.is_empty() {
        d.text("Nothing was noted yet.");
    }
    // Notes and files are from people, not from devices.
    let mut seen = c.items.iter().filter(|i| i.lab || !i.link.is_empty()).peekable();
    d.simulated = seen.peek().is_some() && seen.all(|i| i.lab);
    let title = |i: &super::cases::CaseItem| {
        if i.lab { format!("{} (LAB)", i.title) } else { i.title.clone() }
    };
    if data && !c.items.is_empty() {
        let columns = ["When", "Kind", "Step", "What it showed", "Note", "#Size in bytes", "`SHA-256"];
        let mut t = Table::new("Steps", &columns);
        for i in &c.items {
            let (size, sum) =
                i.file.as_ref().map(|f| (f.bytes.to_string(), f.sha256.clone())).unwrap_or_default();
            t.row([
                moment(i.at).into(),
                words(&i.kind).into(),
                title(i).into(),
                i.text.as_str().into(),
                i.note.as_str().into(),
                size.into(),
                sum.into(),
            ]);
        }
        d.table(t, "");
        return d;
    }
    for i in &c.items {
        d.heading(2, title(i));
        d.text(if i.kind == "note" { moment(i.at) } else { format!("{}, {}", moment(i.at), words(&i.kind)) });
        if !i.text.is_empty() {
            d.text(i.text.clone());
        }
        if let Some(f) = &i.file {
            let items =
                vec![("Size".into(), format!("{} bytes", f.bytes)), ("SHA-256".into(), f.sha256.clone())];
            d.blocks.push(Block::Facts { items });
        }
        if !i.note.is_empty() {
            d.blocks.push(Block::Callout { tone: Tone::Note, title: "Note".into(), text: i.note.clone() });
        }
    }
    d
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct SarifRequest {
    pub on: On,
    /// Every place of the configuration, not just the one that is open.
    pub everywhere: bool,
    #[serde(default)]
    pub path: Option<String>,
}

/// Audit findings in the form code scanners use, for pipelines.
pub async fn sarif(call: &Call, q: SarifRequest) -> Result<FileOut> {
    let lab = call.source(&q.on.source)?.lab;
    let all = super::audit::each(call, q.on, q.everywhere, false).await?;
    let mut out = to_sarif(&all);
    if lab {
        out["runs"][0]["properties"] = json!({ "simulated": true });
    }
    let name = if lab { "audit-lab.sarif" } else { "audit.sarif" };
    FileOut::give(name.into(), &serde_json::to_vec_pretty(&out)?, q.path.as_deref())
}

fn to_sarif(all: &[AuditResult]) -> serde_json::Value {
    let level = |s: Severity| match s {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Info => "note",
    };
    let checks = gather(all);
    let rules: Vec<_> = checks
        .iter()
        .map(|c| {
            let tags: Vec<String> = c.check.references.iter().map(|x| format!("{} {}", x.framework, x.control)).collect();
            json!({
                "id": c.check.id,
                "shortDescription": { "text": c.check.title },
                "fullDescription": { "text": c.check.why },
                "help": { "text": c.check.fix },
                "defaultConfiguration": { "level": level(c.check.severity) },
                "properties": { "tags": tags, "security-severity": format!("{:.1}", c.check.severity.weight()) },
            })
        })
        .collect();
    let mut results = Vec::new();
    for (i, c) in checks.iter().enumerate() {
        for (f, subject, places) in &c.findings {
            results.push(json!({
                "ruleId": c.check.id,
                "ruleIndex": i,
                "level": level(f.severity),
                "message": { "text": f.detail },
                "locations": [{ "logicalLocations": [{ "fullyQualifiedName": subject }] }],
                "partialFingerprints": { "subject": format!("{}/{subject}", c.check.id) },
                "properties": { "places": places, "fromPanorama": f.pushed },
            }));
        }
    }
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": { "name": "VERTEX", "version": env!("CARGO_PKG_VERSION"), "rules": rules } },
            "results": results,
        }],
    })
}
