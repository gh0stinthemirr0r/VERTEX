//! PDF, laid out here: headings, wrapped text, tables that continue on the
//! next page with their head, and an outline to jump by.
//!
//! Every text belongs to a part of the document: a heading, a paragraph, the
//! cell of a table. Programs that read a file aloud, or take a table out of it,
//! find these parts as PDF/UA, the standard for accessible files, wants them.

use crate::layout::{across, columns, is_dense, is_turned};
use crate::pack::pack;
use crate::{Block, Document, Kind, Table, Tone};
use icu_normalizer::ComposingNormalizerBorrowed;
use krilla::SerializeSettings;
use krilla::color::rgb;
use krilla::configure::{Accessibility, ConfigurationBuilder};
use krilla::destination::XyzDestination;
use krilla::error::KrillaError;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::outline::{Outline, OutlineNode};
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::tagging::{
    Artifact, ArtifactType, ContentTag, Identifier, ListNumbering, Node, TableHeaderScope, Tag, TagGroup,
    TagKind, TagTree,
};
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};
use std::num::NonZeroU16;
use std::sync::LazyLock;

/// A4 in points, and the margins.
const PAGE: (f32, f32) = (595.0, 842.0);
const SIDE: f32 = 48.0;
const TOP: f32 = 52.0;
const BOTTOM: f32 = 58.0;

const INK: u32 = 0x16202B;
const SOFT: u32 = 0x566473;
const LINE: u32 = 0xD9E0E7;
const FILL: u32 = 0xF4F7FA;
const MARK: u32 = 0x0B7285;

