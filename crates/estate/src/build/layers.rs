//! One configuration made of several, the way a template stack puts them
//! together: settings of every template count, and where two of them set the
//! same thing, the higher one does.

use rustc_hash::FxHashMap;
use std::str::FromStr;
use vertex_xml::{NodeId, NodeRef};

/// The same place in every layer that has it, the one that counts most first.
/// There is always at least one.
#[derive(Clone)]
pub(super) struct Layered<'a>(Vec<NodeRef<'a>>);

impl<'a> Layered<'a> {
    pub(super) fn new(layers: impl IntoIterator<Item = NodeRef<'a>>) -> Option<Self> {
        let layers: Vec<NodeRef<'a>> = layers.into_iter().collect();
        (!layers.is_empty()).then_some(Self(layers))
    }

    pub(super) fn top(&self) -> NodeRef<'a> {
        self.0[0]
    }

    pub(super) fn id(&self) -> NodeId {
        self.top().id()
    }

    pub(super) fn name(&self) -> Option<&'a str> {
        self.top().name()
    }

    pub(super) fn at(&self, path: &str) -> Option<Self> {
        Self::new(self.0.iter().filter_map(|n| n.at(path)))
    }

    pub(super) fn text_at(&self, path: &str) -> Option<&'a str> {
        self.0.iter().find_map(|n| n.text_at(path))
    }

    pub(super) fn flag(&self, path: &str) -> bool {
        self.text_at(path) == Some("yes")
    }

    pub(super) fn parse_at<T: FromStr>(&self, path: &str) -> Option<T> {
        self.text_at(path)?.trim().parse().ok()
    }

    /// Which of several settings that exclude each other is made.
    pub(super) fn choice(&self, tags: &[&'static str]) -> Option<(&'static str, Self)> {
        let made = |n: &NodeRef<'a>| tags.iter().copied().find(|t| n.child(t).is_some());
        let tag = self.0.iter().find_map(made)?;
        Some((tag, self.at(tag)?))
    }

    /// The entries of a list, those with one name put together.
    pub(super) fn entries(&self) -> Vec<Self> {
        let mut out: Vec<Self> = Vec::new();
        let mut at: FxHashMap<&str, usize> = FxHashMap::default();
        for n in self.0.iter().flat_map(|n| n.entries()) {
            let i = *at.entry(n.name().unwrap_or_default()).or_insert(out.len());
            match out.get_mut(i) {
                Some(known) => known.0.push(n),
                None => out.push(Self(vec![n])),
            }
        }
        out
    }

    /// The entries of a list somewhere below.
    pub(super) fn entries_at(&self, path: &str) -> Vec<Self> {
        self.at(path).map(|n| n.entries()).unwrap_or_default()
    }

    pub(super) fn members_at(&self, path: &str) -> Vec<&'a str> {
        let mut out: Vec<&str> = Vec::new();
        for m in self.0.iter().flat_map(|n| n.members_at(path)) {
            if !out.contains(&m) {
                out.push(m);
            }
        }
        out
    }

    /// Everything directly below, elements with one tag put together.
    pub(super) fn children(&self) -> Vec<(&'a str, Self)> {
        let mut out: Vec<(&str, Self)> = Vec::new();
        for n in self.0.iter().flat_map(|n| n.children()) {
            match out.iter_mut().find(|(tag, _)| *tag == n.tag()) {
                Some((_, known)) => known.0.push(n),
                None => out.push((n.tag(), Self(vec![n]))),
            }
        }
        out
    }

    pub(super) fn text(&self) -> &'a str {
        self.top().text()
    }
}
