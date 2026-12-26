//! Checking a configuration against good practice, with exceptions somebody
//! has answered for.

use super::change::Sessions;
use super::{Nothing, moment, today};
use crate::app::Call;
use crate::fault::{Fault, FaultKind, Result};
use crate::models::{On, OnInFull, TargetRef};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
use vertex_engine::audit::{
    Audit, AuditReport, CheckInfo, Counts, Finding, Subject, catalogue as all, rescore,
};
use vertex_engine::{Tightening, tighten as narrow};
use vertex_estate::{Estate, EstateKind, RuleRef, Section};
use vertex_store::now;

pub async fn catalogue(_: &Call, _: Nothing) -> Result<Vec<CheckInfo>> {
    Ok(all())
}

/// A finding somebody has accepted, and why.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Exception {
    pub id: String,
    pub source: String,
    pub check: String,
    /// What it is about, in words that stay the same between snapshots.
    pub subject: String,
    pub reason: String,
    pub by: String,
    pub at: i64,
    /// The last day it holds, as `2027-03-31`. Forever when absent.
    pub until: Option<String>,
}

impl Exception {
    fn holds(&self) -> bool {
        self.until.as_ref().is_none_or(|u| u.parse::<jiff::civil::Date>().is_ok_and(|d| d >= today()))
    }
}

