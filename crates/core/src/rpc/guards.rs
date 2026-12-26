//! Guardrails: statements about traffic that have to stay true, such as
//! "visitors never reach internal networks". Each is proven for every session
//! there can be, not tried with a few.

use super::Nothing;
use crate::app::{App, Call};
use crate::fault::{Fault, Result};
use crate::links::new_id;
use crate::models::{Model, On, TargetRef};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use ts_rs::TS;
use vertex_engine::{
    Asked, Beside, Context, Decided, Depends, Extent, Part, PolicyView, Question, Share, judge_all,
    judge_variants, zones_behind,
};
use vertex_estate::{Action, Name, Resolver, Section};
use vertex_net::grouped;
use vertex_store::now;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Must {
    /// None of this traffic may be allowed.
    Block,
    /// All of this traffic has to be allowed.
    Allow,
}

/// A statement about traffic that has to stay true.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Guard {
    /// Empty for a new one.
    pub id: String,
    pub name: String,
    /// Why it matters.
    pub reason: String,
    pub must: Must,
    pub question: Question,
    /// Device groups or virtual systems it is meant for, with everything
    /// below them. Everywhere when empty.
    pub places: Vec<String>,
    /// Also hold it against traffic within a zone that only the default rule
    /// allows. That counts anyway where the statement is about a single zone.
    pub same_zone: bool,
    pub changed_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum GuardState {
    /// It speaks of zones that do not exist here, or of traffic that does not
    /// come through here.
    Elsewhere,
    Holds,
    /// It could not be said for sure.
    Unclear,
    Broken,
}

/// A statement, held against one policy.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuardResult {
    pub guard: Guard,
    /// The statement in one line.
    pub statement: String,
    pub place: String,
    pub target: TargetRef,
    pub state: GuardState,
    /// How it was before, where two configurations are compared.
    pub before: Option<GuardState>,
    /// Why it cannot be said, or is of no concern here.
    pub note: String,
    /// The rules that go against it, with the traffic.
    pub against: Vec<Decided>,
}

/// Zones where this policy applies. Empty when they are not known.
fn zones_here<'e>(view: &PolicyView<'e>) -> Vec<&'e str> {
    let own: Vec<&str> = view.zones().map(|z| &*z.name).collect();
    if !own.is_empty() {
        return own;
    }
    let below = view.estate.networks_under(view.scope);
    below.into_iter().flat_map(|n| n.zones.iter().map(|z| &*z.name)).collect()
}

/// What is wrong with a statement in this place, before anything is worked out.
fn obstacle(view: &PolicyView<'_>, q: &Question) -> Option<(GuardState, String)> {
    let zones = zones_here(view);
    if !zones.is_empty() {
        for wanted in [&q.from, &q.to] {
            let known = |z: &String| z == "any" || zones.contains(&z.as_str());
            if !wanted.is_empty() && !wanted.iter().any(known) {
                return Some((
                    GuardState::Elsewhere,
                    format!("There is no zone {} here.", wanted.join(" or ")),
                ));
            }
        }
    }
    let r = Resolver::new(view.estate, view.scope);
    let on = q.as_rule().on;
    let except = Question {
        source: q.source_except.clone(),
        destination: q.destination_except.clone(),
        ..Question::default()
    };
    let except = except.as_rule().on;
    for list in [&on.source, &on.destination, &except.source, &except.destination] {
        if let Some(n) = r.addresses(list).missing().next() {
            return Some((
                GuardState::Unclear,
                format!("{n} is neither an address nor an object that exists here."),
            ));
        }
    }
    if let Some(n) = r.applications(&on.applications).unknown.first() {
        return Some((GuardState::Unclear, format!("{n} is not a known application.")));
    }
    let missing = r.services(&on.services).missing;
    missing
        .first()
        .map(|n| (GuardState::Unclear, format!("{n} is neither a service that exists here nor a port.")))
}

struct Verdict {
    state: GuardState,
    note: String,
    /// What rules decide against the statement, and that in words.
    against: Vec<Share>,
    told: Vec<Decided>,
    /// Zones whose hosts reach each other, where that was not counted.
    within: BTreeSet<String>,
    /// It holds only because of where the addresses are.
    by_route: bool,
}

impl Verdict {
    fn new(state: GuardState, note: String) -> Self {
        Self { state, note, against: Vec::new(), told: Vec::new(), within: BTreeSet::new(), by_route: false }
    }
}

