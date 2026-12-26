//! Guided procedures. Each step collects evidence, and every piece of it
//! speaks for or against one of the possible causes.

use crate::facts::{Facts, Part, capture};
use crate::health::{Grade, Health, LATE, check, needs};
use crate::text::{Output, run_command};
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;
use ts_rs::TS;
use vertex_panos::Client;

/// Something the procedure needs to know first, such as an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Cause {
    pub id: String,
    pub title: String,
    /// What to do when this is it.
    pub fix: String,
}

/// What a clue looks at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
pub enum Test {
    /// A health check with one of these grades.
    Health { health: String, is: Vec<Grade> },
    /// A drop counter that moves faster than this per second, and faster than
    /// it does on any device that is as busy as this one.
    Counter { counter: String, above: u32 },
    /// Text in the output of the step. A number in the first group can be
    /// compared; with `absent` the text must not be there.
    Text {
        find: String,
        #[serde(default)]
        above: Option<f64>,
        #[serde(default)]
        below: Option<f64>,
        #[serde(default)]
        absent: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Clue {
    pub when: Test,
    pub says: String,
    /// Causes it speaks for.
    #[serde(default)]
    pub points: Vec<String>,
    /// Causes it speaks against.
    #[serde(default)]
    pub against: Vec<String>,
    /// How much it says. Direct evidence counts more than a hint.
    #[serde(default = "one")]
    pub weight: i32,
}

fn one() -> i32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "RunbookStep")]
pub struct Step {
    pub title: String,
    pub why: String,
    #[serde(default)]
    pub health: Vec<String>,
    /// Commands, with inputs in braces.
    #[serde(default)]
    pub commands: Vec<String>,
    #[serde(default)]
    pub clues: Vec<Clue>,
    /// How to read the result.
    #[serde(default)]
    pub then: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Runbook {
    pub id: String,
    pub area: String,
    pub title: String,
    pub symptoms: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<Input>,
    pub causes: Vec<Cause>,
    pub steps: Vec<Step>,
}

/// The built-in procedures.
pub fn runbooks() -> &'static [Runbook] {
    static ALL: LazyLock<Vec<Runbook>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../data/runbooks.json")).unwrap_or_default());
    &ALL
}

pub fn runbook(id: &str) -> Option<&'static Runbook> {
    runbooks().iter().find(|r| r.id == id)
}

/// A clue that was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub says: String,
    pub points: Vec<String>,
    pub against: Vec<String>,
    pub weight: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StepResult {
    pub step: u32,
    pub outputs: Vec<Output>,
    pub health: Vec<Health>,
    pub hits: Vec<Hit>,
}

/// A possible cause with everything that speaks for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Suspect {
    pub cause: Cause,
    pub score: i32,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Conclusion {
    /// The most likely first.
    pub suspects: Vec<Suspect>,
    /// Causes the evidence speaks against.
    pub unlikely: Vec<Cause>,
    /// Causes nothing was found about, in either direction.
    pub open: Vec<Cause>,
}

/// Fills in inputs. `None` when one is missing.
fn fill(command: &str, inputs: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::new();
    let mut rest = command;
    while let Some((before, after)) = rest.split_once('{') {
        let (name, tail) = after.split_once('}')?;
        let value = inputs.get(name).map(|v| v.trim()).filter(|v| !v.is_empty())?;
        // A quote inside would end the value and start another word.
        if value.contains(['"', '\'', '\n', '|', '<', '>']) {
            return None;
        }
        out.push_str(before);
        if value.contains(' ') {
            out.push_str(&format!("\"{value}\""))
        } else {
            out.push_str(value)
        }
        rest = tail;
    }
    Some(out + rest)
}

impl Test {
    fn holds(&self, health: &[Health], facts: &Facts, outputs: &[Output]) -> bool {
        match self {
            Self::Health { health: id, is } => health.iter().any(|h| h.id == *id && is.contains(&h.grade)),
            Self::Counter { counter, above } => {
                let usual = if LATE.contains(&counter.as_str()) { facts.usual_drops() } else { 0 };
                let limit = usual.max(u64::from(*above));
                facts.drops.iter().flatten().any(|c| c.name == *counter && c.rate > limit)
            }
            Self::Text { find, above, below, absent } => {
                // Without any output nothing can be said about its contents.
                if outputs.iter().all(|o| o.error.is_some()) {
                    return false;
                }
                let Ok(r) = RegexBuilder::new(find).case_insensitive(true).multi_line(true).build() else {
                    return false;
                };
                let mut found = outputs.iter().flat_map(|o| r.captures_iter(&o.text));
                if *absent {
                    return found.next().is_none();
                }
                found.any(|c| {
                    let value = c.get(1).and_then(|m| m.as_str().replace(',', "").parse::<f64>().ok());
                    above.is_none_or(|a| value.is_some_and(|v| v > a))
                        && below.is_none_or(|b| value.is_some_and(|v| v < b))
                })
            }
        }
    }
}

/// Runs one step. `facts` is kept between steps, so nothing is asked twice.
pub async fn run_step(
    client: &Client,
    runbook: &Runbook,
    index: usize,
    inputs: &BTreeMap<String, String>,
    facts: &mut Facts,
) -> Option<StepResult> {
    let step = runbook.steps.get(index)?;
    let mut parts: Vec<Part> = step.health.iter().flat_map(|h| needs(h)).copied().collect();
    if step.clues.iter().any(|c| matches!(c.when, Test::Counter { .. })) {
        parts.push(Part::Drops);
    }
    for c in &step.clues {
        if let Test::Health { health, .. } = &c.when {
            parts.extend(needs(health));
        }
    }
    parts.sort_unstable();
    parts.dedup();
    parts.retain(|p| !facts.knows(*p));
    if !parts.is_empty() {
        let newer = capture(client, &parts).await;
        facts.absorb(newer);
    }
    let commands: Vec<String> = step.commands.iter().filter_map(|c| fill(c, inputs)).collect();
    let outputs = futures::future::join_all(commands.iter().map(|c| run_command(client, c))).await;
    Some(judge(step, index, outputs, facts))
}

