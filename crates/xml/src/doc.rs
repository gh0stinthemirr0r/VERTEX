use std::fmt;

/// Position of a node inside its [`Doc`].
pub type NodeId = u32;

pub(crate) const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub(crate) struct Node {
    pub tag: u32,
    /// Interned `name` attribute, or [`NONE`].
    pub name: u32,
    pub text_at: u32,
    pub text_len: u32,
    pub parent: u32,
    pub first: u32,
    pub next: u32,
    pub line: u32,
    pub attrs_at: u32,
    pub attrs_len: u16,
    /// Covers tag, name, text and children, but not volatile attributes such as
    /// `dirtyId` or `time`, so equal hashes mean equal configuration.
    pub hash: u64,
}

/// An immutable XML document.
pub struct Doc {
    pub(crate) nodes: Vec<Node>,
    /// `(key, value)` pairs for every attribute except `name`.
    pub(crate) attrs: Vec<(u32, u32)>,
    pub(crate) names: Vec<Box<str>>,
    pub(crate) text: String,
}

impl Doc {
    /// Parses UTF-8 XML. Invalid UTF-8 is replaced rather than rejected: a bad
    /// byte in one description must not make a whole configuration unreadable.
    pub fn parse(bytes: &[u8]) -> Result<Self, crate::XmlError> {
        crate::parse::parse(bytes)
    }

    /// The document element.
    pub fn root(&self) -> NodeRef<'_> {
        NodeRef { doc: self, id: 0 }
    }

    /// The node at `id`, or `None` when it belongs to another document.
    pub fn node(&self, id: NodeId) -> Option<NodeRef<'_>> {
        ((id as usize) < self.nodes.len()).then_some(NodeRef { doc: self, id })
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Hash of the whole document's configuration content.
    pub fn fingerprint(&self) -> u64 {
        self.root().hash()
    }

    /// Approximate heap footprint in bytes.
    pub fn heap_size(&self) -> usize {
        self.nodes.capacity() * size_of::<Node>()
            + self.attrs.capacity() * 8
            + self.text.capacity()
            + self.names.iter().map(|n| n.len() + 16).sum::<usize>()
    }
}

/// A node borrowed from a [`Doc`].
#[derive(Clone, Copy)]
pub struct NodeRef<'a> {
    pub(crate) doc: &'a Doc,
    pub(crate) id: NodeId,
}

impl PartialEq for NodeRef<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.doc, other.doc) && self.id == other.id
    }
}

impl fmt::Debug for NodeRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}#{} line {}>", self.tag(), self.id, self.line())
    }
}