/// Holds statements against one policy, in the order they are given. What goes
/// against them is put into words as far as the extent says.
fn judge(view: &PolicyView<'_>, context: &Context, guards: &[&Guard], extent: Extent) -> Vec<Verdict> {
    let mut out: Vec<Option<Verdict>> =
        guards.iter().map(|g| obstacle(view, &g.question).map(|(s, why)| Verdict::new(s, why))).collect();
    let open: Vec<usize> = (0..guards.len()).filter(|i| out[*i].is_none()).collect();
    let questions: Vec<Question> = open.iter().map(|i| guards[*i].question.clone()).collect();
    let one = |n: usize, asked: &Asked<'_, '_>| {
        let mut v = verdict(guards[open[n]], asked);
        v.told = Share::told(&v.against, asked.space(), extent);
        v
    };
    for (i, v) in open.iter().zip(judge_all(view, context, &questions, one)) {
        out[*i] = Some(v);
    }
    out.into_iter().flatten().collect()
}

/// Holds one statement against a policy. Every part of the traffic counts,
/// however many there are.
fn verdict(g: &Guard, asked: &Asked<'_, '_>) -> Verdict {
    let mut v = against(g, asked, false);
    // A rule does no harm towards a zone where none of these addresses is. But
    // whoever changes a route should know of it.
    if (!v.against.is_empty() || !v.within.is_empty()) && leaves_open(&g.question) {
        let anywhere = std::mem::replace(&mut v, against(g, asked, true)).against;
        if v.state == GuardState::Holds && g.must == Must::Block && !anywhere.is_empty() {
            v.note = elsewhere(asked.view(), g, &anywhere);
            v.by_route = true;
        }
    }
    if v.state == GuardState::Holds && !v.within.is_empty() {
        let zones = in_words(std::mem::take(&mut v.within).into_iter().collect(), "and");
        let more = format!("Hosts within {zones} reach each other; +same-zone would count that.");
        v.note = if v.note.is_empty() { more } else { format!("{} {more}", v.note) };
    }
    v
}

/// Whether a statement holds, what else there is to say, and the rules that go
/// against it. With `follow`, addresses only count where they live.
fn against(g: &Guard, asked: &Asked<'_, '_>, follow: bool) -> Verdict {
    let found = match g.must {
        Must::Block => asked.allowed(follow),
        Must::Allow => asked.answer(follow),
    };
    let default = |d: &Share| {
        let rule = d.position.and_then(|p| asked.view().rules.get(p as usize));
        rule.filter(|r| r.at.is_some_and(|a| a.section == Section::Default)).map(|r| &**r.name())
    };
    let allows = |d: &Share| d.action.is_some_and(Action::is_allow);
    // Lists and groups that let in only some of what the statement is about,
    // and filters that may let it in.
    let allowed = || found.list.iter().filter(|d| allows(d)).flat_map(|d| &d.parts).map(|p| &p.depends);
    let some = once(allowed().flat_map(|d| &d.only_in));
    let chosen = once(allowed().flat_map(|d| &d.if_selected));
    let mut rules: Vec<Share> =
        found.list.into_iter().filter(|d| allows(d) == (g.must == Must::Block)).collect();
    let mut note = String::new();
    // Hosts of one zone reach each other unless a rule forbids it. That only
    // counts for statements that are about it: those that name a zone on both
    // sides, or addresses that are all in the same.
    let mut within = BTreeSet::new();
    let q = &g.question;
    let strict = g.same_zone || q.from.iter().any(|z| q.to.contains(z));
    // What another router passes on by itself is not for this firewall to
    // decide, nor what is about hosts that are somewhere else.
    let missing = found.nowhere;
    let aside = if strict { Vec::new() } else { asked.passes_by(follow) };
    let why = if !missing.is_empty() {
        let are = if missing.len() == 1 { "is" } else { "are" };
        Some(format!("{} {are} behind none of the zones here.", in_words(missing, "and")))
    } else if !aside.is_empty() {
        let zones = either(aside.iter());
        Some(format!("Both sides are behind {zones} here, so this traffic does not come through."))
    } else {
        None
    };
    if let Some(mut note) = why {
        rules.retain(|d| default(d).is_none());
        if !rules.is_empty() {
            let verb = if g.must == Must::Block { "allow" } else { "block" };
            note += &format!(" {} would {verb} it.", named(&rules));
        }
        return Verdict { by_route: true, ..Verdict::new(GuardState::Elsewhere, note) };
    }
    if !strict {
        rules.iter_mut().for_each(|d| d.parts.retain(|p| !p.depends.passes_by));
        rules.retain(|d| !d.parts.is_empty());
    }
    if g.must == Must::Block && !strict && !asked.is_local(follow) {
        let of = |d: &Share| default(d) == Some("intrazone-default");
        within = once(rules.iter().filter(|d| of(d)).flat_map(|d| &d.parts).flat_map(|p| &p.from));
        rules.retain(|d| !of(d));
    }
    let unclear = match g.must {
        Must::Block => {
            let unclear = !rules.is_empty() && rules.iter().all(Share::is_unsure);
            unclear.then(|| {
                let depends = || rules.iter().flat_map(|d| &d.parts).map(|p| &p.depends);
                let lists = either(depends().flat_map(|d| &d.only_in));
                let filters = either(depends().flat_map(|d| &d.if_selected));
                let rules = named(&rules);
                match (lists.is_empty(), filters.is_empty()) {
                    (_, true) => format!(
                        "{rules} would allow it for whatever is in {lists}. Only the firewall knows whether any of this is."
                    ),
                    (true, false) => format!("{rules} would allow it if {}", selects(&filters)),
                    (false, false) => {
                        format!("{rules} would allow it for whatever is in {lists} if {}", selects(&filters))
                    }
                }
            })
        }
        Must::Allow => {
            // To block what a list of hostile addresses has is not what this is about.
            note = kept_out(&rules).unwrap_or_default();
            rules.iter_mut().for_each(|d| d.parts.retain(|p| p.depends.only_in.is_empty()));
            rules.retain(|d| !d.parts.is_empty());
            let depends = || rules.iter().flat_map(|d| &d.parts).map(|p| &p.depends);
            let by_list = |d: &Depends| d.not_in.iter().any(|l| some.contains(l));
            let by_filter = |d: &Depends| d.unless_selected.iter().any(|f| chosen.contains(f));
            let open = |d: &Depends| !d.if_selected.is_empty() || by_list(d) || by_filter(d);
            let unclear = depends().next().is_some() && depends().all(open);
            unclear.then(|| {
                let lists = either(depends().flat_map(|d| &d.not_in).filter(|l| some.contains(*l)));
                let allowed = depends().flat_map(|d| &d.unless_selected).filter(|f| chosen.contains(*f));
                let allowed = either(allowed);
                let blocked = either(depends().flat_map(|d| &d.if_selected));
                if !blocked.is_empty() {
                    format!("{} would block it if {}", named(&rules), selects(&blocked))
                } else if !allowed.is_empty() {
                    format!("It is allowed if {}", selects(&allowed))
                } else {
                    format!(
                        "It is allowed for whatever is in {lists}. Only the firewall knows whether all of this is."
                    )
                }
            })
        }
    };
    let (state, note) = match (unclear, rules.is_empty(), found.complete) {
        (Some(why), ..) => (GuardState::Unclear, why),
        (None, false, _) => (GuardState::Broken, String::new()),
        (None, true, true) => (GuardState::Holds, note),
        (None, true, false) => {
            (GuardState::Unclear, "The policy is too intricate to rule out an exception.".into())
        }
    };
    Verdict { against: rules, within, ..Verdict::new(state, note) }
}