/// Names what a finding is about without numbers that shift.
fn describe(e: &Estate, s: &Subject) -> String {
    match s {
        Subject::Rule { rule } => format!("rule {}/{}", e.scope(rule.at.scope).name, rule.name),
        Subject::Object { object } => {
            format!("{} {}/{}", object.kind, e.scope(object.scope).name, object.name)
        }
        Subject::Setting { path, firewall: None, .. } => format!("setting {path}"),
        // What is accepted for one firewall is not accepted for the others.
        Subject::Setting { path, firewall: Some(f), .. } => format!("setting {path} on {f}"),
        Subject::Policy => "policy".to_owned(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Accepted {
    pub exception: Exception,
    pub finding: Finding,
    pub check_title: String,
}

/// An audit at one time, to see where things are going.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub at: i64,
    pub snapshot: i64,
    pub target: String,
    pub score: Option<u8>,
    pub findings: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AuditResult {
    pub report: AuditReport,
    /// Names for the subjects of all findings, in the same order.
    pub subjects: Vec<Vec<String>>,
    pub accepted: Vec<Accepted>,
    /// Whether matches were counted on every firewall that has one of the rules,
    /// also those of other places. Some checks need that.
    pub counted: bool,
    pub target: String,
    pub history: Vec<Score>,
}

pub async fn run(call: &Call, q: OnInFull) -> Result<AuditResult> {
    let OnInFull { on, whole } = q;
    let app = call.app.clone();
    let source = on.source.clone();
    let mut exceptions: Vec<Exception> = call.store.all("exception")?;
    exceptions.retain(|e| e.source == source && e.holds());
    let done = call
        .look(&on, move |l| {
            let uses = l.uses(&app, &source)?;
            let counts = uses.as_ref().map(|u| Counts { rules: &u.rules, missing: &u.missing, half: u.half });
            let audit =
                Audit::new(&l.view, &l.built.space, &l.built.policy, l.standings(), l.model.xref(), counts);
            let mut report = if whole.unwrap_or_default() { audit.in_full().run() } else { audit.run() };
            let e = l.view.estate;
            let mut accepted = Vec::new();
            for c in &mut report.checks {
                let of: Vec<&Exception> = exceptions.iter().filter(|x| x.check == c.check.id).collect();
                if of.is_empty() {
                    continue;
                }
                c.findings.retain(|f| {
                    let subject = describe(e, &f.subject);
                    let Some(x) = of.iter().find(|x| x.subject == subject) else { return true };
                    accepted.push(Accepted {
                        exception: (*x).clone(),
                        finding: f.clone(),
                        check_title: c.check.title.clone(),
                    });
                    false
                });
            }
            rescore(&mut report);
            let subjects = report
                .checks
                .iter()
                .map(|c| c.findings.iter().map(|f| describe(e, &f.subject)).collect())
                .collect();
            let target = l.view.device.map_or_else(
                || e.scope(l.view.scope).name.to_string(),
                |d| format!("{}/{}", d.label(), e.scope(l.view.scope).name),
            );
            let score = Score {
                at: now(),
                snapshot: l.model.snapshot.id,
                target: target.clone(),
                score: report.score,
                findings: report.checks.iter().map(|c| c.findings.len() as u32).sum(),
            };
            Ok((
                AuditResult {
                    report,
                    subjects,
                    accepted,
                    counted: counts.is_some_and(|c| c.missing.is_empty()),
                    target,
                    history: Vec::new(),
                },
                score,
            ))
        })
        .await?;
    let (mut result, score) = done;
    let key = format!("{}|{}", on.source, score.target);
    let mut history: Vec<Score> = call.store.get("score", &key)?.unwrap_or_default();
    // One entry per configuration, the latest judgement of it.
    history.retain(|s| s.snapshot != score.snapshot);
    history.push(score);
    history.sort_by_key(|s| s.snapshot);
    let from = history.len().saturating_sub(100);
    history.drain(..from);
    call.store.put("score", &key, &history)?;
    result.history = history;
    Ok(result)
}

/// The audit of the open place, or of each one in the configuration.
pub(crate) async fn each(call: &Call, on: On, everywhere: bool, whole: bool) -> Result<Vec<AuditResult>> {
    let mut out = Vec::new();
    for (_, on) in super::change::each_place(call, &on, everywhere).await? {
        out.push(run(call, OnInFull { on, whole: Some(whole) }).await?);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct NewException {
    pub source: String,
    pub check: String,
    pub subjects: Vec<String>,
    pub reason: String,
    #[serde(default)]
    pub until: Option<String>,
}

pub async fn accept(call: &Call, n: NewException) -> Result<Vec<Exception>> {
    if n.reason.trim().len() < 5 {
        return Err(Fault::input("Say why this is acceptable, so that others can understand it later"));
    }
    if let Some(u) = &n.until {
        let day: jiff::civil::Date = u.parse().map_err(|_| Fault::input("Write the day as 2027-03-31"))?;
        if day < today() {
            return Err(Fault::input("This day has passed"));
        }
    }
    let mut out = Vec::new();
    for subject in n.subjects {
        let id = hex::encode(
            &blake3::hash(format!("{}|{}|{subject}", n.source, n.check).as_bytes()).as_bytes()[..8],
        );
        let e = Exception {
            id: id.clone(),
            source: n.source.clone(),
            check: n.check.clone(),
            subject,
            reason: n.reason.trim().to_owned(),
            by: call.user.clone(),
            at: now(),
            until: n.until.clone(),
        };
        call.store.put("exception", &id, &e)?;
        let until = e.until.as_ref().map(|u| format!(", until {u}")).unwrap_or_default();
        call.record(
            "audit.accept",
            &format!("{}: {}", e.check, e.subject),
            &format!("{}: {}{until}", call.label_of(&e.source), e.reason),
            "ok",
        );
        out.push(e);
    }
    Ok(out)
}

pub async fn exceptions(call: &Call, _: Nothing) -> Result<Vec<Exception>> {
    let mut all: Vec<Exception> = call.store.all("exception")?;
    all.sort_by_key(|e| std::cmp::Reverse(e.at));
    Ok(all)
}

pub async fn withdraw(call: &Call, id: String) -> Result<Nothing> {
    if let Some(e) = call.store.get::<Exception>("exception", &id)? {
        call.store.remove("exception", &id)?;
        let given = moment(e.at);
        call.record(
            "audit.withdraw",
            &format!("{}: {}", e.check, e.subject),
            &format!("{}: given {given}", call.label_of(&e.source)),
            "ok",
        );
    }
    Ok(Nothing {})
}

// --------------------------------------------------------------- tightening ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TightenRequest {
    pub on: On,
    pub at: RuleRef,
    /// Sessions to look at, newest first, for each firewall.
    pub sessions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Observed {
    pub tightening: Option<Tightening>,
    pub sessions: u32,
    pub oldest: Option<String>,
    pub newest: Option<String>,
    /// Firewalls whose logs were read.
    pub firewalls: Vec<String>,
    /// Those whose logs could not be read, and why.
    pub missing: Vec<String>,
}

/// Suggests a narrower rule from what the rule really let through, on every
/// firewall that has it.
pub async fn tighten(call: &Call, q: TightenRequest) -> Result<Observed> {
    let source = q.on.source.clone();
    let mut on = q.on.clone();
    let (name, devices, place) = call
        .look(&q.on, move |l| {
            let i = l
                .view
                .position(q.at)
                .ok_or_else(|| Fault::missing("This rule is not in this configuration"))?;
            let (r, e) = (&l.view.rules[i], l.view.estate);
            let name = r.name();
            if q.at.section == Section::Default {
                return Err(Fault::input(format!(
                    "PAN-OS does not let ‘{name}’ be limited to certain traffic. Write rules above it for what \
                     should go on."
                )));
            }
            if e.is_pushed(r.rule.meta.node) {
                return Err(Fault::input(format!(
                    "‘{name}’ comes from Panorama. Narrow it down there, where every firewall that has it counts."
                )));
            }
            // Zones and objects are those of the place the rule is written in.
            let place = (e.kind == EstateKind::Panorama).then(|| e.scope(q.at.scope).name.to_string());
            Ok((name.to_string(), l.having_rule(&source, q.at, &r.rule.meta), place))
        })
        .await?;
    if let Some(name) = place {
        on.target = Some(TargetRef::Scope { name });
    }
    let filter = format!("( rule eq '{}' )", name.replace('\'', "\\'"));
    // One log holds the sessions of all virtual systems of a firewall.
    let mut firewalls: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (device, vsys) in devices {
        firewalls.entry(device).or_default().push(vsys);
    }
    let total = firewalls.len();
    let read = |(device, systems): (String, Vec<String>)| {
        let filter = &filter;
        async move {
            let mut seen = Sessions::default();
            let got = seen.read(call, &device, &systems, filter, q.sessions, |_| ()).await;
            (call.source(&device).map_or(device, |s| s.name), got.map(|_| seen))
        }
    };
    let mut work = futures::stream::iter(firewalls.into_iter().map(read)).buffer_unordered(8);
    let (mut seen, mut firewalls, mut missing) = (Sessions::default(), Vec::new(), Vec::new());
    while let Some((name, got)) = work.next().await {
        call.progress(firewalls.len() + missing.len() + 1, Some(total), name.clone());
        match got {
            Ok(more) => {
                seen.add(more);
                firewalls.push(name);
            }
            Err(e) => missing.push(format!("{name}: {}", e.message)),
        }
    }
    drop(work);
    firewalls.sort();
    missing.sort();
    if firewalls.is_empty() && !missing.is_empty() {
        return Err(Fault::new(FaultKind::Unreachable, missing.join("\n")));
    }
    let (sessions, oldest, newest) = (seen.total, seen.oldest.clone(), seen.newest.clone());
    let list = seen.observations();
    let tightening = call
        .look(&on, move |l| {
            let i = l
                .view
                .position(q.at)
                .ok_or_else(|| Fault::missing("This rule is not in this configuration"))?;
            Ok(narrow(&l.view, &l.model.context, i, &list))
        })
        .await?;
    Ok(Observed { tightening, sessions, oldest, newest, firewalls, missing })
}