fn color(tone: Tone) -> u32 {
    match tone {
        Tone::Plain => INK,
        Tone::Good => 0x1A7F37,
        Tone::Note => 0x0B6BCB,
        Tone::Warning => 0x9A6700,
        Tone::Bad => 0xC0262D,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Face {
    Regular,
    Bold,
    Mono,
}

const FILES: [&[u8]; 3] = [
    include_bytes!("../fonts/Regular.ttf"),
    include_bytes!("../fonts/Bold.ttf"),
    include_bytes!("../fonts/Mono.ttf"),
];

/// A letter or another sign, and how wide it is in thousandths of the size.
#[derive(Clone, Copy)]
struct Sign {
    glyph: GlyphId,
    width: f32,
}

/// The signs of each font, each in the place of its character. None of these
/// fonts joins letters or moves them closer together, so a text is its signs
/// one after the other.
static SIGNS: LazyLock<[Vec<Option<Sign>>; 3]> = LazyLock::new(|| {
    FILES.map(|data| {
        let Ok(font) = skrifa::FontRef::new(data) else { return Vec::new() };
        let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
        let mut signs = Vec::new();
        // The first one is a box that stands for what is not there.
        for (c, glyph) in font.charmap().mappings().filter(|(_, glyph)| glyph.to_u32() != 0) {
            let at = c as usize;
            if signs.len() <= at {
                signs.resize(at + 1, None);
            }
            let sign = |width| Sign { glyph: GlyphId::new(glyph.to_u32()), width };
            signs[at] = metrics.advance_width(glyph).map(sign);
        }
        signs
    })
});

fn sign(c: char, face: Face) -> Option<Sign> {
    *SIGNS[face as usize].get(c as usize)?
}

/// Whether there is something in this text that the fonts have no sign for.
pub(crate) fn lacks(text: &str) -> bool {
    fit(text, Face::Regular).matches('?').count() > text.matches('?').count()
}

/// Replaces what the font does not have by something readable.
fn fit(text: &str, face: Face) -> String {
    let mut out = String::with_capacity(text.len());
    // A letter and its accent may come as two characters. The fonts have them
    // as one.
    let text = ComposingNormalizerBorrowed::new_nfc().normalize(text);
    for c in text.chars() {
        match c {
            c if sign(c, face).is_some() => out.push(c),
            '→' => out.push_str("->"),
            '←' => out.push_str("<-"),
            '≥' => out.push_str(">="),
            '≤' => out.push_str("<="),
            '\t' => out.push_str("    "),
            c if c.is_whitespace() => out.push(' '),
            c if c.is_control() => {}
            _ => out.push('?'),
        }
    }
    out
}

fn width(text: &str, face: Face, size: f32) -> f32 {
    text.chars().map(|c| sign(c, face).map_or(500.0, |s| s.width)).sum::<f32>() * size / 1000.0
}

/// Breaks text into lines: at spaces and commas, within a word that is longer
/// than a line where it has a mark, and anywhere if it has none. A line ends
/// with a blank where the next one starts another word. Nobody sees it, but
/// without it, whoever copies the text or has it read gets both as one word.
fn wrap(text: &str, face: Face, size: f32, room: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let ended = |line: &str| {
        let words = line.trim_end();
        if words.len() < line.len() { format!("{words} ") } else { words.to_owned() }
    };
    for paragraph in text.lines() {
        if let Some(above) = out.last_mut().filter(|l| !l.is_empty() && !l.ends_with(' ')) {
            above.push(' ');
        }
        let paragraph = fit(paragraph, face);
        let mut line = String::new();
        let mut used = 0.0;
        for word in paragraph.split_inclusive([' ', ',']) {
            let long = width(word.trim_end(), face, size) > room;
            if long && !line.is_empty() {
                out.push(ended(&line));
                line.clear();
                used = 0.0;
            }
            let marks: &[char] = if long { &['-', '_', '/', '\\', ':', '.'] } else { &[] };
            for part in word.split_inclusive(marks) {
                let w = width(part.trim_end(), face, size);
                if used + w > room && !line.is_empty() {
                    out.push(ended(&line));
                    line.clear();
                    used = 0.0;
                }
                if w <= room {
                    line.push_str(part);
                    used += width(part, face, size);
                    continue;
                }
                for c in part.chars() {
                    let n = width(c.encode_utf8(&mut [0; 4]), face, size);
                    if used + n > room && !line.is_empty() {
                        out.push(std::mem::take(&mut line));
                        used = 0.0;
                    }
                    line.push(c);
                    used += n;
                }
            }
        }
        out.push(line.trim_end().to_owned());
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// What something on a page is to a program that reads the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// It belongs to this part of the document.
    Part(usize),
    /// Boxes and lines, which say nothing by themselves.
    Decoration,
    /// The head of a table once more, because it goes on on the next page.
    Repeated,
    Foot,
}

impl Role {
    fn tag(self) -> ContentTag<'static> {
        let kind = match self {
            Self::Part(_) => return ContentTag::Other,
            Self::Decoration => ArtifactType::Layout,
            Self::Repeated => ArtifactType::PaginationOther,
            Self::Foot => ArtifactType::Footer,
        };
        ContentTag::Artifact(Artifact::with_kind(kind))
    }
}

/// A part of the document, and the parts inside it by their number.
struct Part {
    kind: TagKind,
    inside: Vec<usize>,
}

/// The first part is the whole document. All others are inside it.
const WHOLE: usize = 0;

struct Mark {
    role: Role,
    x: f32,
    y: f32,
    color: u32,
    what: What,
}

enum What {
    Text { face: Face, size: f32, text: String },
    Box { w: f32, h: f32 },
}

/// How the cells of a table are set.
struct Grid {
    widths: Vec<f32>,
    /// Which columns stand on the right.
    right: Vec<bool>,
    pad: f32,
    step: f32,
    size: f32,
}

/// Pages while they are being filled. `y` is where the next thing goes.
struct Sheet {
    size: (f32, f32),
    /// Between the margins.
    wide: f32,
    dense: bool,
    pages: Vec<Vec<Mark>>,
    y: f32,
    /// Level, text, page and height of each heading.
    outline: Vec<(u8, String, usize, f32)>,
    /// How far below the title the last heading is.
    depth: u8,
    parts: Vec<Part>,
    /// What is being written.
    role: Role,
}

impl Sheet {
    fn new(d: &Document) -> Self {
        let size = if is_turned(d) { (PAGE.1, PAGE.0) } else { PAGE };
        Self {
            size,
            wide: size.0 - 2.0 * SIDE,
            dense: is_dense(d),
            pages: Vec::new(),
            y: TOP,
            outline: Vec::new(),
            depth: 0,
            parts: vec![Part { kind: Tag::Part.into(), inside: Vec::new() }],
            role: Role::Part(WHOLE),
        }
    }

    fn page(&mut self) -> &mut Vec<Mark> {
        if self.pages.is_empty() {
            self.pages.push(Vec::new());
        }
        let last = self.pages.len() - 1;
        &mut self.pages[last]
    }

    fn turn(&mut self) {
        self.pages.push(Vec::new());
        self.y = TOP;
    }

    fn left(&self) -> f32 {
        self.size.1 - BOTTOM - self.y
    }

    /// Goes to the next page unless this much still fits.
    fn need(&mut self, height: f32) {
        if self.left() < height && self.y > TOP {
            self.turn();
        }
    }

    /// A new part inside the present one, still without content.
    fn part(&mut self, kind: impl Into<TagKind>) -> Role {
        let new = self.parts.len();
        self.parts.push(Part { kind: kind.into(), inside: Vec::new() });
        let around = if let Role::Part(p) = self.role { p } else { WHOLE };
        self.parts[around].inside.push(new);
        Role::Part(new)
    }

    /// Whatever `fill` writes has this role.
    fn having<T>(&mut self, role: Role, fill: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.role, role);
        let out = fill(self);
        self.role = before;
        out
    }

    /// Whatever `fill` writes is a new part.
    fn within<T>(&mut self, kind: impl Into<TagKind>, fill: impl FnOnce(&mut Self) -> T) -> T {
        let part = self.part(kind);
        self.having(part, fill)
    }

    /// A new entry of a list: its name or sign, and what belongs to it.
    fn entry(&mut self) -> [Role; 2] {
        self.within(Tag::LI, |s| [s.part(Tag::Lbl), s.part(Tag::LBody)])
    }

    /// A new row of a table with its cells.
    fn row(&mut self, cells: usize, kind: &TagKind) -> Vec<Role> {
        self.within(Tag::TR, |s| (0..cells).map(|_| s.part(kind.clone())).collect())
    }

    fn text(&mut self, x: f32, y: f32, face: Face, size: f32, color: u32, text: String) {
        if !text.is_empty() {
            let role = self.role;
            self.page().push(Mark { role, x, y, color, what: What::Text { face, size, text } });
        }
    }

    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.page().push(Mark { role: Role::Decoration, x, y, color, what: What::Box { w, h } });
    }

    /// Wrapped text that may go on over the page.
    fn flow(&mut self, text: &str, face: Face, size: f32, color: u32, indent: f32) {
        let step = size * 1.42;
        for line in wrap(text, face, size, self.wide - indent) {
            self.need(step);
            let y = self.y + size;
            self.text(SIDE + indent, y, face, size, color, line);
            self.y += step;
        }
    }

    fn paragraph(&mut self, text: &str, size: f32, color: u32) {
        self.within(Tag::P, |s| s.flow(text, Face::Regular, size, color, 0.0));
    }

    fn title(&mut self, text: &str) {
        let kind = Tag::Hn(NonZeroU16::MIN, Some(fit(text, Face::Bold)));
        self.within(kind, |s| s.flow(text, Face::Bold, 22.0, INK, 0.0));
    }

    fn heading(&mut self, level: u8, text: &str) {
        let (size, before) = match level {
            0 | 1 => (16.0, 20.0),
            2 => (13.0, 14.0),
            _ => (11.0, 10.0),
        };
        if self.y > TOP {
            self.y += before;
        }
        // Never alone at the end of a page.
        self.need(size * 1.4 + 60.0);
        let at = (self.pages.len().saturating_sub(1), self.y);
        let name = fit(text, Face::Bold);
        self.outline.push((level.max(1), name.clone(), at.0, at.1));
        // No level is left out on the way down. Who goes from heading to
        // heading would look for it.
        self.depth = level.clamp(1, self.depth + 1);
        let kind = Tag::Hn(NonZeroU16::MIN.saturating_add(self.depth.into()), Some(name));
        self.within(kind, |s| s.flow(text, Face::Bold, size, INK, 0.0));
        self.y += 4.0;
    }

    fn list(&mut self, items: &[String]) {
        self.within(Tag::L(ListNumbering::Disc), |s| {
            for i in items {
                s.need(14.2);
                let y = s.y + 10.0;
                let [sign, text] = s.entry();
                s.having(sign, |s| s.text(SIDE + 4.0, y, Face::Regular, 10.0, SOFT, "•".into()));
                s.having(text, |s| s.flow(i, Face::Regular, 10.0, INK, 16.0));
                s.y += 2.0;
            }
        });
        self.y += 6.0;
    }

    /// Names on the left, and what they stand for beside them.
    fn facts(&mut self, items: &[(String, String)]) {
        let names = items.iter().map(|i| width(&fit(&i.0, Face::Regular), Face::Regular, 10.0));
        let names = names.fold(0.0, f32::max).min(200.0);
        self.within(Tag::L(ListNumbering::None), |s| {
            for (name, value) in items {
                let lines = wrap(name, Face::Regular, 10.0, names + 0.5);
                let height = lines.len() as f32 * 14.2;
                s.need(height);
                let (page, top) = (s.pages.len(), s.y);
                let [left, right] = s.entry();
                s.having(left, |s| {
                    for (i, line) in lines.into_iter().enumerate() {
                        s.text(SIDE, top + 10.0 + i as f32 * 14.2, Face::Regular, 10.0, SOFT, line);
                    }
                });
                s.having(right, |s| s.flow(value, Face::Regular, 10.0, INK, names + 18.0));
                if s.pages.len() == page {
                    s.y = s.y.max(top + height);
                }
            }
        });
        self.y += 10.0;
    }

    /// Text in a box with a coloured edge.
    fn callout(&mut self, tone: Tone, title: &str, text: &str) {
        let wide = self.wide;
        // What each line is, how it looks, and how far it is to the next one.
        let mut lines: Vec<(Role, Face, f32, f32, String)> = Vec::new();
        self.within(Tag::Div, |s| {
            let mut add = |text: &str, face, size, step| {
                let part = s.part(Tag::P);
                let new = wrap(text, face, size, wide - 28.0).into_iter();
                lines.extend(new.map(|line| (part, face, size, step, line)));
            };
            add(title, Face::Bold, 10.0, 14.0);
            for (i, p) in text.split("\n\n").filter(|p| !p.trim().is_empty()).enumerate() {
                // Paragraphs are an empty line apart.
                let p = if i == 0 { p.to_owned() } else { format!("\n{p}") };
                add(&p, Face::Regular, 9.5, 13.5);
            }
        });
        let height = lines.iter().map(|l| l.3).sum::<f32>() + 16.0;
        self.need(height.min(self.size.1 - TOP - BOTTOM));
        let mut rest = lines.as_slice();
        while !rest.is_empty() {
            let mut used = 16.0;
            let room = self.left();
            let fits = rest.iter().take_while(|l| {
                used += l.3;
                used <= room
            });
            let (now, later) = rest.split_at(fits.count().max(1));
            let height = now.iter().map(|l| l.3).sum::<f32>() + 16.0;
            let top = self.y;
            self.fill(SIDE, top, wide, height, FILL);
            self.fill(SIDE, top, 3.0, height, if tone == Tone::Plain { LINE } else { color(tone) });
            self.y += 8.0;
            for (role, face, size, step, text) in now {
                let y = self.y + size;
                self.having(*role, |s| s.text(SIDE + 14.0, y, *face, *size, INK, text.clone()));
                self.y += step;
            }
            self.y += 8.0;
            rest = later;
            if !rest.is_empty() {
                self.turn();
            }
        }
        self.y += 10.0;
    }

    /// Every line is a part of its own, however often it is broken here.
    fn code(&mut self, text: &str) {
        let mut pieces: Vec<(Role, String)> = Vec::new();
        for line in text.lines() {
            let part = self.within(Tag::P, |s| s.part(Tag::Code));
            pieces.extend(wrap(line, Face::Mono, 8.5, self.wide - 20.0).into_iter().map(|p| (part, p)));
        }
        let count = pieces.len();
        for (i, (role, piece)) in pieces.into_iter().enumerate() {
            let (above, below) = (f32::from(i == 0) * 6.0, f32::from(i + 1 == count) * 6.0);
            self.need(12.0 + above + below);
            let top = self.y;
            // The boxes overlap a little, so that no seam shows between lines.
            self.fill(SIDE, top, self.wide, 12.2 + above + below, FILL);
            self.having(role, |s| s.text(SIDE + 10.0, top + above + 9.0, Face::Mono, 8.5, INK, piece));
            self.y += 12.0 + above + below;
        }
        self.y += 10.0;
    }

    /// Figures to be read at a glance: what it is, the figure, and a note.
    fn tiles(&mut self, tiles: &[crate::Tile]) {
        let across = across(tiles.len()).max(3);
        let w = (self.wide - 10.0 * (across - 1) as f32) / across as f32;
        // How each of the three looks, where its first line stands if all
        // before it have one line, and how far it is to its next line.
        let looks = [
            (Face::Regular, 8.5, 14.0, 11.0),
            (Face::Bold, 17.0, 34.0, 19.0),
            (Face::Regular, 8.0, 47.0, 10.5),
        ];
        self.within(Tag::L(ListNumbering::None), |s| {
            for row in tiles.chunks(across) {
                let texts: Vec<Vec<Vec<String>>> = row
                    .iter()
                    .map(|t| {
                        let all = [&t.label, &t.value, &t.note].into_iter().zip(looks);
                        all.map(|(text, (face, size, ..))| wrap(text, face, size, w - 20.0)).collect()
                    })
                    .collect();
                let more = |lines: &[String], step: f32| (lines.len() - 1) as f32 * step;
                let tall = |t: &Vec<Vec<String>>| t.iter().zip(looks).map(|(l, look)| more(l, look.3)).sum();
                let height = 56.0 + texts.iter().map(tall).fold(0.0, f32::max);
                s.need(height + 6.0);
                let top = s.y;
                for (i, (t, texts)) in row.iter().zip(texts).enumerate() {
                    let x = SIDE + i as f32 * (w + 10.0);
                    s.fill(x, top, w, height, FILL);
                    let [name, about] = s.entry();
                    let [figure, note] = s.having(about, |s| [s.part(Tag::P), s.part(Tag::P)]);
                    let mut lower = 0.0;
                    for (n, (lines, (face, size, first, step))) in texts.into_iter().zip(looks).enumerate() {
                        let (role, color) = [(name, SOFT), (figure, color(t.tone)), (note, SOFT)][n];
                        let y = top + first + lower;
                        lower += more(&lines, step);
                        s.having(role, |s| {
                            for (k, line) in lines.into_iter().enumerate() {
                                s.text(x + 10.0, y + k as f32 * step, face, size, color, line);
                            }
                        });
                    }
                }
                s.y += height + 10.0;
            }
        });
    }

    fn bars(&mut self, title: &str, bars: &[crate::Bar], most: Option<f64>) {
        let most =
            most.unwrap_or_else(|| bars.iter().map(|b| b.value).fold(0.0, f64::max)).max(f64::MIN_POSITIVE);
        let longest = |f: fn(&crate::Bar) -> &str, limit: f32| {
            bars.iter()
                .map(|b| width(&fit(f(b), Face::Regular), Face::Regular, 9.0))
                .fold(0.0, f32::max)
                .min(limit)
        };
        let (names, values) = (longest(|b| &b.label, 190.0), longest(|b| &b.text, 170.0));
        let room = self.wide - names - values - 20.0;
        self.within(Tag::L(ListNumbering::None), |s| {
            if !title.is_empty() {
                s.need(40.0);
                s.within(Tag::Caption, |s| s.flow(title, Face::Bold, 10.0, INK, 0.0));
                s.y += 2.0;
            }
            for b in bars {
                let name = wrap(&b.label, Face::Regular, 9.0, names + 0.5);
                let value = wrap(&b.text, Face::Regular, 9.0, values + 0.5);
                let more = (name.len().max(value.len()) - 1) as f32 * 11.6;
                s.need(16.0 + more);
                let y = s.y;
                let part = (b.value / most).clamp(0.0, 1.0) as f32;
                let tone = if b.tone == Tone::Plain { MARK } else { color(b.tone) };
                s.fill(SIDE + names + 10.0, y + 3.0, (room * part).max(1.0), 8.0, tone);
                let right = SIDE + s.wide;
                let [left, behind] = s.entry();
                s.having(left, |s| {
                    for (i, line) in name.into_iter().enumerate() {
                        s.text(SIDE, y + 10.0 + i as f32 * 11.6, Face::Regular, 9.0, INK, line);
                    }
                });
                s.having(behind, |s| {
                    for (i, line) in value.into_iter().enumerate() {
                        let x = right - width(line.trim_end(), Face::Regular, 9.0);
                        s.text(x, y + 10.0 + i as f32 * 11.6, Face::Regular, 9.0, SOFT, line);
                    }
                });
                s.y += 15.0 + more;
            }
        });
        self.y += 10.0;
    }

    fn table(&mut self, t: &Table) {
        let (size, step, pad) = if self.dense { (7.4, 10.2, 4.0) } else { (8.5, 11.6, 5.0) };
        let wide = self.wide;
        let count = t.columns.len();
        let face = |i: usize| match t.columns.get(i).map(|c| c.kind) {
            Some(Kind::Code) => Face::Mono,
            _ => Face::Regular,
        };
        let widths = columns(t, wide - 2.0 * pad * count as f32, |i, text, head| {
            let face = if head { Face::Bold } else { face(i) };
            // Bold is a little wider, and tones make cells bold.
            width(&fit(text, face), face, size) * 1.06 + 1.0
        });
        let right = t.columns.iter().map(|c| c.kind == Kind::Number).collect();
        let grid = Grid { widths, right, pad, step, size };
        let head: Vec<Vec<String>> =
            t.columns.iter().zip(&grid.widths).map(|(c, w)| wrap(&c.name, Face::Bold, size, *w)).collect();
        let tall = |cells: &[Vec<String>]| cells.iter().map(Vec::len).max().unwrap_or(1);
        let draw_head = |s: &mut Self, roles: &[Role]| {
            let height = tall(&head) as f32 * step + 7.0;
            let top = s.y;
            s.fill(SIDE, top, wide, height, 0xE8EEF4);
            s.cells(&head, &grid, &|i| (roles[i], Face::Bold, SOFT));
            s.y = top + height;
        };
        self.within(Tag::Table, |s| {
            if !t.title.is_empty() {
                s.need(70.0);
                s.within(Tag::Caption, |s| s.flow(&t.title, Face::Bold, 10.0, INK, 0.0));
                s.y += 3.0;
            }
            s.need(tall(&head) as f32 * step + 40.0);
            let names = s.within(Tag::THead, |s| s.row(count, &Tag::TH(TableHeaderScope::Column).into()));
            draw_head(s, &names);
            let again = vec![Role::Repeated; count];
            let body = s.part(Tag::TBody);
            for r in &t.rows {
                let roles = s.having(body, |s| s.row(count, &Tag::TD.into()));
                let look = |i: usize| match r.get(i).map_or(Tone::Plain, |c| c.tone) {
                    Tone::Plain => (face(i), INK),
                    tone => (Face::Bold, color(tone)),
                };
                let mut cells: Vec<Vec<String>> = r
                    .iter()
                    .zip(&grid.widths)
                    .enumerate()
                    .map(|(i, (c, w))| wrap(&c.text, look(i).0, size, *w))
                    .collect();
                loop {
                    let lines = tall(&cells);
                    let room = ((s.left() - 7.0) / step).floor().max(0.0) as usize;
                    // A row stays together unless it is longer than half a page.
                    if lines > room && (lines < 30 || room < 4) {
                        s.turn();
                        draw_head(s, &again);
                        if lines < 30 {
                            continue;
                        }
                    }
                    let room = (((s.left() - 7.0) / step).floor().max(1.0) as usize).min(lines);
                    let now: Vec<Vec<String>> =
                        cells.iter_mut().map(|c| c.drain(..room.min(c.len())).collect()).collect();
                    let top = s.y;
                    s.cells(&now, &grid, &|i| (roles[i], look(i).0, look(i).1));
                    s.y = top + room as f32 * step + 7.0;
                    let y = s.y;
                    s.fill(SIDE, y - 0.5, wide, 0.5, LINE);
                    if room == lines {
                        break;
                    }
                }
            }
        });
        self.y += 14.0;
    }

    fn cells(&mut self, cells: &[Vec<String>], grid: &Grid, look: &dyn Fn(usize) -> (Role, Face, u32)) {
        let Grid { pad, step, size, .. } = *grid;
        let mut x = SIDE;
        let top = self.y + 3.0;
        for (i, (lines, w)) in cells.iter().zip(&grid.widths).enumerate() {
            let (role, face, color) = look(i);
            self.having(role, |s| {
                for (n, line) in lines.iter().enumerate() {
                    let free = (w - width(line.trim_end(), face, size)).max(0.0);
                    let shift = if grid.right[i] { free } else { 0.0 };
                    s.text(x + pad + shift, top + size + n as f32 * step, face, size, color, line.clone());
                }
            });
            x += w + 2.0 * pad;
        }
    }

    /// Everything, one block below the other.
    fn of(d: &Document) -> Self {
        let mut s = Self::new(d);
        s.title(&d.title);
        for line in [&d.subtitle, &d.made].into_iter().filter(|l| !l.is_empty()) {
            s.paragraph(line, 10.0, SOFT);
        }
        s.y += 6.0;
        let (y, wide) = (s.y, s.wide);
        s.fill(SIDE, y, wide, 1.5, MARK);
        s.y += 18.0;
        for b in &d.blocks {
            match b {
                Block::Heading { level, text } => s.heading(*level, text),
                Block::Text { text } => {
                    for p in text.split("\n\n").filter(|p| !p.trim().is_empty()) {
                        s.paragraph(p, 10.0, INK);
                        s.y += 6.0;
                    }
                }
                Block::List { items } => s.list(items),
                Block::Facts { items } => s.facts(items),
                Block::Table { table } => s.table(table),
                Block::Callout { tone, title, text } => s.callout(*tone, title, text),
                Block::Code { text } => s.code(text),
                Block::Tiles { tiles } => s.tiles(tiles),
                Block::Bars { title, bars, most } => s.bars(title, bars, *most),
            }
        }
        s
    }

    /// What stands at the foot of this page.
    fn foot(&self, d: &Document, n: usize) -> [Mark; 2] {
        let line = |x, text| {
            let what = What::Text { face: Face::Regular, size: 8.0, text };
            Mark { role: Role::Foot, x, y: self.size.1 - 30.0, color: SOFT, what }
        };
        let left = [d.title.as_str(), d.note.as_str()].into_iter().filter(|t| !t.is_empty());
        let left = left.map(|t| fit(t, Face::Regular)).collect::<Vec<_>>().join("  ·  ");
        let left = wrap(&left, Face::Regular, 8.0, self.wide - 80.0).swap_remove(0);
        let number = format!("{} of {}", n + 1, self.pages.len());
        [line(SIDE, left), line(SIDE + self.wide - width(&number, Face::Regular, 8.0), number)]
    }

    /// The parts with their places on the pages. One without content is left
    /// out, except a cell: the others in its row would move.
    fn structure(&self, mut places: Vec<Vec<Node>>) -> TagTree {
        let mut done: Vec<Option<TagGroup>> = self.parts.iter().map(|_| None).collect();
        // Every part has a higher number than the one it is in.
        for (i, part) in self.parts.iter().enumerate().rev() {
            let mut content = std::mem::take(&mut places[i]);
            content.extend(part.inside.iter().filter_map(|p| done[*p].take()).map(Node::Group));
            if i == WHOLE {
                return content.into();
            }
            if !content.is_empty() || matches!(part.kind, TagKind::TH(_) | TagKind::TD(_)) {
                done[i] = Some(TagGroup::with_children(part.kind.clone(), content));
            }
        }
        TagTree::new()
    }

    /// Headings to jump by, or at least the title.
    fn chapters(&self, d: &Document) -> Outline {
        let title = [(1, fit(&d.title, Face::Bold), 0, TOP)];
        let headings = if self.outline.is_empty() { title.as_slice() } else { &self.outline };
        let mut outline = Outline::new();
        let mut chapter: Option<OutlineNode> = None;
        for (level, text, page, y) in headings {
            let place = XyzDestination::new(*page, Point::from_xy(SIDE, y - 4.0));
            let node = OutlineNode::new(text.clone(), place);
            match (&mut chapter, level) {
                (Some(c), 2..) => c.push_child(node),
                _ => {
                    if let Some(done) = chapter.replace(node) {
                        outline.push_child(done);
                    }
                }
            }
        }
        if let Some(done) = chapter {
            outline.push_child(done);
        }
        outline
    }
}