/// Says which rules keep something out only because it is in some list.
pub(super) fn kept_out<'a>(rules: impl IntoIterator<Item = &'a Share>) -> Option<String> {
    let of = |d: &&Share| d.rule.is_some() && d.parts.iter().any(|p| !p.depends.only_in.is_empty());
    let rules: Vec<&Share> = rules.into_iter().filter(of).collect();
    let lists = either(rules.iter().flat_map(|d| &d.parts).flat_map(|p| &p.depends.only_in));
    let verb = if rules.len() == 1 { "blocks" } else { "block" };
    (!rules.is_empty()).then(|| format!("{} still {verb} whatever is in {lists}.", named(rules)))
}

/// Says that something depends on what a filter selects.
fn selects(filters: &str) -> String {
    format!("the filter {filters} selects the application. Only the firewall knows whether it does.")
}

/// The names of rules at the start of a sentence.
fn named<'a>(rules: impl IntoIterator<Item = &'a Share>) -> String {
    sentence(&in_words(rules.into_iter().map(called).collect(), "and"))
}

/// What a rule is called. One that is only tried out has no place yet that
/// could be linked to.
fn called(d: &Share) -> String {
    d.rule.as_ref().map_or_else(|| "the new rule".to_owned(), |r| format!("‘{}’", r.name))
}

/// Starts a sentence with a capital letter.
fn sentence(text: &str) -> String {
    let mut rest = text.chars();
    rest.next().map_or_else(String::new, |first| first.to_uppercase().chain(rest).collect())
}

/// The names of lists in a sentence.
fn either<'a>(lists: impl Iterator<Item = &'a String>) -> String {
    in_words(once(lists).into_iter().collect(), "or")
}

/// Each name once. Thousands of parts name the same few.
fn once<'a>(names: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    names.collect::<BTreeSet<_>>().into_iter().cloned().collect()
}

/// As many words as somebody still reads, with `last` before the last one.
pub(super) fn in_words(mut words: Vec<String>, last: &str) -> String {
    if words.len() > 4 {
        let more = words.len() - 3;
        words.truncate(3);
        words.push(format!("{} more", grouped(more as u64)));
    }
    match words.pop() {
        Some(end) if words.is_empty() => end,
        Some(end) => format!("{} {last} {end}", words.join(", ")),
        None => String::new(),
    }
}