fn judge(step: &Step, index: usize, outputs: Vec<Output>, facts: &Facts) -> StepResult {
    let all = check(facts, jiff::ZonedDateTime::now().date());
    let hits = step.clues.iter().filter(|c| c.when.holds(&all, facts, &outputs)).map(|c| Hit {
        says: c.says.clone(),
        points: c.points.clone(),
        against: c.against.clone(),
        weight: c.weight,
    });
    let hits = hits.collect();
    let health = all.into_iter().filter(|h| step.health.contains(&h.id)).collect();
    StepResult { step: index as u32, outputs, health, hits }
}

/// Weighs everything that was found.
pub fn conclude(runbook: &Runbook, results: &[StepResult]) -> Conclusion {
    let mut out = Conclusion { suspects: Vec::new(), unlikely: Vec::new(), open: Vec::new() };
    let hits: Vec<&Hit> = results.iter().flat_map(|r| &r.hits).collect();
    for cause in &runbook.causes {
        let mut found: Vec<&&Hit> = hits.iter().filter(|h| h.points.contains(&cause.id)).collect();
        found.sort_by_key(|h| std::cmp::Reverse(h.weight));
        let evidence: Vec<String> = found.iter().map(|h| h.says.clone()).collect();
        let against: i32 = hits.iter().filter(|h| h.against.contains(&cause.id)).map(|h| h.weight).sum();
        let score = found.iter().map(|h| h.weight).sum::<i32>() - against;
        match score {
            1.. => out.suspects.push(Suspect { cause: cause.clone(), score, evidence }),
            ..0 => out.unlikely.push(cause.clone()),
            0 => out.open.push(cause.clone()),
        }
    }
    out.suspects.sort_by_key(|s| std::cmp::Reverse(s.score));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn inputs_cannot_add_words() {
        let inputs: BTreeMap<String, String> =
            [("a", "10.1.1.1"), ("b", "My Tunnel"), ("c", "x\" y"), ("d", " ")]
                .map(|(k, v)| (k.into(), v.into()))
                .into();
        assert_eq!(fill("show x {a} y {b}", &inputs).as_deref(), Some("show x 10.1.1.1 y \"My Tunnel\""));
        for bad in ["show {c}", "show {d}", "show {missing}", "show {a"] {
            assert_eq!(fill(bad, &inputs), None, "{bad}");
        }
    }

    #[test]
    fn procedures_are_consistent() {
        let all = runbooks();
        assert!(all.len() >= 28, "{}", all.len());
        let known: BTreeSet<&str> = crate::command_reference().iter().map(|c| c.command.as_str()).collect();
        for r in all {
            assert!(r.steps.len() >= 2 && r.causes.len() >= 2 && !r.symptoms.is_empty(), "{}", r.id);
            let causes: BTreeSet<&str> = r.causes.iter().map(|c| c.id.as_str()).collect();
            let inputs: BTreeSet<&str> = r.inputs.iter().map(|i| i.id.as_str()).collect();
            let mut spoken = BTreeSet::new();
            for s in &r.steps {
                assert!(!s.commands.is_empty() || !s.health.is_empty(), "{}: {}", r.id, s.title);
                for h in &s.health {
                    assert!(!needs(h).is_empty(), "{}: no health check {h}", r.id);
                }
                for c in &s.clues {
                    for id in c.points.iter().chain(&c.against) {
                        assert!(causes.contains(id.as_str()), "{}: no cause {id}", r.id);
                    }
                    spoken.extend(c.points.iter().map(String::as_str));
                    match &c.when {
                        Test::Health { health, .. } => {
                            assert!(!needs(health).is_empty(), "{}: {health}", r.id)
                        }
                        Test::Counter { counter, .. } => {
                            assert!(crate::counter(counter).is_some(), "{}: unknown counter {counter}", r.id);
                        }
                        Test::Text { find, .. } => {
                            assert!(regex::Regex::new(find).is_ok(), "{}: {find}", r.id)
                        }
                    }
                }
                for line in &s.commands {
                    for part in line.split('{').skip(1) {
                        let name = part.split('}').next().unwrap_or_default();
                        assert!(inputs.contains(name), "{}: no input {name}", r.id);
                    }
                    // Whatever is filled in has to arrive as a value.
                    let marked: BTreeMap<String, String> =
                        inputs.iter().map(|i| ((*i).to_owned(), format!("zz{i}"))).collect();
                    let xml = crate::text::to_xml(&fill(line, &marked).unwrap());
                    for i in inputs.iter().filter(|i| line.contains(&format!("{{{i}}}"))) {
                        assert!(xml.contains(&format!(">zz{i}</")), "{}: {xml}", r.id);
                    }
                    // Fixed commands have to be in the reference, so that a
                    // misspelt or invented one is noticed.
                    let plain = line.split(" | ").next().unwrap_or(line);
                    assert!(line.contains('{') || known.contains(plain), "{}: unknown command {plain}", r.id);
                }
            }
            assert!(!spoken.is_empty(), "{}: nothing ever points to a cause", r.id);
        }
        for s in crate::signatures() {
            assert!(s.runbook.as_deref().is_none_or(|r| runbook(r).is_some()), "{}", s.id);
            for c in &s.commands {
                assert!(known.contains(c.as_str()), "{}: unknown command {c}", s.id);
            }
        }
    }
}
