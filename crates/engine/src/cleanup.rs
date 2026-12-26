//! Removing rules and objects that no longer do anything, with proof.
//!
//! Two rules can each be redundant because of the other. The plan therefore
//! removes one rule at a time and asks again, then compares the policy before
//! and after as a whole. A rule in a device group must be dead in every group
//! below it as well.

use crate::analysis::{Outline, Standing, assess, assess_within};
use crate::audit::ObjectLink;
use crate::compile::{Context, Inactive, Policy, compile};
use crate::diff::compare;
use crate::space::Space;
use crate::trace::RuleLink;
use crate::view::{PolicyView, Target};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_estate::{
    Estate, ObjectKey, ObjectKind, PolicyKind, Referrer, RuleRef, ScopeId, Section, XrefIndex, quote,
    set_commands, set_path,
};
use vertex_xml::{NodeId, NodeRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct CleanupOptions {
    pub shadowed: bool,
    pub redundant: bool,
    pub expired: bool,
    pub disabled: bool,
    pub objects: bool,
    /// Switch rules off instead of deleting them.
    pub disable_only: bool,
}

impl Default for CleanupOptions {
    fn default() -> Self {
        Self {
            shadowed: true,
            redundant: true,
            expired: true,
            disabled: false,
            objects: true,
            disable_only: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CleanupReason {
    Shadowed,
    Redundant,
    Expired,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CleanupRule {
    pub rule: RuleLink,
    pub reason: CleanupReason,
}

/// A rule that looked removable on its own but is needed once others go.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub rule: RuleLink,
    pub why: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPlan {
    pub rules: Vec<CleanupRule>,
    pub objects: Vec<ObjectLink>,
    pub kept: Vec<Kept>,
    /// Rules that do nothing here either, but are written in a place that this
    /// plan does not touch.
    pub elsewhere: Vec<CleanupRule>,
    /// Rules without effect that a firewall has from Panorama. They can only go
    /// there.
    pub pushed: Vec<CleanupRule>,
    pub commands: Vec<String>,
    /// Commands that put everything back.
    pub rollback: Vec<String>,
    /// The policy before and after was compared and no session changes.
    pub proven: bool,
    /// Policies the proof covers.
    pub checked: Vec<String>,
}

/// One policy a removal has to leave unchanged.
struct Affected<'e> {
    name: String,
    view: PolicyView<'e>,
    space: Space,
    before: Policy,
    after: Policy,
    /// Bounds of the rules in `after`.
    outlines: Vec<Outline>,
    /// Where each rule stands in the view.
    places: FxHashMap<RuleRef, usize>,
}

impl Affected<'_> {
    /// How a rule stands here now, if this policy has it.
    fn standing(&self, at: RuleRef) -> Option<Standing> {
        let i = *self.places.get(&at)?;
        Some(assess_within(&self.after, &self.space, &self.outlines, i))
    }

    fn remove(&mut self, at: RuleRef) {
        if let Some(i) = self.places.get(&at) {
            self.after.rules[*i].cubes.clear();
            self.outlines[*i] = Outline::of(&[]);
        }
    }
}

/// Plans the removal of dead rules written in `scopes`.
pub fn plan_cleanup(
    estate: &Estate,
    scopes: &[ScopeId],
    context: &Context,
    xref: &XrefIndex,
    options: &CleanupOptions,
    keep: &FxHashSet<RuleRef>,
) -> CleanupPlan {
    let below = estate.scopes.iter().filter(|s| {
        let up = estate.lineage(s.id);
        scopes.iter().any(|x| up.contains(x))
    });
    let mut affected: Vec<Affected<'_>> = below
        .collect::<Vec<_>>()
        .par_iter()
        .filter_map(|s| {
            let view = PolicyView::new(estate, &Target::Scope(s.id))?;
            let (space, mut policies) = compile(&[&view], context);
            let before = policies.swap_remove(0);
            let places = view.rules.iter().enumerate().filter_map(|(i, r)| Some((r.at?, i))).collect();
            Some(Affected {
                name: s.name.to_string(),
                view,
                space,
                after: before.clone(),
                outlines: Outline::all(&before),
                before,
                places,
            })
        })
        .collect();

    let mut rules = Vec::new();
    let mut kept = Vec::new();
    let mut elsewhere = Vec::new();
    let mut pushed = Vec::new();
    let mut gone: FxHashSet<RuleRef> = FxHashSet::default();
    // A place decides which of its rules to look at; those below it can object.
    for &scope in scopes {
        let Some(main) = affected.iter().find(|a| a.view.scope == scope) else { continue };
        let standings = assess(&main.after, &main.space);
        let found = main.view.rules.iter().enumerate();
        let found: Vec<(RuleRef, CleanupReason, String)> = found
            .filter_map(|(i, r)| {
                let at = r.at.filter(|a| a.section != Section::Default && !gone.contains(a))?;
                let reason = match (&standings[i], &main.before.rules[i].inactive) {
                    (_, Some(Inactive::Disabled)) if options.disabled => CleanupReason::Disabled,
                    (_, Some(Inactive::Expired(_))) if options.expired => CleanupReason::Expired,
                    (Standing::Shadowed { .. }, _) if options.shadowed => CleanupReason::Shadowed,
                    (Standing::Redundant { .. }, _) if options.redundant => CleanupReason::Redundant,
                    _ => return None,
                };
                (!keep.contains(&at)).then(|| (at, reason, r.name().to_string()))
            })
            .collect();
        for (at, reason, name) in found {
            let link = RuleLink { policy: PolicyKind::Security, at, name };
            if rule_node(estate, at).is_some_and(|n| estate.is_pushed(n.id())) {
                pushed.push(CleanupRule { rule: link, reason });
                continue;
            }
            if at.scope != scope {
                if !scopes.contains(&at.scope) {
                    elsewhere.push(CleanupRule { rule: link, reason });
                }
                continue;
            }
            let objection = affected.iter().find_map(|a| match a.standing(at)? {
                Standing::Needed { .. } => Some(match a.view.scope == scope {
                    true => "Needed once the other rules are gone.".to_owned(),
                    false => format!("Still needed in {}.", a.name),
                }),
                Standing::Undecided => Some("Too complex to prove either way.".to_owned()),
                _ => None,
            });
            if let Some(why) = objection {
                kept.push(Kept { rule: link, why });
                continue;
            }
            for a in &mut affected {
                a.remove(at);
            }
            gone.insert(at);
            rules.push(CleanupRule { rule: link, reason });
        }
    }
    // Some of these may be needed now that others are gone.
    for list in [&mut elsewhere, &mut pushed] {
        list.retain(|r| {
            affected
                .iter()
                .filter(|a| scopes.contains(&a.view.scope))
                .any(|a| a.standing(r.rule.at).is_some_and(|s| !matches!(s, Standing::Needed { .. })))
        });
    }
    let proven = affected.par_iter().all(|a| compare(&a.before, &a.after, &a.space).is_equivalent());

    let mut commands = Vec::new();
    let mut rollback = Vec::new();
    let mut lists: FxHashMap<NodeId, FxHashMap<NodeId, Option<&str>>> = FxHashMap::default();
    for r in &rules {
        let Some(node) = rule_node(estate, r.rule.at) else { continue };
        let path = set_path(node).join(" ");
        if options.disable_only {
            if r.reason != CleanupReason::Disabled {
                commands.push(format!("set {path} disabled yes"));
                rollback.push(format!("set {path} disabled no"));
            }
            continue;
        }
        commands.push(format!("delete {path}"));
        rollback.extend(restore(node, &mut lists));
    }
    // Objects can only go once the rules that name them have gone.
    let objects = match options.objects && !options.disable_only {
        true => unused(estate, scopes, xref, &gone),
        false => Vec::new(),
    };
    let mut objects_back = Vec::new();
    for key in &objects {
        if let Some(node) = estate.object_node(key).and_then(|n| estate.node(n)) {
            commands.push(format!("delete {}", set_path(node).join(" ")));
            objects_back.push(set_commands(node));
        }
    }
    // Members have to exist again before the groups and rules that name them.
    let rollback = objects_back.into_iter().rev().flatten().chain(rollback).collect();
    CleanupPlan {
        rules,
        objects: objects.iter().map(ObjectLink::from).collect(),
        kept,
        elsewhere,
        pushed,
        commands,
        rollback,
        proven,
        checked: affected.iter().map(|a| a.name.clone()).collect(),
    }
}

/// Where a security rule is written.
pub fn rule_node(estate: &Estate, at: RuleRef) -> Option<NodeRef<'_>> {
    let scope = estate.scope(at.scope);
    let list = match at.section {
        Section::Pre => &scope.pre.security,
        Section::Local => &scope.local.security,
        Section::Post => &scope.post.security,
        Section::Default => &scope.defaults,
    };
    estate.written(&list.get(at.index as usize)?.meta)
}

/// Commands that recreate a rule where it was. `lists` remembers which rule
/// stands before each other one.
fn restore<'e>(
    node: NodeRef<'e>,
    lists: &mut FxHashMap<NodeId, FxHashMap<NodeId, Option<&'e str>>>,
) -> Vec<String> {
    let mut out = set_commands(node);
    let path = set_path(node).join(" ");
    let before = node.parent().and_then(|p| {
        let list = lists.entry(p.id()).or_insert_with(|| {
            let mut last = None;
            p.entries().map(|e| (e.id(), std::mem::replace(&mut last, e.name()))).collect()
        });
        list.get(&node.id()).copied().flatten()
    });
    out.push(match before {
        Some(name) => format!("move {path} after {}", quote(name)),
        None => format!("move {path} top"),
    });
    out
}

/// Objects of these scopes that nothing uses once `gone` is removed, ordered
/// so that each can be deleted after the ones before it.
fn unused(
    estate: &Estate,
    scopes: &[ScopeId],
    xref: &XrefIndex,
    gone: &FxHashSet<RuleRef>,
) -> Vec<ObjectKey> {
    let all = scopes.iter().flat_map(|s| estate.objects(*s)).map(|o| o.key);
    let here = |k: &ObjectKey| estate.object_node(k).is_none_or(|n| !estate.is_pushed(n));
    let all: Vec<ObjectKey> = all.filter(|k| k.kind != ObjectKind::Tag && here(k)).collect();
    let number: FxHashMap<&ObjectKey, usize> = all.iter().enumerate().map(|(i, k)| (k, i)).collect();
    // How much still names each of them, and which others each of them names.
    let mut users = vec![0_usize; all.len()];
    let mut names: Vec<Vec<usize>> = vec![Vec::new(); all.len()];
    for (i, key) in all.iter().enumerate() {
        for u in xref.usages(key) {
            match &u.by {
                Referrer::Rule { policy: PolicyKind::Security, rule } if gone.contains(rule) => {}
                Referrer::Object(user) if user == key => {}
                by => {
                    users[i] += 1;
                    if let Referrer::Object(user) = by
                        && let Some(user) = number.get(user)
                    {
                        names[*user].push(i);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut free: Vec<usize> = (0..all.len()).filter(|i| users[*i] == 0).collect();
    while !free.is_empty() {
        let mut next = Vec::new();
        for i in free {
            for named in &names[i] {
                users[*named] -= 1;
                if users[*named] == 0 {
                    next.push(*named);
                }
            }
            out.push(all[i].clone());
        }
        next.sort_unstable();
        free = next;
    }
    out
}