/// Whether a side names addresses, but not the zone they are in.
fn leaves_open(q: &Question) -> bool {
    q.resident && (q.from.is_empty() && !q.source.is_empty() || q.to.is_empty() && !q.destination.is_empty())
}

/// Says which rules would break a statement if its addresses were elsewhere.
fn elsewhere(view: &PolicyView<'_>, g: &Guard, rules: &[Share]) -> String {
    let q = &g.question;
    let open = |zones: &[String], addresses: &[String]| {
        if zones.is_empty() { addresses.to_vec() } else { Vec::new() }
    };
    let (source, destination) = (open(&q.from, &q.source), open(&q.to, &q.destination));
    let (from, to) = zones_behind(view, &source, &destination);
    // Zones a side of the rules leads to, although nothing of it lives there.
    let stray = |asked: &[String], homes: &[Name], side: fn(&Part) -> &Vec<String>| {
        let zones = rules.iter().flat_map(|d| &d.parts).flat_map(side);
        let zones = zones.filter(|z| !asked.is_empty() && !homes.iter().any(|h| **h == ***z));
        zones.map(|z| &**z).collect::<BTreeSet<&str>>().into_iter().collect::<Vec<_>>().join(", ")
    };
    let sides = [("from", stray(&source, &from, |r| &r.from)), ("to", stray(&destination, &to, |r| &r.to))];
    let sides = sides.iter().filter(|(_, zones)| !zones.is_empty());
    let mut ways = sides.map(|(way, zones)| format!("{way} {zones}")).collect::<Vec<_>>().join(" or ");
    if ways.is_empty() {
        // Some of what the statement names is there, but not what the rules let in.
        ways = "between other zones".into();
    }
    format!("{} would allow it {ways}, but none of these addresses is there.", named(rules))
}

/// Whether a statement is meant for this place.
fn meant(view: &PolicyView<'_>, g: &Guard) -> bool {
    let e = view.estate;
    g.places.is_empty()
        || e.lineage(view.scope).into_iter().any(|s| {
            let s = e.scope(s);
            g.places.iter().any(|p| **p == *s.name || s.label.as_deref() == Some(p))
        })
}

/// Holds every statement against the given places of a configuration. What goes
/// against it is told as far as somebody reads it, or as a `whole`.
pub(crate) fn check_model(
    m: &Model,
    places: &[(String, TargetRef)],
    guards: &[Guard],
    whole: bool,
) -> Vec<GuardResult> {
    let extent = if whole { Extent::WHOLE } else { Extent::SCREEN };
    let of = |(place, target): &(String, TargetRef)| {
        let view = m.target(Some(target)).ok().and_then(|t| PolicyView::new(&m.estate, &t))?;
        let mine: Vec<&Guard> = guards.iter().filter(|g| meant(&view, g)).collect();
        let judged = judge(&view, &m.context, &mine, extent);
        let row = |(g, v): (&Guard, Verdict)| GuardResult {
            guard: g.clone(),
            statement: statement(g),
            place: place.clone(),
            target: target.clone(),
            state: v.state,
            before: None,
            note: v.note,
            against: v.told,
        };
        Some(mine.into_iter().zip(judged).map(row).collect::<Vec<_>>())
    };
    let mut all: Vec<GuardResult> = places.par_iter().filter_map(of).flatten().collect();
    all.sort_by(|a, b| b.state.cmp(&a.state).then_with(|| a.guard.name.cmp(&b.guard.name)));
    all
}

/// What a change does to statements: those that hold no longer, or again, or
/// for other reasons.
pub(crate) fn compare(before: &[GuardResult], mut after: Vec<GuardResult>) -> Vec<GuardResult> {
    after.retain_mut(|a| {
        let was = before.iter().find(|b| b.guard.id == a.guard.id && b.place == a.place);
        a.before = was.map(|b| b.state);
        let news = |b: &GuardResult| b.state != a.state || !a.note.is_empty() && b.note != a.note;
        a.state == GuardState::Broken || was.is_some_and(news)
    });
    after
}

/// What each of several changes to the rules does to statements, and whether
/// that is serious.
pub(crate) fn concerns<'e>(
    guards: &[Guard],
    before: &PolicyView<'e>,
    after: &[PolicyView<'e>],
    context: &Context,
) -> Vec<Vec<(bool, String)>> {
    // What is in the way of a statement is not in the rules.
    let open = |g: &&Guard| meant(before, g) && obstacle(before, &g.question).is_none();
    let mine: Vec<&Guard> = guards.iter().filter(open).collect();
    let questions: Vec<Question> = mine.iter().map(|g| g.question.clone()).collect();
    let judge = |i: usize, each: &[Option<Beside<'_, 'e>>]| concern(mine[i], each);
    let mut out = vec![Vec::new(); after.len()];
    for said in judge_variants(before, after, context, &questions, judge) {
        for (out, said) in out.iter_mut().zip(said) {
            out.extend(said);
        }
    }
    out
}

