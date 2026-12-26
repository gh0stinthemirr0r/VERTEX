use crate::doc::{Doc, NONE, Node};
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use rustc_hash::{FxHashMap, FxHasher};
use std::borrow::Cow;
use std::hash::Hasher;

/// Deeper nesting than this is treated as hostile input. PAN-OS stays under 40.
pub const MAX_DEPTH: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum XmlError {
    #[error("line {line}: {message}")]
    Syntax { line: u32, message: String },
    #[error("line {line}: elements are nested more than {MAX_DEPTH} deep")]
    TooDeep { line: u32 },
    #[error("the document has no root element")]
    Empty,
    #[error("the document is larger than the 4 GiB this format supports")]
    TooLarge,
}

/// Replaces characters that XML does not allow, or that would do something to a
/// terminal. No device puts them into a name, but a made up file could.
fn calm(text: &str) -> Cow<'_, str> {
    let odd = |c: char| c.is_control() && !matches!(c, '\t' | '\n' | '\r');
    // The second byte tells the ones above 127 from other letters, so this only
    // finds out whether it is worth looking closer.
    if text.bytes().any(|b| (b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r')) || b == 0x7f || b == 0xc2)
        && text.contains(odd)
    {
        return Cow::Owned(text.replace(odd, "\u{fffd}"));
    }
    Cow::Borrowed(text)
}

struct Frame {
    node: u32,
    last_child: u32,
    children_hash: u64,
}

struct Builder {
    doc: Doc,
    interned: FxHashMap<Box<str>, u32>,
    name_hash: Vec<u64>,
    stack: Vec<Frame>,
    pending: String,
}

/// Folded multiply: cheap, and mixes both halves of the product.
fn mix(a: u64, b: u64) -> u64 {
    let r = u128::from(a ^ 0x9e37_79b9_7f4a_7c15) * u128::from(b ^ 0xe703_7ed1_a0b4_28db);
    (r as u64) ^ ((r >> 64) as u64)
}

fn hash_str(s: &str) -> u64 {
    let mut h = FxHasher::default();
    h.write(s.as_bytes());
    mix(h.finish(), s.len() as u64)
}

impl Builder {
    fn intern(&mut self, s: &str) -> u32 {
        if let Some(id) = self.interned.get(s) {
            return *id;
        }
        let id = self.doc.names.len() as u32;
        self.doc.names.push(s.into());
        self.name_hash.push(hash_str(s));
        self.interned.insert(s.into(), id);
        id
    }

    fn flush_text(&mut self) {
        let text = self.pending.trim();
        if !text.is_empty()
            && let Some(frame) = self.stack.last()
        {
            let node = &mut self.doc.nodes[frame.node as usize];
            if node.text_len == 0 {
                let text = calm(text);
                node.text_at = self.doc.text.len() as u32;
                node.text_len = text.len() as u32;
                self.doc.text.push_str(&text);
            }
        }
        self.pending.clear();
    }

    fn open(&mut self, start: &BytesStart<'_>, line: u32) -> Result<(), XmlError> {
        self.flush_text();
        if self.stack.len() >= MAX_DEPTH {
            return Err(XmlError::TooDeep { line });
        }
        let tag = self.intern(start.name().0);
        let mut name = NONE;
        let attrs_at = self.doc.attrs.len() as u32;
        for attr in start.attributes().with_checks(false) {
            let syntax = |e: &dyn std::fmt::Display| XmlError::Syntax { line, message: e.to_string() };
            let attr = attr.map_err(|e| syntax(&e))?;
            let value = attr.normalized_value(XmlVersion::Implicit1_0).map_err(|e| syntax(&e))?;
            let value = self.intern(&calm(&value));
            if attr.key.0 == "name" {
                name = value;
            } else {
                let key = self.intern(attr.key.0);
                self.doc.attrs.push((key, value));
            }
        }
        let id = self.doc.nodes.len() as u32;
        let parent = match self.stack.last_mut() {
            Some(frame) => {
                if frame.last_child == NONE {
                    self.doc.nodes[frame.node as usize].first = id;
                } else {
                    self.doc.nodes[frame.last_child as usize].next = id;
                }
                frame.last_child = id;
                frame.node
            }
            None => NONE,
        };
        self.doc.nodes.push(Node {
            tag,
            name,
            text_at: 0,
            text_len: 0,
            parent,
            first: NONE,
            next: NONE,
            line,
            attrs_at,
            attrs_len: (self.doc.attrs.len() as u32 - attrs_at) as u16,
            hash: 0,
        });
        self.stack.push(Frame { node: id, last_child: NONE, children_hash: 0 });
        Ok(())
    }

    fn close(&mut self) {
        self.flush_text();
        let Some(frame) = self.stack.pop() else { return };
        let node = &mut self.doc.nodes[frame.node as usize];
        let at = node.text_at as usize;
        let text = &self.doc.text[at..at + node.text_len as usize];
        let name = if node.name == NONE { 1 } else { self.name_hash[node.name as usize] };
        let head = mix(self.name_hash[node.tag as usize], name);
        node.hash = mix(mix(head, hash_str(text)), frame.children_hash);
        let hash = node.hash;
        if let Some(parent) = self.stack.last_mut() {
            parent.children_hash = mix(parent.children_hash.rotate_left(17), hash);
        }
    }
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Doc, XmlError> {
    if bytes.len() >= u32::MAX as usize {
        return Err(XmlError::TooLarge);
    }
    let source = String::from_utf8_lossy(bytes);
    parse_str(source.trim_start_matches('\u{feff}'))
}

fn parse_str(source: &str) -> Result<Doc, XmlError> {
    let mut reader = Reader::from_str(source);
    reader.config_mut().allow_dangling_amp = true;
    // PAN-OS configurations average roughly 40 bytes per element.
    let guess = source.len() / 40 + 16;
    let mut b = Builder {
        doc: Doc {
            nodes: Vec::with_capacity(guess),
            attrs: Vec::new(),
            names: Vec::new(),
            text: String::new(),
        },
        interned: FxHashMap::default(),
        name_hash: Vec::new(),
        stack: Vec::with_capacity(32),
        pending: String::new(),
    };
    let raw = source.as_bytes();
    let (mut line, mut counted) = (1u32, 0usize);
    loop {
        let event = reader.read_event().map_err(|e| {
            let at = (reader.error_position() as usize).min(raw.len());
            XmlError::Syntax { line: 1 + newlines(&raw[..at]), message: e.to_string() }
        })?;
        let end = (reader.buffer_position() as usize).min(raw.len());
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                // Raw '<' cannot appear in an attribute, so the last one opens this tag.
                let open = raw[counted..end].iter().rposition(|c| *c == b'<').unwrap_or(0);
                let line = line + newlines(&raw[counted..counted + open]);
                if b.stack.is_empty() && !b.doc.nodes.is_empty() {
                    return Err(XmlError::Syntax { line, message: "a second root element".into() });
                }
                b.open(e, line)?;
                if matches!(event, Event::Empty(_)) {
                    b.close();
                }
            }
            Event::End(_) => b.close(),
            Event::Text(t) => b.pending.push_str(&t.xml10_content()),
            Event::CData(t) => b.pending.push_str(&t.xml10_content()),
            Event::GeneralRef(r) => match r.resolve_char_ref() {
                Ok(Some(c)) => b.pending.push(c),
                _ => match quick_xml::escape::resolve_predefined_entity(&r) {
                    Some(s) => b.pending.push_str(s),
                    // Unknown entities stay visible instead of being expanded.
                    None => {
                        b.pending.push('&');
                        b.pending.push_str(&r);
                        b.pending.push(';');
                    }
                },
            },
            Event::Eof => break,
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => {}
        }
        line += newlines(&raw[counted..end]);
        counted = end;
    }
    if b.doc.nodes.is_empty() {
        return Err(XmlError::Empty);
    }
    if !b.stack.is_empty() {
        return Err(XmlError::Syntax { line, message: "the document ends inside an open element".into() });
    }
    b.doc.nodes.shrink_to_fit();
    Ok(b.doc)
}

fn newlines(bytes: &[u8]) -> u32 {
    bytes.iter().filter(|c| **c == b'\n').count() as u32
}
