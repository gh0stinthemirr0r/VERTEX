use crate::NodeRef;
use std::borrow::Cow;
use std::fmt::Write;

/// Escapes text for use in element content or a double-quoted attribute.
pub fn escape(s: &str) -> Cow<'_, str> {
    if !s.contains(['&', '<', '>', '"']) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

impl NodeRef<'_> {
    /// Serialises this subtree, two spaces per level.
    pub fn to_xml(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, Some(0));
        out
    }

    /// Serialises this subtree on one line, as API requests want it.
    pub fn to_compact_xml(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, None);
        out
    }

    /// Serialises only what is inside this element.
    pub fn inner_xml(&self) -> String {
        let mut out = String::new();
        if self.has_children() {
            for child in self.children() {
                child.write(&mut out, None);
            }
        } else {
            out.push_str(&escape(self.text()));
        }
        out
    }

    fn write(&self, out: &mut String, depth: Option<usize>) {
        let indent = |out: &mut String, by: usize| {
            if let Some(d) = depth {
                out.extend(std::iter::repeat_n("  ", d + by));
            }
        };
        let newline = |out: &mut String| {
            if depth.is_some() {
                out.push('\n');
            }
        };
        indent(out, 0);
        out.push('<');
        out.push_str(self.tag());
        if let Some(name) = self.name() {
            // Writing to a String cannot fail.
            let _ = write!(out, " name=\"{}\"", escape(name));
        }
        for (k, v) in self.attrs() {
            let _ = write!(out, " {k}=\"{}\"", escape(v));
        }
        if self.has_children() {
            out.push('>');
            newline(out);
            for child in self.children() {
                child.write(out, depth.map(|d| d + 1));
            }
            indent(out, 0);
            let _ = write!(out, "</{}>", self.tag());
        } else if self.text().is_empty() {
            out.push_str("/>");
        } else {
            let _ = write!(out, ">{}</{}>", escape(self.text()), self.tag());
        }
        newline(out);
    }
}