/// The same for one statement.
fn concern(g: &Guard, changes: &[Option<Beside<'_, '_>>]) -> Vec<Option<(bool, String)>> {
    use GuardState::{Broken, Elsewhere, Holds, Unclear};
    let both =
        |change: &Option<Beside<'_, '_>>| change.as_ref().map(|two| two.each_ref().map(|a| verdict(g, a)));
    let judged: Vec<Option<[Verdict; 2]>> = changes.par_iter().map(both).collect();
    // How it is today for all of its traffic only matters if there is
    // something to say.
    let whole = |asked: &Asked<'_, '_>| verdict(g, &asked.whole());
    let mut today: Option<Verdict> = None;
    let name = &g.name;
    let mut say = |[before, after]: &Beside<'_, '_>, [was, is]: [Verdict; 2]| match is.state {
        Broken | Unclear if !after.has_more(&is.against, &was.against) => None,
        Unclear => Some((false, format!("It may go against the guardrail ‘{name}’. {}", is.note))),
        // One that is broken already must not hide what is added to that.
        Broken if today.get_or_insert_with(|| whole(before)).state == Broken => {
            Some((true, format!("It goes against the guardrail ‘{name}’, which does not hold today either.")))
        }
        Broken => Some((true, format!("It would break the guardrail ‘{name}’."))),
        Holds | Elsewhere if is.note.is_empty() || was.note == is.note => None,
        Holds | Elsewhere => {
            // It is no news if the same can be said of other traffic already.
            let (today, then) = (today.get_or_insert_with(|| whole(before)), whole(after));
            let how = if is.by_route { "holds only by the routes there are" } else { "still holds" };
            let news = matches!(then.state, Holds | Elsewhere) && then.note != today.note;
            news.then(|| (false, format!("The guardrail ‘{name}’ {how}. {}", is.note)))
        }
    };
    changes.iter().zip(judged).map(|(two, judged)| say(two.as_ref()?, judged?)).collect()
}

pub(crate) fn saved(app: &App) -> Result<Vec<Guard>> {
    let mut all: Vec<Guard> = app.store.all("guard")?;
    all.sort_by_key(|g| g.name.to_lowercase());
    Ok(all)
}

// -------------------------------------------------------------- statements ---

/// Splits a line into words. Quotes keep a name with blanks together.
fn words(text: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted) = (Vec::new(), String::new(), false);
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

