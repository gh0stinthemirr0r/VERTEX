//! One document, written as HTML, PDF, Excel, Word, Markdown, CSV or JSON.
//!
//! What is reported is decided elsewhere. Here a report is only a list of
//! blocks, so every kind of report comes out in every format.

mod docx;
mod html;
mod layout;
mod markdown;
mod pack;
mod pdf;
mod xlsx;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, thiserror::Error)]
#[error("The {format:?} file could not be written: {reason}")]
pub struct ReportError {
    pub format: Format,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    #[default]
    Plain,
    Good,
    Note,
    Warning,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    Html,
    Pdf,
    Xlsx,
    Docx,
    Markdown,
    Csv,
    Json,
}

impl Format {
    pub const ALL: [Self; 7] =
        [Self::Html, Self::Pdf, Self::Xlsx, Self::Docx, Self::Markdown, Self::Csv, Self::Json];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Pdf => "pdf",
            Self::Xlsx => "xlsx",
            Self::Docx => "docx",
            Self::Markdown => "md",
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }

    pub fn from_extension(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.extension().eq_ignore_ascii_case(text))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    #[default]
    Text,
    /// Right-aligned, and a real number in a spreadsheet.
    Number,
    /// Addresses, commands and other things to copy.
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    pub name: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    pub text: String,
    pub tone: Tone,
}

impl<T: Into<String>> From<T> for Cell {
    fn from(text: T) -> Self {
        Self { text: text.into(), tone: Tone::Plain }
    }
}

