use crate::{NodeId, NodeRef};
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeKind {
    Added,
    Removed,
    Modified,
    Moved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    /// A whole element appeared or disappeared.
    Subtree,
    /// A leaf's text changed.
    Value { before: String, after: String },
    /// An unordered `member` list gained or lost items.
    Members { added: Vec<String>, removed: Vec<String> },
    /// An ordered entry changed position. Positions are zero-based.
    Position { before: usize, after: usize },
}

/// One difference between two documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    /// Node in the older document, absent for additions.
    pub before: Option<NodeId>,
    /// Node in the newer document, absent for removals.
    pub after: Option<NodeId>,
    pub detail: Detail,
}

/// Lists what must change to turn `old` into `new`.
///
/// Subtree hashes let unchanged regions be skipped without visiting them, so the
/// cost follows the size of the change rather than the size of the configuration.
/// Order is reported only where it carries meaning: between rules.
pub fn diff(old: NodeRef<'_>, new: NodeRef<'_>) -> Vec<Change> {
    let mut out = Vec::new();
    walk(old, new, &mut out);
    out
}

type Key<'a> = (&'a str, &'a str, usize);

/// Siblings are matched by tag and name; repeated anonymous tags by position.
fn keyed<'a>(node: NodeRef<'a>) -> Vec<(Key<'a>, NodeRef<'a>)> {
    let mut seen: FxHashMap<(&str, &str), usize> = FxHashMap::default();
    node.children()
        .map(|c| {
            let id = (c.tag(), c.name().unwrap_or_default());
            let nth = seen.entry(id).or_default();
            let key = (id.0, id.1, *nth);
            *nth += 1;
            (key, c)
        })
        .collect()
}

fn is_member_list(node: NodeRef<'_>) -> bool {
    node.has_children() && node.children().all(|c| c.tag() == "member")
}

fn walk(old: NodeRef<'_>, new: NodeRef<'_>, out: &mut Vec<Change>) {
    if old.hash() == new.hash() {
        return;
    }
    let (before, after) = (Some(old.id()), Some(new.id()));
    let modified = |detail| Change { kind: ChangeKind::Modified, before, after, detail };

    let lists = is_member_list(old) || is_member_list(new);
    if lists && (!old.has_children() || is_member_list(old)) && (!new.has_children() || is_member_list(new)) {
        let a: FxHashSet<&str> = old.members().collect();
        let b: FxHashSet<&str> = new.members().collect();
        let pick = |from: NodeRef<'_>, not_in: &FxHashSet<&str>| {
            from.members().filter(|m| !not_in.contains(m)).map(str::to_owned).collect::<Vec<_>>()
        };
        let (added, removed) = (pick(new, &a), pick(old, &b));
        if !added.is_empty() || !removed.is_empty() {
            out.push(modified(Detail::Members { added, removed }));
        }
        return;
    }
    if old.text() != new.text() {
        out.push(modified(Detail::Value { before: old.text().to_owned(), after: new.text().to_owned() }));
    }
    if !old.has_children() && !new.has_children() {
        return;
    }

    let (a, b) = (keyed(old), keyed(new));
    let in_new: FxHashMap<Key<'_>, (usize, NodeRef<'_>)> =
        b.iter().enumerate().map(|(i, (k, n))| (*k, (i, *n))).collect();
    let mut matched = vec![false; b.len()];
    let mut order = Vec::new();
    for (key, node) in &a {
        match in_new.get(key) {
            Some((at, other)) => {
                matched[*at] = true;
                order.push((*at, *node, *other));
                walk(*node, *other, out);
            }
            None => out.push(Change {
                kind: ChangeKind::Removed,
                before: Some(node.id()),
                after: None,
                detail: Detail::Subtree,
            }),
        }
    }
    for ((_, node), hit) in b.iter().zip(&matched) {
        if !hit {
            out.push(Change {
                kind: ChangeKind::Added,
                before: None,
                after: Some(node.id()),
                detail: Detail::Subtree,
            });
        }
    }
    if new.tag() == "rules" {
        report_moves(&order, &a, out);
    }
}

/// Reports the smallest set of entries that explains a reordering: everything
/// outside one longest increasing subsequence of new positions.
fn report_moves(
    order: &[(usize, NodeRef<'_>, NodeRef<'_>)],
    old: &[(Key<'_>, NodeRef<'_>)],
    out: &mut Vec<Change>,
) {
    if order.windows(2).all(|w| w[0].0 < w[1].0) {
        return;
    }
    let mut tails: Vec<usize> = Vec::new();
    let mut back = vec![usize::MAX; order.len()];
    for (i, (pos, ..)) in order.iter().enumerate() {
        let at = tails.partition_point(|&t| order[t].0 < *pos);
        if at > 0 {
            back[i] = tails[at - 1];
        }
        if at == tails.len() {
            tails.push(i);
        } else {
            tails[at] = i;
        }
    }
    let mut keep = vec![false; order.len()];
    let mut at = tails.last().copied().unwrap_or(usize::MAX);
    while at != usize::MAX {
        keep[at] = true;
        at = back[at];
    }
    let old_pos: FxHashMap<NodeId, usize> = old.iter().enumerate().map(|(i, (_, n))| (n.id(), i)).collect();
    for ((after, a, b), kept) in order.iter().zip(keep) {
        if !kept {
            out.push(Change {
                kind: ChangeKind::Moved,
                before: Some(a.id()),
                after: Some(b.id()),
                detail: Detail::Position {
                    before: old_pos.get(&a.id()).copied().unwrap_or(0),
                    after: *after,
                },
            });
        }
    }
}