fn list(text: &str) -> Vec<String> {
    text.split(',').map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

/// `10.0.0.0/8:443,8443/tcp` as addresses and ports.
fn split_ports(word: &str) -> Result<(&str, Vec<String>), String> {
    let (address, ports) = match word.strip_prefix('[').and_then(|w| w.split_once(']')) {
        Some((a, rest)) => (a, rest.strip_prefix(':')),
        None if word.matches(':').count() == 1 => {
            word.split_once(':').map_or((word, None), |(a, p)| (a, Some(p)))
        }
        None => (word, None),
    };
    let Some(ports) = ports.filter(|p| *p != "any") else { return Ok((address, Vec::new())) };
    let (ports, protocol) = ports.split_once('/').unwrap_or((ports, "tcp"));
    let good = |p: &String| p.split('-').all(|n| n.parse::<u16>().is_ok());
    let ports = list(ports);
    if ports.is_empty() || !ports.iter().all(good) || !matches!(protocol, "tcp" | "udp") {
        return Err(format!("‘{word}’ should end with ports, such as :443 or :53/udp"));
    }
    Ok((address, ports.into_iter().map(|p| format!("{protocol}/{p}")).collect()))
}

/// Reads a statement such as
/// `Visitors stay out: block zone guest -> 10.0.0.0/8 # agreed in March`.
///
/// `except` leaves addresses out, as in `block any except SRV-Mail -> any:25`.
/// After the destination come applications, then `service` with names or ports,
/// then `+same-zone` to count what the default rule allows within a zone, and
/// `+forged` to count sources that do not live in the zone they come from.
pub fn read_statement(line: &str) -> Result<Guard, String> {
    let (line, reason) = match line.split_once(" #") {
        Some((l, r)) => (l.trim(), r.trim()),
        None => (line.trim(), ""),
    };
    let verbs = [("block ", Must::Block), ("allow ", Must::Allow)];
    let starts = |text: &str| {
        verbs.iter().find(|(v, _)| text.starts_with(v)).map(|(v, m)| (text[v.len()..].to_owned(), *m))
    };
    let (name, (rest, must)) = match starts(line) {
        Some(found) => (line, found),
        None => line
            .match_indices(": ")
            .find_map(|(i, _)| Some((&line[..i], starts(line[i + 2..].trim_start())?)))
            .ok_or("A statement says ‘block’ or ‘allow’, such as: block zone guest -> 10.0.0.0/8")?,
    };
    let (from, to) =
        rest.split_once("->").ok_or("A statement needs an arrow between source and destination")?;
    let mut q = Question { resident: true, ..Question::default() };
    let mut same_zone = false;
    let mut from = words(from).into_iter();
    while let Some(w) = from.next() {
        match w.as_str() {
            "zone" => q.from.extend(list(&from.next().ok_or("Which zone?")?)),
            "user" => q.users.extend(list(&from.next().ok_or("Which user?")?)),
            "except" => q.source_except.extend(list(&from.next().ok_or("Except what?")?)),
            "any" => {}
            _ => q.source.extend(list(&w)),
        }
    }
    let mut to = words(to).into_iter();
    let mut placed = false;
    while let Some(w) = to.next() {
        if let Some(flag) = w.strip_prefix('+') {
            match flag {
                "same-zone" => same_zone = true,
                "forged" => q.resident = false,
                _ => return Err(format!("‘{w}’ is not known. There are +same-zone and +forged")),
            }
        } else if w == "service" {
            q.services.extend(list(&to.next().ok_or("Which service?")?));
            placed = true;
        } else if w == "except" {
            q.destination_except.extend(list(&to.next().ok_or("Except what?")?));
            placed = true;
        } else if w == "zone" && !placed {
            let (zones, ports) = split_ports(&to.next().ok_or("Which zone?")?).map(|(z, p)| (list(z), p))?;
            q.to.extend(zones);
            q.services.extend(ports);
        } else if !placed
            && (q.to.is_empty() || w.contains(['.', '/']) || w.starts_with("any") || w.contains(':'))
        {
            let (address, ports) = split_ports(&w)?;
            if address != "any" {
                q.destination.extend(list(address));
            }
            q.services.extend(ports);
            placed = true;
        } else {
            q.applications.extend(list(&w));
            placed = true;
        }
    }
    if q.from.is_empty()
        && q.source.is_empty()
        && q.to.is_empty()
        && q.destination.is_empty()
        && q.services.is_empty()
        && q.applications.is_empty()
    {
        return Err("This statement is about all traffic there is".into());
    }
    if must == Must::Allow && q.services.is_empty() && !q.applications.is_empty() {
        q.services.push("application-default".into());
    }
    Ok(Guard {
        id: String::new(),
        name: name.trim().to_owned(),
        reason: reason.to_owned(),
        must,
        question: q,
        places: Vec::new(),
        same_zone,
        changed_at: 0,
    })
}

/// The statement in the form [`read_statement`] reads, without its name.
pub fn statement(g: &Guard) -> String {
    let q = &g.question;
    let join = |l: &[String]| {
        let all = l.join(",");
        if all.contains(' ') { format!("\"{all}\"") } else { all }
    };
    let mut out = String::from(if g.must == Must::Block { "block" } else { "allow" });
    let mut say = |word: &str, l: &[String]| {
        if !l.is_empty() {
            out.push_str(&format!(" {word}{}", join(l)));
        }
    };
    say("user ", &q.users);
    say("zone ", &q.from);
    say("", &q.source);
    if q.from.is_empty() && q.source.is_empty() {
        out.push_str(" any");
    }
    if !q.source_except.is_empty() {
        out.push_str(&format!(" except {}", join(&q.source_except)));
    }
    out.push_str(" ->");
    if !q.to.is_empty() {
        out.push_str(&format!(" zone {}", join(&q.to)));
    }
    let of = |protocol: &str| -> Vec<&str> {
        q.services.iter().filter_map(|s| s.strip_prefix(protocol)?.strip_prefix('/')).collect()
    };
    let (tcp, udp) = (of("tcp"), of("udp"));
    let ports = match (tcp.is_empty(), udp.is_empty()) {
        (false, true) => format!(":{}", tcp.join(",")),
        (true, false) => format!(":{}/udp", udp.join(",")),
        _ => String::new(),
    };
    // Ports of two protocols do not fit behind one address.
    let both = !tcp.is_empty() && !udp.is_empty();
    let implied = g.must == Must::Allow && !q.applications.is_empty();
    let address = if q.destination.is_empty() { "any".to_owned() } else { join(&q.destination) };
    let address =
        if address.matches(':').count() > 1 && !ports.is_empty() { format!("[{address}]") } else { address };
    if q.to.is_empty() || !q.destination.is_empty() || !ports.is_empty() {
        out.push_str(&format!(" {address}{ports}"));
    }
    if !q.destination_except.is_empty() {
        out.push_str(&format!(" except {}", join(&q.destination_except)));
    }
    for a in &q.applications {
        out.push_str(&format!(" {}", join(std::slice::from_ref(a))));
    }
    let port = |s: &str| s.starts_with("tcp/") || s.starts_with("udp/");
    let named = q.services.iter().filter(|s| match s.as_str() {
        "any" => false,
        "application-default" => !implied,
        s => both || !port(s),
    });
    let named: Vec<String> = named.cloned().collect();
    if !named.is_empty() {
        out.push_str(&format!(" service {}", join(&named)));
    }
    if g.same_zone {
        out.push_str(" +same-zone");
    }
    if !q.resident {
        out.push_str(" +forged");
    }
    out
}

/// Statements in the form [`read_statements`] reads.
pub fn write_statements(guards: &[Guard]) -> String {
    // Those for every place come first, because no place is named before them.
    let mut places: BTreeMap<&[String], Vec<&Guard>> = BTreeMap::new();
    for g in guards {
        places.entry(&g.places).or_default().push(g);
    }
    let mut out = String::new();
    for (names, all) in places {
        if !names.is_empty() {
            let gap = if out.is_empty() { "" } else { "\n" };
            out.push_str(&format!("{gap}[{}]\n", names.join(", ")));
        }
        for g in all {
            let said = statement(g);
            if g.name != said {
                out.push_str(&format!("{}: ", g.name));
            }
            out.push_str(&said);
            let reason: Vec<&str> = g.reason.split_whitespace().collect();
            if !reason.is_empty() {
                out.push_str(&format!(" # {}", reason.join(" ")));
            }
            out.push('\n');
        }
    }
    out
}

/// Reads a file of statements, one per line. `[Headquarters]` alone on a line
/// says where the statements after it apply.
pub fn read_statements(text: &str) -> Result<Vec<Guard>, String> {
    let mut places = Vec::new();
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(names) =
            line.strip_prefix('[').and_then(|l| l.strip_suffix(']')).filter(|_| !line.contains("->"))
        {
            places = list(names);
            continue;
        }
        let mut g = read_statement(line).map_err(|e| format!("Line {}: {e}", i + 1))?;
        g.places.clone_from(&places);
        out.push(g);
    }
    Ok(out)
}