impl<'a> NodeRef<'a> {
    fn raw(&self) -> &'a Node {
        &self.doc.nodes[self.id as usize]
    }

    fn wrap(&self, id: u32) -> Option<NodeRef<'a>> {
        (id != NONE).then_some(NodeRef { doc: self.doc, id })
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn doc(&self) -> &'a Doc {
        self.doc
    }

    pub fn tag(&self) -> &'a str {
        &self.doc.names[self.raw().tag as usize]
    }

    /// The `name` attribute, which identifies every PAN-OS `entry`.
    pub fn name(&self) -> Option<&'a str> {
        let n = self.raw().name;
        (n != NONE).then(|| &*self.doc.names[n as usize])
    }

    /// Trimmed text content.
    pub fn text(&self) -> &'a str {
        let n = self.raw();
        &self.doc.text[n.text_at as usize..(n.text_at + n.text_len) as usize]
    }

    pub fn attr(&self, key: &str) -> Option<&'a str> {
        if key == "name" {
            return self.name();
        }
        let n = self.raw();
        let at = n.attrs_at as usize;
        self.doc.attrs[at..at + n.attrs_len as usize]
            .iter()
            .find(|(k, _)| &*self.doc.names[*k as usize] == key)
            .map(|(_, v)| &*self.doc.names[*v as usize])
    }

    pub(crate) fn attrs(&self) -> impl Iterator<Item = (&'a str, &'a str)> + use<'a> {
        let (n, doc) = (self.raw(), self.doc);
        let at = n.attrs_at as usize;
        doc.attrs[at..at + n.attrs_len as usize]
            .iter()
            .map(|(k, v)| (&*doc.names[*k as usize], &*doc.names[*v as usize]))
    }

    /// One-based line in the source text.
    pub fn line(&self) -> u32 {
        self.raw().line
    }

    pub fn hash(&self) -> u64 {
        self.raw().hash
    }

    pub fn parent(&self) -> Option<NodeRef<'a>> {
        self.wrap(self.raw().parent)
    }

    pub fn children(&self) -> Children<'a> {
        Children { doc: self.doc, next: self.raw().first }
    }

    pub fn has_children(&self) -> bool {
        self.raw().first != NONE
    }

    pub fn child(&self, tag: &str) -> Option<NodeRef<'a>> {
        self.children().find(|c| c.tag() == tag)
    }

    /// Child elements named `entry`.
    pub fn entries(&self) -> impl Iterator<Item = NodeRef<'a>> + use<'a> {
        self.children().filter(|c| c.tag() == "entry")
    }

    pub fn entry(&self, name: &str) -> Option<NodeRef<'a>> {
        self.children().find(|c| c.name() == Some(name))
    }

    /// Follows child tags separated by `/`. Where several children share a tag,
    /// the first is taken, which is what single-device paths want.
    pub fn at(&self, path: &str) -> Option<NodeRef<'a>> {
        path.split('/').filter(|s| !s.is_empty()).try_fold(*self, |node, tag| node.child(tag))
    }

    /// Text of a descendant reached by [`at`](Self::at), if it is not empty.
    pub fn text_at(&self, path: &str) -> Option<&'a str> {
        self.at(path).map(|n| n.text()).filter(|t| !t.is_empty())
    }

    /// Whether a descendant holds PAN-OS's spelling of true.
    pub fn flag(&self, path: &str) -> bool {
        self.text_at(path).is_some_and(|t| t.eq_ignore_ascii_case("yes") || t.eq_ignore_ascii_case("true"))
    }

    pub fn parse_at<T: std::str::FromStr>(&self, path: &str) -> Option<T> {
        self.text_at(path)?.parse().ok()
    }

    /// Text of each `member` child.
    pub fn members(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.children().filter(|c| c.tag() == "member").map(|c| c.text())
    }

    /// Members of the list at `path`; empty when the list is absent.
    pub fn members_at(&self, path: &str) -> impl Iterator<Item = &'a str> + use<'a> {
        self.at(path).into_iter().flat_map(|n| n.members())
    }

    /// This node and everything below it, in document order.
    pub fn descend(&self) -> impl Iterator<Item = NodeRef<'a>> + use<'a> {
        let mut stack = vec![*self];
        std::iter::from_fn(move || {
            let node = stack.pop()?;
            let at = stack.len();
            stack.extend(node.children());
            stack[at..].reverse();
            Some(node)
        })
    }

    /// Absolute XPath with entry predicates, as the XML API expects it.
    pub fn xpath(&self) -> String {
        let mut parts = Vec::new();
        let mut at = Some(*self);
        while let Some(node) = at {
            // API replies wrap a configuration; the wrapper is not part of its path.
            if node.tag() == "result" && node.parent().is_some_and(|p| p.parent().is_none()) {
                break;
            }
            parts.push(match node.name() {
                Some(name) => format!("{}[@name={}]", node.tag(), xpath_literal(name)),
                None => node.tag().to_owned(),
            });
            at = node.parent();
        }
        parts.reverse();
        format!("/{}", parts.join("/"))
    }

    /// Short human path: entry names stand in for `entry` elements.
    pub fn path(&self) -> String {
        let mut parts = Vec::new();
        let mut at = Some(*self);
        while let Some(node) = at {
            let label = node.name().unwrap_or(node.tag());
            if !matches!(label, "config" | "devices" | "localhost.localdomain") {
                parts.push(label);
            }
            at = node.parent();
        }
        parts.reverse();
        parts.join(" › ")
    }
}

/// A text in quotes for an XPath. XPath 1.0 has no escapes, so one with both
/// kinds of quotes needs `concat`.
pub fn xpath_literal(s: &str) -> String {
    if !s.contains('\'') {
        format!("'{s}'")
    } else if !s.contains('"') {
        format!("\"{s}\"")
    } else {
        let parts: Vec<String> = s.split('\'').map(|p| format!("'{p}'")).collect();
        format!("concat({})", parts.join(", \"'\", "))
    }
}

/// Iterator over the direct children of a node.
pub struct Children<'a> {
    doc: &'a Doc,
    next: u32,
}

impl<'a> Iterator for Children<'a> {
    type Item = NodeRef<'a>;

    fn next(&mut self) -> Option<NodeRef<'a>> {
        if self.next == NONE {
            return None;
        }
        let node = NodeRef { doc: self.doc, id: self.next };
        self.next = node.raw().next;
        Some(node)
    }
}