fn paint(color: u32) -> Fill {
    let [_, r, g, b] = color.to_be_bytes();
    Fill { paint: rgb::Color::new(r, g, b).into(), ..Fill::default() }
}

fn put(surface: &mut Surface<'_>, m: &Mark, fonts: &[Font; 3]) {
    surface.set_fill(Some(paint(m.color)));
    match &m.what {
        What::Box { w, h } => {
            let mut path = PathBuilder::new();
            if let Some(rect) = Rect::from_xywh(m.x, m.y, *w, *h) {
                path.push_rect(rect);
            }
            if let Some(path) = path.finish() {
                surface.draw_path(&path);
            }
        }
        What::Text { face, size, text } => {
            let glyph = |(at, c): (usize, char)| {
                let Sign { glyph, width } = sign(c, *face)?;
                Some(KrillaGlyph::new(glyph, width / 1000.0, 0.0, 0.0, 0.0, at..at + c.len_utf8(), None))
            };
            let glyphs: Vec<KrillaGlyph> = text.char_indices().filter_map(glyph).collect();
            let font = fonts[*face as usize].clone();
            surface.draw_glyphs(Point::from_xy(m.x, m.y), &glyphs, font, text, *size, false);
        }
    }
}

/// Writes the pages. If it is to be `certain`, the file says that it keeps to
/// PDF/UA, and it is refused if something in it does not.
fn draw(s: &Sheet, d: &Document, fonts: &[Font; 3], certain: bool) -> Result<Vec<u8>, KrillaError> {
    let mut settings = SerializeSettings::default();
    let standard = ConfigurationBuilder::new().with_accessibility_validator(Accessibility::UA1).finish();
    if let (true, Ok(standard)) = (certain, standard) {
        settings.configuration = standard;
    }
    let mut pdf = krilla::Document::new_with(settings);
    let mut places: Vec<Vec<Node>> = s.parts.iter().map(|_| Vec::new()).collect();
    for (n, marks) in s.pages.iter().enumerate() {
        let size = PageSettings::from_wh(s.size.0, s.size.1).unwrap_or_default();
        let mut page = pdf.start_page_with(size);
        let mut surface = page.surface();
        let mut now = None;
        for m in marks.iter().chain(&s.foot(d, n)) {
            // What has the same role one after another is one piece.
            if now != Some(m.role) {
                if now.replace(m.role).is_some() {
                    surface.end_tagged();
                }
                let place: Identifier = surface.start_tagged(m.role.tag());
                if let Role::Part(p) = m.role {
                    places[p].push(place.into());
                }
            }
            put(&mut surface, m, fonts);
        }
        if now.is_some() {
            surface.end_tagged();
        }
        surface.finish();
        page.finish();
    }
    pdf.set_tag_tree(s.structure(places));
    pdf.set_outline(s.chapters(d));
    pdf.set_metadata(Metadata::new().title(d.title.clone()).creator("VERTEX".into()).language("en".into()));
    pdf.finish()
}