// ---------------------------------------------------------------- requests ---

pub async fn all(call: &Call, _: Nothing) -> Result<Vec<Guard>> {
    saved(&call.app)
}

pub async fn save(call: &Call, mut g: Guard) -> Result<Guard> {
    g.name = g.name.trim().to_owned();
    if g.name.is_empty() {
        g.name = statement(&g);
    }
    let q = &g.question;
    let lists = [&q.from, &q.to, &q.source, &q.destination, &q.applications, &q.services, &q.users];
    if lists.iter().all(|l| l.iter().all(|v| v == "any")) {
        return Err(Fault::input("Say which traffic this is about"));
    }
    if g.id.is_empty() {
        g.id = new_id("g");
    }
    g.changed_at = now();
    call.store.put("guard", &g.id, &g)?;
    call.record("guard.save", &g.name, &statement(&g), "ok");
    Ok(g)
}

pub async fn remove(call: &Call, id: String) -> Result<Nothing> {
    let g: Guard = call
        .store
        .get("guard", &id)?
        .ok_or_else(|| Fault::missing("This guardrail does not exist any more"))?;
    call.store.remove("guard", &id)?;
    call.record("guard.remove", &g.name, &statement(&g), "ok");
    Ok(Nothing {})
}

/// Every statement as text.
pub async fn write(call: &Call, _: Nothing) -> Result<String> {
    Ok(write_statements(&saved(&call.app)?))
}

/// Makes a text the whole truth: what is not in it is deleted. Statements
/// keep their identity by their name.
pub async fn replace(call: &Call, text: String) -> Result<Vec<Guard>> {
    let mut old = saved(&call.app)?;
    let new = read_statements(&text).map_err(Fault::input)?;
    for mut g in new {
        let name = if g.name.is_empty() { statement(&g) } else { g.name.clone() };
        if let Some(i) = old.iter().position(|o| o.name == name) {
            let was = old.swap_remove(i);
            g.id.clone_from(&was.id);
            g.changed_at = was.changed_at;
            g.name = name;
            if g == was {
                continue;
            }
        }
        save(call, g).await?;
    }
    for gone in old {
        remove(call, gone.id).await?;
    }
    saved(&call.app)
}

