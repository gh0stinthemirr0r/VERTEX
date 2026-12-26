//! An editable XML tree, for configurations that change while the lab runs.
//!
//! Paths separate steps with `/` and name entries in brackets, as in
//! `zone/[inside]/network/layer3`. The XPath form the API uses works too.

use std::fmt::Write;
use vertex_xml::{NodeRef, escape};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Node {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    tag: String,
    name: Option<String>,
    text: Option<String>,
}

/// Reads either path form. Names may contain slashes.
pub fn steps(path: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let mut rest = path.trim().trim_start_matches('/');
    while !rest.is_empty() {
        let end = rest.find(['/', '[']).unwrap_or(rest.len());
        let tag = &rest[..end];
        rest = &rest[end..];
        let mut step = Step { tag: tag.to_owned(), name: None, text: None };
        if let Some(inner) = rest.strip_prefix('[') {
            let close = closing(inner);
            let test = &inner[..close];
            rest = inner.get(close + 1..).unwrap_or_default();
            let value = |t: &str| t.trim().trim_matches(['\'', '"']).to_owned();
            match test.split_once('=') {
                Some((k, v)) if k.trim() == "@name" => step.name = Some(value(v)),
                Some((k, v)) if k.trim() == "text()" => step.text = Some(value(v)),
                _ => step.name = Some(test.to_owned()),
            }
            if step.tag.is_empty() {
                step.tag = "entry".into();
            }
        }
        rest = rest.trim_start_matches('/');
        out.push(step);
    }
    out
}

/// Where the test ends. Quoted names may contain brackets.
fn closing(test: &str) -> usize {
    let mut quote = None;
    for (i, c) in test.char_indices() {
        match (quote, c) {
            (None, ']') => return i,
            (None, '\'' | '"') => quote = Some(c),
            (Some(q), c) if q == c => quote = None,
            _ => {}
        }
    }
    test.len()
}

impl Step {
    fn fits(&self, n: &Node) -> bool {
        n.tag == self.tag
            && self.name.as_deref().is_none_or(|w| n.name() == Some(w))
            && self.text.as_deref().is_none_or(|w| n.text == w)
    }

    fn make(&self) -> Node {
        let mut n = Node::new(&self.tag);
        if let Some(name) = &self.name {
            n.attrs.push(("name".into(), name.clone()));
        }
        n.text = self.text.clone().unwrap_or_default();
        n
    }
}

impl Node {
    pub fn new(tag: &str) -> Self {
        Self { tag: tag.to_owned(), ..Self::default() }
    }

    pub fn from_doc(n: NodeRef<'_>) -> Self {
        // Names are the only attributes the lab ever gives a meaning to.
        let attrs = ["name", "version"].iter().filter_map(|k| Some(((*k).to_owned(), n.attr(k)?.to_owned())));
        Self {
            tag: n.tag().to_owned(),
            attrs: attrs.collect(),
            text: if n.has_children() { String::new() } else { n.text().to_owned() },
            children: n.children().map(Self::from_doc).collect(),
        }
    }

    pub fn name(&self) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == "name").map(|(_, v)| v.as_str())
    }

    pub fn find(&self, path: &[Step]) -> Option<&Node> {
        let Some((first, rest)) = path.split_first() else { return Some(self) };
        self.children.iter().filter(|c| first.fits(c)).find_map(|c| c.find(rest))
    }

    pub fn find_mut(&mut self, path: &[Step]) -> Option<&mut Node> {
        let Some((first, rest)) = path.split_first() else { return Some(self) };
        let at = self.children.iter().position(|c| first.fits(c))?;
        self.children[at].find_mut(rest)
    }

    pub fn at(&self, path: &str) -> Option<&Node> {
        self.find(&steps(path))
    }

    /// The node at `path`, made if it is missing.
    pub fn ensure(&mut self, path: &[Step]) -> &mut Node {
        let mut n = self;
        for step in path {
            let at = n.children.iter().position(|c| step.fits(c)).unwrap_or_else(|| {
                n.children.push(step.make());
                n.children.len() - 1
            });
            n = &mut n.children[at];
        }
        n
    }

    pub fn make(&mut self, path: &str) -> &mut Node {
        self.ensure(&steps(path))
    }

    pub fn put(&mut self, path: &str, text: impl Into<String>) -> &mut Self {
        self.make(path).text = text.into();
        self
    }

    /// Adds members to the list at `path`.
    pub fn list<S: AsRef<str>>(&mut self, path: &str, members: impl IntoIterator<Item = S>) -> &mut Self {
        let list = self.make(path);
        for m in members {
            let mut n = Node::new("member");
            n.text = m.as_ref().to_owned();
            list.children.push(n);
        }
        self
    }

    /// Merges the way the API's `set` does: entries join by name, lists grow.
    pub fn merge(&mut self, other: Node) {
        for child in other.children {
            let same = |c: &&mut Node| {
                c.tag == child.tag && c.name() == child.name() && (c.tag != "member" || c.text == child.text)
            };
            match self.children.iter_mut().find(same) {
                Some(mine) => {
                    if child.children.is_empty() {
                        mine.text = child.text;
                    } else {
                        mine.merge(child);
                    }
                }
                None => self.children.push(child),
            }
        }
    }

    /// Removes the node at `path`; says whether it was there.
    pub fn remove(&mut self, path: &[Step]) -> bool {
        let Some((last, parents)) = path.split_last() else { return false };
        let Some(parent) = self.find_mut(parents) else { return false };
        let before = parent.children.len();
        parent.children.retain(|c| !last.fits(c));
        parent.children.len() != before
    }

    pub fn write(&self, out: &mut String) {
        let _ = write!(out, "<{}", self.tag);
        for (k, v) in &self.attrs {
            let _ = write!(out, " {k}=\"{}\"", escape(v));
        }
        if self.text.is_empty() && self.children.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        out.push_str(&escape(&self.text));
        for c in &self.children {
            c.write(out);
        }
        let _ = write!(out, "</{}>", self.tag);
    }

    pub fn to_xml(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_path_forms() {
        assert_eq!(
            steps("interface/ethernet/[ethernet1/1]/layer3"),
            steps("/interface/ethernet/entry[@name='ethernet1/1']/layer3")
        );
        assert_eq!(steps("entry[@name=\"a]b\"]/x")[0].name.as_deref(), Some("a]b"));
        assert_eq!(steps("source/member[text()='10.0.0.0/8']")[1].text.as_deref(), Some("10.0.0.0/8"));
    }

    #[test]
    fn edits_like_the_api() {
        let mut n = Node::new("config");
        n.put("shared/address/[a]/ip-netmask", "10.0.0.1").list("shared/address-group/[g]/static", ["a"]);
        let mut more = Node::new("shared");
        more.put("address/[b]/ip-netmask", "10.0.0.2").list("address-group/[g]/static", ["a", "b"]);
        n.make("shared").merge(more);
        assert_eq!(n.at("shared/address-group/[g]/static").unwrap().children.len(), 2);
        assert!(n.remove(&steps("shared/address-group/[g]/static/member[text()='a']")));
        assert!(!n.remove(&steps("shared/address/[missing]")));
        assert_eq!(
            n.to_xml(),
            "<config><shared><address><entry name=\"a\"><ip-netmask>10.0.0.1</ip-netmask></entry><entry name=\"b\"><ip-netmask>10.0.0.2</ip-netmask></entry></address><address-group><entry name=\"g\"><static><member>b</member></static></entry></address-group></shared></config>"
        );
    }
}