pub(crate) fn write(d: &Document) -> Result<Vec<u8>, String> {
    unpacked(d).map(pack)
}

/// The file as the library writes it.
pub(crate) fn unpacked(d: &Document) -> Result<Vec<u8>, String> {
    let fonts = FILES.map(|f| Font::new(f.to_vec().into(), 0));
    let [Some(regular), Some(bold), Some(mono)] = fonts else { return Err("a font is damaged".into()) };
    let fonts = [regular, bold, mono];
    let s = Sheet::of(d);
    let file = match draw(&s, d, &fonts, true) {
        // It is as readable as ever, only it must not claim more than is true.
        Err(KrillaError::Validation(_)) => draw(&s, d, &fonts, false),
        file => file,
    };
    file.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cell;
    use crate::tests::sample;

    #[test]
    fn lines_never_exceed_their_room() {
        let text =
            "Addresses 10.0.0.0/8,192.168.0.0/16 and averyveryverylongwordwithoutanyspaceinitatall → end";
        for face in [Face::Regular, Face::Bold, Face::Mono] {
            for room in [40.0, 90.0, 300.0] {
                let lines = wrap(text, face, 9.0, room);
                assert!(lines.iter().all(|l| width(l.trim_end(), face, 9.0) <= room + 0.01), "{lines:?}");
                // Read one after the other, the lines are the text.
                assert_eq!(lines.concat(), fit(text, face));
            }
        }
        assert_eq!(wrap("", Face::Regular, 9.0, 50.0), [""]);
        assert_eq!(wrap("Cafe\u{301}", Face::Regular, 9.0, 50.0), ["Café"]);
        assert_eq!(wrap("one\ntwo\n\nthree", Face::Regular, 9.0, 50.0), ["one ", "two ", "", "three"]);
    }

    /// The parts with their text, one per line, and the inner ones further to
    /// the right.
    fn told(s: &Sheet) -> String {
        fn tell(s: &Sheet, part: usize, depth: usize, out: &mut String) {
            let kind = match &s.parts[part].kind {
                TagKind::Hn(h) => format!("H{}", h.level()),
                kind => format!("{kind:?}").split('(').next().unwrap_or_default().to_owned(),
            };
            let text = text_of(s, |role| role == Role::Part(part));
            out.push_str(format!("{}{kind} {text}", "  ".repeat(depth)).trim_end());
            out.push('\n');
            s.parts[part].inside.iter().for_each(|p| tell(s, *p, depth + 1, out));
        }
        let mut out = String::new();
        s.parts[WHOLE].inside.iter().for_each(|p| tell(s, *p, 0, &mut out));
        out
    }

    fn text_of(s: &Sheet, wanted: impl Fn(Role) -> bool) -> String {
        let marks = s.pages.iter().flatten().filter(|m| wanted(m.role));
        marks
            .filter_map(|m| if let What::Text { text, .. } = &m.what { Some(text.as_str()) } else { None })
            .collect()
    }

    #[test]
    fn every_text_belongs_to_a_part_of_the_document() {
        let mut d = sample(2);
        d.heading(3, "Deep");
        let mut rest = Table::new("Uneven", &["A", "#B", "C"]);
        rest.rows = vec![vec!["1".into()], vec!["2".into(), "3".into(), "4".into(), "5".into()]];
        d.table(rest, "");
        let s = Sheet::of(&d);
        let addresses = "10.0.0.0/8, 192.168.0.0/16, 172.16.0.0/12, 2001:db8:aaaa:bbbb::/64";
        let expected = format!(
            "\
H1 Policy audit
P fw-1, 11.1.4
P 2026-12-22 10:00 from the running configuration
L
  LI
    Lbl Score
    LBody
      P 71
      P of 100
  LI
    Lbl Rules
    LBody
      P 240
      P
H2 Findings & <risks>
P A first paragraph.
P A second one with \"quotes\" -> and an arrow.
Div
  P Any to any
  P Rule 7 allows all.
L
  LI
    Lbl •
    LBody one
  LI
    Lbl •
    LBody two | pipes
L
  LI
    Lbl Model
    LBody PA-440
P
  Code set cli pager off
P
  Code   indented <tag>
L
  Caption By area
  LI
    Lbl Exposure
    LBody 4
  LI
    Lbl Hygiene
    LBody 9
H3 Rules
Table
  Caption Rules
  THead
    TR
      TH Position
      TH Name
      TH Source
      TH Verdict
  TBody
    TR
      TD 0
      TD =cmd|0
      TD {addresses}
      TD Shadowed
    TR
      TD 1
      TD =cmd|1
      TD {addresses}
      TD Shadowed
P Nothing was found.
H4 Deep
Table
  Caption Uneven
  THead
    TR
      TH A
      TH B
      TH C
  TBody
    TR
      TD 1
      TD
      TD
    TR
      TD 2
      TD 3
      TD 4
"
        );
        assert_eq!(told(&s), expected);
        assert!(s.pages.iter().flatten().all(|m| m.role != Role::Part(WHOLE)));
    }

    /// What is too long for its place is broken, and never cut.
    #[test]
    fn long_names_are_not_cut() {
        let long =
            |n: usize| format!("A very long name with many words {n} ").repeat(6).trim_end().to_owned();
        let mut d = Document::new(long(0), long(1));
        let tile =
            |n| crate::Tile { label: long(n), value: long(n + 1), note: long(n + 2), tone: Tone::Plain };
        d.blocks.push(Block::Tiles { tiles: vec![tile(10), tile(20), tile(30), tile(40)] });
        let bar = |n| crate::Bar { label: long(n), value: 1.0, text: long(n + 1), tone: Tone::Plain };
        d.blocks.push(Block::Bars { title: long(50), bars: vec![bar(51), bar(53)], most: None });
        d.blocks.push(Block::Facts { items: vec![(long(60), long(61)), (long(62), "short".into())] });
        d.blocks.push(Block::List { items: vec![long(63)] });
        d.blocks.push(Block::Callout { tone: Tone::Bad, title: long(64), text: long(65) });
        d.blocks.push(Block::Code { text: long(66) });
        let mut t = Table::new(long(67), &["Plain", "`Code", "#Number"]);
        t.row([Cell::toned(long(68), Tone::Bad), Cell::toned(long(69), Tone::Bad), "12,900".into()]);
        t.row([long(70).into(), long(71).into(), Cell::toned("1,234,567", Tone::Good)]);
        d.table(t, "");
        let s = Sheet::of(&d);
        let told = told(&s);
        for n in [0, 1, 10, 20, 30, 40].into_iter().chain(50..=54).chain(60..=71) {
            assert!(told.contains(&long(n)), "{n}: {told}");
        }
        everything_has_room(&s);
    }

    /// Nothing stands beyond the margins, or on top of something else.
    fn everything_has_room(s: &Sheet) {
        inside_the_margins(s);
        for marks in &s.pages {
            let places: Vec<(f32, f32, f32, f32)> = marks
                .iter()
                .filter_map(|m| match &m.what {
                    What::Text { face, size, text } => {
                        Some((m.x, m.x + width(text.trim_end(), *face, *size), m.y - size * 0.7, m.y))
                    }
                    What::Box { .. } => None,
                })
                .collect();
            for (i, a) in places.iter().enumerate() {
                for b in &places[i + 1..] {
                    assert!(a.1 <= b.0 || b.1 <= a.0 || a.3 <= b.2 || b.3 <= a.2, "{a:?} {b:?}");
                }
            }
        }
    }

    fn inside_the_margins(s: &Sheet) {
        for m in s.pages.iter().flatten() {
            let (x, bottom) = match &m.what {
                What::Text { face, size, text } => (m.x + width(text.trim_end(), *face, *size), m.y),
                What::Box { w, h } => (m.x + w, m.y + h),
            };
            assert!(x <= s.size.0 - SIDE + 0.1 && bottom <= s.size.1 - BOTTOM + 0.6, "{x} {bottom}");
        }
    }

    #[test]
    fn long_tables_fill_pages_without_running_over() {
        let mut d = sample(400);
        let long = "10.0.0.0/8, ".repeat(900);
        if let Some(Block::Table { table }) = d.blocks.iter_mut().find(|b| matches!(b, Block::Table { .. })) {
            // One row that is longer than a page.
            table.rows[3][2].text.clone_from(&long);
        }
        let s = Sheet::of(&d);
        assert!(s.pages.len() > 10, "{}", s.pages.len());
        everything_has_room(&s);
        // The head stands on every page, and is told once.
        assert_eq!(told(&s).matches("TH Verdict").count(), 1);
        let again = text_of(&s, |role| role == Role::Repeated).matches("Verdict").count();
        assert!((s.pages.len() - 2..s.pages.len()).contains(&again), "{again} of {}", s.pages.len());
        assert!(told(&s).contains(&format!("TD {}\n", long.trim_end())));
        assert!(write(&d).unwrap().len() > 20_000);
    }

    #[test]
    fn it_is_known_what_the_fonts_lack() {
        for text in ["", "Größe ≥ 3 → “ok”?", "a\tb\nc", "Łódź, İzmir, São Paulo"] {
            assert!(!lacks(text), "{text}");
        }
        for text in ["防火墙", "Αθήνα", "Москва?", "a\u{fffd}"] {
            assert!(lacks(text), "{text}");
        }
    }

    /// The library knows the standard, and refuses a file that says it keeps
    /// to it and does not.
    #[test]
    fn files_are_accessible_whatever_is_in_them() {
        let says_so = |d: &Document| {
            let file = write(d).unwrap();
            file.windows(12).any(|w| w == b"pdfuaid:part")
        };
        let odd = "a\u{a0}b e\u{301} o\u{308} − ∕ ⁄ ﬁ fi ffi 防火墙 جدار 🔥 \u{0}\u{7}\u{ad}\u{200b}\u{feff}\u{fffd}\u{e000}\tz";
        let mut d = Document::new(odd, odd);
        assert!(says_so(&d));
        d.heading(1, odd).heading(3, odd).text(odd);
        d.blocks.push(Block::Code { text: odd.into() });
        let mut t = Table::new(odd, &[odd, "", "`C"]);
        t.row([odd.into(), "".into(), odd.into()]);
        d.table(t, "");
        d.blocks.push(Block::Facts { items: vec![(String::new(), String::new()), (odd.into(), odd.into())] });
        assert!(says_so(&d) && says_so(&d.clean()));
        assert!(says_so(&sample(0)) && says_so(&sample(30)));
        // Without a title it cannot say so, but it is still written.
        assert!(!says_so(&Document::default()));
    }
}