/// Understands statements written as text. Nothing is saved.
pub async fn read(_: &Call, text: String) -> Result<Vec<Guard>> {
    read_statements(&text).map_err(Fault::input)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct GuardCheck {
    pub on: On,
    /// Every device group or virtual system, not just the one that is open.
    pub everywhere: bool,
    /// Instead of those that are saved.
    #[serde(default)]
    pub guards: Option<Vec<Guard>>,
    /// All traffic that goes against a statement, with every name in it.
    #[serde(default)]
    pub whole: Option<bool>,
}

pub async fn check(call: &Call, q: GuardCheck) -> Result<Vec<GuardResult>> {
    let whole = q.whole.unwrap_or_default();
    let guards = match q.guards {
        Some(g) => g,
        None => saved(&call.app)?,
    };
    let m = call.app.model(&q.on).await?;
    call.work(move || {
        let places = if q.everywhere {
            super::change::all_places(&m)
        } else {
            vec![super::change::place(&m, q.on.target.as_ref())?]
        };
        Ok(check_model(&m, &places, &guards, whole))
    })
    .await
}

/// Holds every statement against a configuration that was just read. Returns
/// those that held in the one before it.
pub(crate) async fn after_change(
    app: &Arc<App>,
    source: &str,
    before: i64,
    after: i64,
) -> Result<Vec<GuardResult>> {
    let guards = saved(app)?;
    if guards.is_empty() {
        return Ok(Vec::new());
    }
    let on = |id| On { source: source.to_owned(), snapshot: Some(id), target: None };
    let (old, new) = (app.model(&on(before)).await?, app.model(&on(after)).await?);
    Call::own(app)
        .work(move || {
            let was = check_model(&old, &super::change::all_places(&old), &guards, false);
            let is = check_model(&new, &super::change::all_places(&new), &guards, false);
            let mut out = compare(&was, is);
            out.retain(|g| g.state == GuardState::Broken && g.before != Some(GuardState::Broken));
            Ok(out)
        })
        .await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn statements_are_read_and_written() {
        let g =
            read_statement("Visitors stay out: block zone guest -> 10.0.0.0/8 # agreed in March").unwrap();
        assert_eq!(
            (g.name.as_str(), g.reason.as_str(), g.must),
            ("Visitors stay out", "agreed in March", Must::Block)
        );
        assert_eq!(
            (g.question.from, g.question.destination),
            (vec!["guest".to_owned()], vec!["10.0.0.0/8".to_owned()])
        );
        for text in [
            "block zone guest -> 10.0.0.0/8",
            "block any -> any:445,3389,8000-8100",
            "block 10.1.0.0/16,10.2.0.0/16 -> zone dmz any:53/udp",
            "allow user known-user zone inside -> zone outside ssl web-browsing",
            "block any -> [2001:db8::/32]:443",
            "block zone guest -> 2001:db8::/32",
            "block zone \"guest wifi\" -> zone \"data center\"",
            "allow 10.1.1.5 -> SRV-Web:443",
            "block any -> 10.1.1.5 service tcp/53,udp/53",
            "block any except SRV-Mail,10.1.1.9 -> zone outside any:25",
            "block zone guest except 10.9.9.9 -> 10.0.0.0/8 except 10.1.1.53 ssl",
            "block zone guest -> zone inside except 10.1.1.53 dns",
            "block any -> zone dmz ssl service \"SVC Web\" +same-zone",
            "block 10.1.0.0/16 -> any dns service application-default +forged",
        ] {
            let g = read_statement(text).unwrap();
            assert_eq!(statement(&g), text, "{:?}", g.question);
            assert_eq!(read_statement(&statement(&g)).unwrap().question, g.question);
        }
        let ipv6 = read_statement("block any -> [2001:db8::/32]:443").unwrap().question;
        assert_eq!(
            (ipv6.destination, ipv6.services),
            (vec!["2001:db8::/32".to_owned()], vec!["tcp/443".to_owned()])
        );
        for bad in [
            "",
            "guests -> any",
            "block guest",
            "block any -> any",
            "block any -> any:http",
            "block any -> 10.0.0.1:53/icmp",
            "block zone -> any",
            "block any -> 10.0.0.1 +somehow",
            "block any -> 10.0.0.1 service",
            "block any except -> 10.0.0.1",
        ] {
            assert!(read_statement(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn files_name_their_places() {
        let text = "# all\nblock any -> any:23\n\n[Headquarters, Branches]\nblock zone guest -> 10.0.0.0/8\n[]\nblock any -> any:21\n";
        let all = read_statements(text).unwrap();
        assert_eq!(all.iter().map(|g| g.places.len()).collect::<Vec<_>>(), [0, 2, 0]);
        assert!(read_statements("block any -> any:23\nnonsense").unwrap_err().starts_with("Line 2"));

        let text = "block any -> any:21\nNo telnet: block any -> any:23 # clear text\n\n\
            [Headquarters, Branches]\nblock zone guest -> 10.0.0.0/8\n";
        assert_eq!(write_statements(&read_statements(text).unwrap()), text);
    }
}