impl Cell {
    pub fn toned(text: impl Into<String>, tone: Tone) -> Self {
        Self { text: text.into(), tone }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Table {
    pub title: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
}

impl Table {
    /// Columns are given as `Name`, `#Number` or `` `Code ``.
    pub fn new(title: impl Into<String>, columns: &[&str]) -> Self {
        let column = |c: &&str| match c.split_at_checked(1) {
            Some(("#", name)) => Column { name: name.to_owned(), kind: Kind::Number },
            Some(("`", name)) => Column { name: name.to_owned(), kind: Kind::Code },
            _ => Column { name: (*c).to_owned(), kind: Kind::Text },
        };
        Self { title: title.into(), columns: columns.iter().map(column).collect(), rows: Vec::new() }
    }

    pub fn row<const N: usize>(&mut self, cells: [Cell; N]) {
        self.rows.push(cells.into());
    }

    /// Takes a column out.
    pub fn leave_out(&mut self, name: &str) {
        let Some(i) = self.columns.iter().position(|c| c.name == name) else { return };
        self.columns.remove(i);
        for r in self.rows.iter_mut().filter(|r| r.len() > i) {
            r.remove(i);
        }
    }

    /// Takes a column out that says nothing in any row.
    pub fn leave_out_idle(&mut self, name: &str) {
        let Some(i) = self.columns.iter().position(|c| c.name == name) else { return };
        let idle = |r: &Vec<Cell>| r.get(i).is_none_or(|c| c.text.is_empty() || c.text == "any");
        if self.rows.iter().all(idle) {
            self.leave_out(name);
        }
    }
}

/// A figure to be read at a glance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub note: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Bar {
    pub label: String,
    pub value: f64,
    /// The value as it should be read.
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Block {
    Heading {
        level: u8,
        text: String,
    },
    Text {
        text: String,
    },
    List {
        items: Vec<String>,
    },
    Facts {
        items: Vec<(String, String)>,
    },
    Table {
        table: Table,
    },
    Callout {
        tone: Tone,
        title: String,
        text: String,
    },
    Code {
        text: String,
    },
    Tiles {
        tiles: Vec<Tile>,
    },
    /// Bars are drawn against the largest value, or against `most`.
    Bars {
        title: String,
        bars: Vec<Bar>,
        most: Option<f64>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub title: String,
    pub subtitle: String,
    /// When and from what it was made.
    pub made: String,
    /// At the foot of every page.
    pub note: String,
    /// It is about devices that do not exist, and has to say so.
    #[serde(default)]
    pub simulated: bool,
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn new(title: impl Into<String>, subtitle: impl Into<String>) -> Self {
        Self { title: title.into(), subtitle: subtitle.into(), ..Self::default() }
    }

    pub fn heading(&mut self, level: u8, text: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Heading { level, text: text.into() });
        self
    }

    pub fn text(&mut self, text: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Text { text: text.into() });
        self
    }

    /// Adds a table, or says that there is nothing to show.
    pub fn table(&mut self, table: Table, empty: &str) -> &mut Self {
        if table.rows.is_empty() {
            return self.text(empty);
        }
        self.blocks.push(Block::Table { table });
        self
    }

    fn tables(&self) -> impl Iterator<Item = &Table> {
        self.blocks.iter().filter_map(|b| match b {
            Block::Table { table } => Some(table),
            _ => None,
        })
    }

    /// Every text in it.
    fn texts(&mut self) -> Vec<&mut String> {
        let mut out = vec![&mut self.title, &mut self.subtitle, &mut self.made, &mut self.note];
        for b in &mut self.blocks {
            match b {
                Block::Heading { text, .. } | Block::Text { text } | Block::Code { text } => out.push(text),
                Block::List { items } => out.extend(items),
                Block::Facts { items } => out.extend(items.iter_mut().flat_map(|(a, b)| [a, b])),
                Block::Table { table } => {
                    out.push(&mut table.title);
                    out.extend(table.columns.iter_mut().map(|c| &mut c.name));
                    out.extend(table.rows.iter_mut().flatten().map(|c| &mut c.text));
                }
                Block::Callout { title, text, .. } => out.extend([title, text]),
                Block::Tiles { tiles } => {
                    out.extend(tiles.iter_mut().flat_map(|t| [&mut t.label, &mut t.value, &mut t.note]));
                }
                Block::Bars { title, bars, .. } => {
                    out.push(title);
                    out.extend(bars.iter_mut().flat_map(|b| [&mut b.label, &mut b.text]));
                }
            }
        }
        out
    }

    /// The same without characters that could falsify what is shown, whatever
    /// a device or a file has put into a name.
    pub fn clean(&self) -> Self {
        let mut d = self.clone();
        for t in d.texts() {
            if t.contains('\r') {
                *t = t.replace("\r\n", "\n").replace('\r', "\n");
            }
            if t.contains(unwanted) {
                *t = t.replace(unwanted, "\u{fffd}");
            }
        }
        d
    }

    /// The same for reading: a table does not say again what the heading above
    /// it says.
    fn without_echo(mut self) -> Self {
        let mut above = self.title.clone();
        for b in &mut self.blocks {
            match b {
                Block::Heading { text, .. } => above.clone_from(text),
                Block::Table { table: Table { title, .. } } | Block::Bars { title, .. }
                    if *title == above =>
                {
                    title.clear();
                }
                _ => {}
            }
        }
        self
    }

    /// The same with a mark where everybody sees it, if it is simulated.
    pub fn marked(mut self) -> Self {
        if self.simulated {
            self.title.push_str(" (LAB)");
            let text = "The devices in this document are simulated by VERTEX. None of them exists.";
            let note =
                Block::Callout { tone: Tone::Warning, title: "From the lab".into(), text: text.into() };
            self.blocks.insert(0, note);
        }
        self
    }

    fn with_mark(self, format: Format) -> Self {
        let mut d = self.marked();
        // Rows are sorted and copied elsewhere, so each of them says it.
        if d.simulated && matches!(format, Format::Xlsx | Format::Csv) {
            for b in &mut d.blocks {
                let Block::Table { table } = b else { continue };
                for r in &mut table.rows {
                    r.resize(table.columns.len(), Cell::default());
                    r.push("simulated".into());
                }
                table.columns.push(Column { name: "Lab".into(), kind: Kind::Text });
            }
        }
        d
    }

    /// In a spreadsheet, every line of a longer text has a row of its own.
    /// There it is seen, found and copied, and none is lost because a cell
    /// holds no more.
    fn with_lines(mut self) -> Self {
        let mut above = self.title.clone();
        for b in &mut self.blocks {
            match b {
                Block::Heading { text, .. } => above.clone_from(text),
                Block::Code { text } => {
                    let mut table = Table::new(above.clone(), &["`Text"]);
                    table.rows = text.lines().map(|l| vec![l.into()]).collect();
                    *b = Block::Table { table };
                }
                _ => {}
            }
        }
        self
    }

    /// What limits everything else that is said.
    fn warnings(&self) -> impl Iterator<Item = (&str, &str)> {
        self.blocks.iter().filter_map(|b| match b {
            Block::Callout { tone: Tone::Warning | Tone::Bad, title, text } => {
                Some((title.as_str(), text.as_str()))
            }
            _ => None,
        })
    }

    pub fn write(&self, format: Format) -> Result<Vec<u8>, ReportError> {
        let failed = |reason: String| ReportError { format, reason };
        let mut d = self.clean();
        if matches!(format, Format::Xlsx | Format::Csv) {
            d = d.with_lines();
        }
        if format == Format::Pdf && d.texts().into_iter().any(|t| pdf::lacks(t)) {
            let title = "Some characters cannot be shown here".into();
            let text = "This file has only Latin letters. A question mark stands for every other one. \
                        Web pages, Word and Excel show them all."
                .into();
            d.blocks.insert(0, Block::Callout { tone: Tone::Note, title, text });
        }
        d = d.with_mark(format);
        if matches!(format, Format::Html | Format::Pdf | Format::Docx | Format::Markdown) {
            d = d.without_echo();
        }
        let d = &d;
        match format {
            Format::Html => Ok(html::write(d).into_bytes()),
            Format::Pdf => pdf::write(d).map_err(failed),
            Format::Xlsx => xlsx::write(d).map_err(|e| failed(e.to_string())),
            Format::Docx => docx::write(d).map_err(|e| failed(e.to_string())),
            Format::Markdown => Ok(markdown::write(d).into_bytes()),
            Format::Csv => Ok(csv(d).into_bytes()),
            Format::Json => serde_json::to_vec_pretty(d).map_err(|e| failed(e.to_string())),
        }
    }
}

/// Characters that move the cursor, change colours or turn the direction of
/// reading, and two that make a file unreadable for Word and Excel.
fn unwanted(c: char) -> bool {
    (c.is_control() && c != '\n' && c != '\t')
        || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')
}

/// All tables one below the other.
fn csv(d: &Document) -> String {
    let field = |text: &str| {
        // A spreadsheet would run a text that starts like a formula. Names of
        // rules and logged addresses come from anywhere.
        let formula = text.starts_with(['=', '+', '-', '@', '\t', '\r']) && text.parse::<f64>().is_err();
        let text = if formula { format!("'{text}") } else { text.to_owned() };
        if text.contains(['"', ',', '\n', '\r', ';']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text
        }
    };
    // The mark at the start tells Excel that this is UTF-8.
    let mut out = String::from("\u{feff}");
    let mut line = |cells: &[&str]| {
        out.push_str(&cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    };
    // Without a table, everything else that was said is the answer.
    if d.tables().next().is_none() {
        line(&[&d.title, &d.subtitle]);
        for b in &d.blocks {
            match b {
                Block::Heading { text, .. } | Block::Text { text } | Block::Code { text } => line(&[text]),
                Block::List { items } => items.iter().for_each(|i| line(&[i])),
                Block::Facts { items } => items.iter().for_each(|(name, value)| line(&[name, value])),
                Block::Callout { title, text, .. } => line(&[title, text]),
                Block::Tiles { tiles } => tiles.iter().for_each(|t| line(&[&t.label, &t.value, &t.note])),
                Block::Bars { title, bars, .. } => {
                    line(&[title]);
                    bars.iter().for_each(|b| line(&[&b.label, &b.text]));
                }
                Block::Table { .. } => {}
            }
        }
        return out;
    }
    let several = d.tables().count() > 1;
    for (i, t) in d.tables().enumerate() {
        if several {
            if i > 0 {
                line(&[]);
            }
            line(&[&t.title]);
        }
        line(&t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>());
        for r in &t.rows {
            let cells: Vec<String> = r
                .iter()
                .enumerate()
                .map(|(i, c)| match number(&c.text) {
                    Some((plain, _)) if t.columns.get(i).is_some_and(|c| c.kind == Kind::Number) => plain,
                    _ => c.text.clone(),
                })
                .collect();
            line(&cells.iter().map(String::as_str).collect::<Vec<_>>());
        }
    }
    // Rows that are not all, or not certain, must not look as if they were.
    for (i, (title, text)) in d.warnings().enumerate() {
        if i == 0 {
            line(&[]);
        }
        line(&[title, text]);
    }
    out
}

/// A number as other programs read it, without the marks between thousands.
fn number(text: &str) -> Option<(String, f64)> {
    let plain = text.replace(['\u{202f}', '\u{a0}', ','], "");
    let n = plain.parse::<f64>().ok().filter(|n| n.is_finite())?;
    Some((plain, n))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn sample(rows: usize) -> Document {
        let mut d = Document::new("Policy audit", "fw-1, 11.1.4");
        d.made = "2026-12-22 10:00 from the running configuration".into();
        d.note = "Internal".into();
        d.blocks.push(Block::Tiles {
            tiles: vec![
                Tile {
                    label: "Score".into(),
                    value: "71".into(),
                    note: "of 100".into(),
                    tone: Tone::Warning,
                },
                Tile { label: "Rules".into(), value: "240".into(), note: String::new(), tone: Tone::Plain },
            ],
        });
        d.heading(1, "Findings & <risks>");
        d.text("A first paragraph.\n\nA second one with \"quotes\" → and an arrow.");
        d.blocks.push(Block::Callout {
            tone: Tone::Bad,
            title: "Any to any".into(),
            text: "Rule 7 allows all.".into(),
        });
        d.blocks.push(Block::List { items: vec!["one".into(), "two | pipes".into()] });
        d.blocks.push(Block::Facts { items: vec![("Model".into(), "PA-440".into())] });
        d.blocks.push(Block::Code { text: "set cli pager off\n  indented <tag>".into() });
        let bar = |label: &str, value: f64, tone| Bar {
            label: label.into(),
            value,
            text: format!("{value}"),
            tone,
        };
        d.blocks.push(Block::Bars {
            title: "By area".into(),
            bars: vec![bar("Exposure", 4.0, Tone::Bad), bar("Hygiene", 9.0, Tone::Note)],
            most: None,
        });
        d.heading(2, "Rules");
        let mut t = Table::new("Rules", &["#Position", "Name", "`Source", "Verdict"]);
        for n in 0..rows {
            t.row([
                n.to_string().into(),
                format!("=cmd|{n}").into(),
                "10.0.0.0/8, 192.168.0.0/16, 172.16.0.0/12, 2001:db8:aaaa:bbbb::/64".into(),
                Cell::toned("Shadowed", Tone::Warning),
            ]);
        }
        d.table(t, "No rules.");
        d.table(Table::new("Empty", &["A"]), "Nothing was found.");
        d
    }

    /// Nobody may take a report about devices that do not exist for a real one,
    /// whichever format it is in and wherever a part of it is copied to.
    #[test]
    fn what_comes_from_the_lab_says_so() {
        let mut d = sample(3);
        for f in [Format::Html, Format::Markdown, Format::Csv, Format::Json] {
            let real = String::from_utf8(d.write(f).unwrap()).unwrap();
            assert!(!real.contains("LAB") && !real.contains("simulated by"), "{f:?}: {real}");
        }
        d.simulated = true;
        for f in [Format::Html, Format::Markdown, Format::Json] {
            let out = String::from_utf8(d.write(f).unwrap()).unwrap();
            assert!(
                out.contains("Policy audit (LAB)") && out.contains("None of them exists"),
                "{f:?}: {out}"
            );
        }
        let rows = String::from_utf8(d.write(Format::Csv).unwrap()).unwrap();
        // Three rules, and two lines of commands.
        assert_eq!(rows.lines().filter(|l| l.ends_with(",simulated")).count(), 5, "{rows}");
        assert_eq!(rows.lines().filter(|l| l.ends_with(",Lab")).count(), 2, "{rows}");
        assert!(rows.contains("None of them exists"), "{rows}");
        let marked = d.clean().with_mark(Format::Xlsx);
        let Some(Block::Table { table }) = marked.blocks.iter().find(|b| matches!(b, Block::Table { .. }))
        else {
            panic!("no table: {marked:?}")
        };
        assert_eq!(table.columns.last().unwrap().name, "Lab");
        assert!(
            table.rows.iter().all(|r| r.len() == table.columns.len() && r[r.len() - 1].text == "simulated")
        );
        for f in [Format::Pdf, Format::Docx, Format::Xlsx] {
            assert!(!d.write(f).unwrap().is_empty());
        }
    }

    #[test]
    fn every_format_is_written() {
        let d = sample(300);
        for f in Format::ALL {
            let out = d.write(f).unwrap();
            let start: &[u8] = match f {
                Format::Html => b"<!doctype html>",
                Format::Pdf => b"%PDF-",
                Format::Xlsx | Format::Docx => b"PK",
                Format::Markdown => b"# Policy audit",
                Format::Csv => "\u{feff}Findings & <risks>\r\nText\r\nset cli pager off\r\n".as_bytes(),
                Format::Json => b"{",
            };
            assert!(out.starts_with(start), "{f:?}");
            assert_eq!(Format::from_extension(f.extension()), Some(f));
        }
    }

    /// What somebody reads in a file, without its markup and white space.
    fn readable(format: Format, out: &[u8]) -> String {
        let packed = |from: &str| -> String {
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(out)).unwrap();
            let names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
            let parts = names.iter().filter(|n| n.starts_with(from) && n.ends_with(".xml"));
            parts.map(|n| std::io::read_to_string(zip.by_name(n).unwrap()).unwrap()).collect()
        };
        let text = match format {
            Format::Docx => packed("word/"),
            Format::Xlsx => packed("xl/"),
            _ => String::from_utf8(out.to_vec()).unwrap(),
        };
        let mut plain = String::new();
        let mut rest = text.as_str();
        if matches!(format, Format::Docx | Format::Xlsx | Format::Html) {
            while let Some((before, tag)) = rest.split_once('<') {
                plain.push_str(before);
                rest = tag.split_once('>').map_or("", |t| t.1);
            }
        }
        plain.push_str(rest);
        for (code, sign) in [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&amp;", "&")] {
            plain = plain.replace(code, sign);
        }
        match format {
            Format::Markdown => plain.retain(|c| c != '\\'),
            Format::Csv => plain = plain.replace("\"\"", "\""),
            _ => {}
        }
        squeezed(&plain)
    }

    fn squeezed(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '\u{200b}' | '\u{2060}' | '\u{ad}'))
            .collect()
    }

    /// A file holds everything that was to be reported. A list of rows for
    /// other programs is the exception, and says what limits the rows.
    #[test]
    fn nothing_is_lost_on_the_way() {
        let whole = sample(3);
        let mut words = whole.clone();
        words.blocks.retain(|b| !matches!(b, Block::Table { .. } | Block::Code { .. }));
        words.note.clear();
        words.made.clear();
        let all = [Format::Html, Format::Docx, Format::Markdown, Format::Xlsx].map(|f| (f, &whole));
        for (format, d) in all.into_iter().chain([(Format::Csv, &words)]) {
            let out = readable(format, &d.write(format).unwrap());
            for text in d.clone().without_echo().texts() {
                for line in text.lines() {
                    assert!(out.contains(&squeezed(line)), "{format:?} has lost ‘{line}’: {out}");
                }
            }
        }
    }

    #[test]
    fn every_line_of_commands_has_a_row() {
        let mut d = Document::new("Clean up", "");
        d.heading(1, "Commands");
        d.blocks.push(Block::Code { text: "delete a\ndelete b, c".into() });
        assert_eq!(csv(&d.clone().with_lines()), "\u{feff}Text\r\ndelete a\r\n\"delete b, c\"\r\n");
        d.heading(1, "To undo it");
        d.blocks.push(Block::Code { text: "set a".into() });
        let both = String::from_utf8(d.write(Format::Csv).unwrap()).unwrap();
        assert!(both.ends_with("\r\n\r\nTo undo it\r\nText\r\nset a\r\n"), "{both}");
    }

    #[test]
    fn rows_that_are_not_all_say_so() {
        let mut d = Document::new("Exposure", "");
        let warn = |tone| Block::Callout { tone, title: "Not everything".into(), text: "Too large.".into() };
        d.blocks.push(warn(Tone::Good));
        let mut t = Table::new("Ways in", &["Rule", "#Hits"]);
        t.row(["1,234".into(), "1,234".into()]);
        d.table(t, "");
        // A number has no marks in it, and a name stays as it is.
        let all = "\u{feff}Rule,Hits\r\n\"1,234\",1234\r\n";
        assert_eq!(csv(&d), all);
        d.blocks.push(warn(Tone::Warning));
        assert_eq!(csv(&d), format!("{all}\r\nNot everything,Too large.\r\n"));
    }

    #[test]
    fn formulas_are_not_run() {
        let text = String::from_utf8(sample(1).write(Format::Csv).unwrap()).unwrap();
        assert!(text.contains(",'=cmd|0,") && text.contains("\"10.0.0.0/8, "), "{text}");
        let mut t = Table::new("", &["a"]);
        t.row(["-5".into()]);
        t.row(["-x \"y\"".into()]);
        let mut d = Document::new("", "");
        d.table(t, "");
        assert_eq!(csv(&d), "\u{feff}a\r\n-5\r\n\"'-x \"\"y\"\"\"\r\n");
    }

    #[test]
    fn names_cannot_falsify_a_report() {
        let evil = "a\u{1b}[8mhidden\u{9b}0m\u{202e}txt\r\nnext\rlast\tend\u{7}";
        let mut d = sample(1);
        d.texts().into_iter().for_each(|t| *t = evil.to_owned());
        assert!(
            d.clean()
                .texts()
                .into_iter()
                .all(|t| t == "a\u{fffd}[8mhidden\u{fffd}0m\u{fffd}txt\nnext\nlast\tend\u{fffd}")
        );
        for f in [Format::Html, Format::Markdown, Format::Csv, Format::Json] {
            let text = String::from_utf8(d.write(f).unwrap()).unwrap();
            assert!(text.contains("hidden") && !text.contains(unwanted_in_files), "{f:?}");
        }
    }

    /// Lines of a CSV file end with both characters.
    fn unwanted_in_files(c: char) -> bool {
        unwanted(c) && c != '\r'
    }

    #[test]
    fn a_table_does_not_repeat_its_heading() {
        let count = |format| {
            let mut d = Document::new("Report", "");
            for title in ["Report", "Rules", "Other"] {
                let mut t = Table::new(title, &["a"]);
                t.row(["x".into()]);
                if title == "Rules" {
                    d.heading(1, "Rules");
                }
                d.table(t, "");
            }
            let text = String::from_utf8(d.write(format).unwrap()).unwrap();
            ["Rules", "Other"].map(|t| text.matches(t).count())
        };
        assert_eq!(count(Format::Markdown), [1, 1]);
        // Here a table has nothing else to tell what it is.
        assert_eq!(count(Format::Csv), [1, 1]);
    }

    #[test]
    fn an_empty_document_is_a_document() {
        for f in Format::ALL {
            Document::new("Empty", "").write(f).unwrap();
        }
    }
}
