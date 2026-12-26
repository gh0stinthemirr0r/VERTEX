//! A workbook with one sheet per table, ready to filter.

use crate::{Block, Cell, Document, Kind, Table, Tone, number};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Url, Workbook, XlsxError};
use std::collections::HashSet;

/// Most characters and rows that Excel accepts.
const CELL: usize = 32_700;
const ROWS: usize = 1_048_000;

fn color(tone: Tone) -> Option<Color> {
    Some(Color::RGB(match tone {
        Tone::Plain => return None,
        Tone::Good => 0x1A_7F37,
        Tone::Note => 0x0B_6BCB,
        Tone::Warning => 0x9A_6700,
        Tone::Bad => 0xC0_262D,
    }))
}

/// A sheet name that Excel accepts and no other sheet has.
fn sheet_name(title: &str, used: &mut HashSet<String>) -> String {
    let clean: String = title.chars().filter(|c| !r"[]:*?/\'".contains(*c) && !c.is_control()).collect();
    let clean = if clean.trim().is_empty() { "Table" } else { clean.trim() };
    let base: String = clean.chars().take(27).collect();
    let names = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base} {n}")));
    let name = names.into_iter().find(|n| !used.contains(&n.to_lowercase())).unwrap_or(base);
    used.insert(name.to_lowercase());
    name
}

/// As much of a text as a cell holds, and how much that leaves out.
fn cut(text: &str) -> String {
    let all = text.chars().count();
    if all <= CELL {
        return text.to_owned();
    }
    let kept = CELL - 100;
    let mut out: String = text.chars().take(kept).collect();
    out.push_str(&format!("… and {} more characters, which do not fit into a cell", all - kept));
    out
}

/// The parts of a table that fit on a sheet, each with the name of its sheet.
fn sheets<'a>(t: &'a Table, used: &mut HashSet<String>) -> Vec<(String, &'a [Vec<Cell>])> {
    let parts = if t.rows.is_empty() { vec![t.rows.as_slice()] } else { t.rows.chunks(ROWS).collect() };
    parts.into_iter().map(|p| (sheet_name(&t.title, used), p)).collect()
}

pub(crate) fn write(d: &Document) -> Result<Vec<u8>, XlsxError> {
    let mut book = Workbook::new();
    let mut used = HashSet::new();
    let summary = sheet_name("Summary", &mut used);
    let tables: Vec<_> = d.tables().map(|t| (t, sheets(t, &mut used))).collect();
    let mut following = tables.iter();
    let bold = Format::new().set_bold();
    let title = Format::new().set_bold().set_font_size(16);
    let soft = Format::new().set_font_color(Color::RGB(0x56_6473));
    let wrap = Format::new().set_text_wrap().set_align(FormatAlign::Top);

    // Everything that is not a table goes to the first sheet, line by line,
    // with links to the sheets of the tables.
    let first = book.add_worksheet();
    first.set_name(summary)?.set_column_width(0, 34)?.set_column_width(1, 90)?;
    first.write_with_format(0, 0, &d.title, &title)?;
    let mut row = 1;
    for line in [&d.subtitle, &d.made, &d.note].into_iter().filter(|l| !l.is_empty()) {
        first.write_with_format(row, 0, line, &soft)?;
        row += 1;
    }
    row += 1;
    let mut above = d.title.as_str();
    for b in &d.blocks {
        let pairs: Vec<(String, String, Tone)> = match b {
            Block::Heading { text, .. } => {
                above = text;
                row += 1;
                first.write_with_format(row, 0, cut(text), &bold)?;
                row += 1;
                continue;
            }
            Block::Text { text } | Block::Code { text } => vec![(String::new(), text.clone(), Tone::Plain)],
            Block::List { items } => items.iter().map(|i| (String::new(), i.clone(), Tone::Plain)).collect(),
            Block::Facts { items } => {
                items.iter().map(|(k, v)| (k.clone(), v.clone(), Tone::Plain)).collect()
            }
            Block::Callout { tone, title, text } => vec![(title.clone(), text.clone(), *tone)],
            Block::Tiles { tiles } => tiles
                .iter()
                .map(|t| (t.label.clone(), format!("{} {}", t.value, t.note).trim_end().to_owned(), t.tone))
                .collect(),
            Block::Bars { title, bars, .. } => {
                if !title.is_empty() && title != above {
                    first.write_with_format(row, 0, cut(title), &bold)?;
                    row += 1;
                }
                bars.iter().map(|b| (b.label.clone(), b.text.clone(), b.tone)).collect()
            }
            Block::Table { .. } => {
                for (name, rows) in following.next().map_or(&[][..], |(_, s)| s.as_slice()) {
                    let count =
                        if rows.len() == 1 { "1 row".to_owned() } else { format!("{} rows", rows.len()) };
                    let to = Url::new(format!("internal:'{name}'!A1"))
                        .set_text(format!("Sheet ‘{name}’, {count}"));
                    first.write_url(row, 1, to)?;
                    row += 1;
                }
                continue;
            }
        };
        for (name, text, tone) in pairs {
            let format = color(tone).map_or(wrap.clone(), |c| wrap.clone().set_font_color(c));
            if !name.is_empty() {
                first.write_with_format(row, 0, cut(&name), &wrap)?;
            }
            first.write_with_format(row, 1, cut(&text), &format)?;
            row += 1;
        }
    }

    let head = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xE8_EEF4))
        .set_border_bottom(FormatBorder::Thin)
        .set_text_wrap();
    for (t, name, rows) in tables.iter().flat_map(|(t, s)| s.iter().map(move |(name, rows)| (t, name, rows)))
    {
        let sheet = book.add_worksheet();
        sheet.set_name(name)?.set_freeze_panes(1, 0)?;
        for (i, c) in t.columns.iter().enumerate() {
            let i = i as u16;
            sheet.write_with_format(0, i, &c.name, &head)?;
            let longest = |r: &Vec<crate::Cell>| {
                r.get(usize::from(i))
                    .map_or(0, |c| c.text.lines().map(|l| l.chars().count()).max().unwrap_or(0))
            };
            let width = rows.iter().take(500).map(longest).max().unwrap_or(0).max(c.name.chars().count());
            sheet.set_column_width(i, (width as f64 * 1.05 + 3.0).min(70.0))?;
        }
        let code = wrap.clone().set_font_name("Consolas").set_font_size(10);
        for (r, cells) in rows.iter().enumerate() {
            let r = r as u32 + 1;
            for (i, c) in cells.iter().enumerate() {
                let kind = t.columns.get(i).map_or(Kind::Text, |c| c.kind);
                let base = if kind == Kind::Code { &code } else { &wrap };
                let format = color(c.tone).map_or(base.clone(), |x| base.clone().set_font_color(x));
                let i = i as u16;
                // Always written as text or number, never as a formula.
                match number(&c.text) {
                    Some((_, n)) if kind == Kind::Number => {
                        sheet.write_number_with_format(r, i, n, &format)?
                    }
                    _ => sheet.write_string_with_format(r, i, cut(&c.text), &format)?,
                };
            }
        }
        if !t.columns.is_empty() {
            sheet.autofilter(0, 0, rows.len() as u32, t.columns.len() as u16 - 1)?;
        }
    }
    book.save_to_buffer()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_names_are_accepted_and_unique() {
        let mut used = HashSet::new();
        assert_eq!(sheet_name("Rules: a/b", &mut used), "Rules ab");
        assert_eq!(sheet_name("rules ab", &mut used), "rules ab 2");
        assert_eq!(sheet_name("", &mut used), "Table");
        assert_eq!(sheet_name(&"x".repeat(80), &mut used).len(), 27);
    }

    #[test]
    fn what_does_not_fit_is_not_lost() {
        let mut t = Table::new("Sessions", &["a"]);
        t.rows = vec![Vec::new(); ROWS + 5];
        let all: Vec<_> = sheets(&t, &mut HashSet::new()).iter().map(|(n, r)| (n.clone(), r.len())).collect();
        assert_eq!(all, [("Sessions".to_owned(), ROWS), ("Sessions 2".to_owned(), 5)]);
        t.rows.clear();
        assert_eq!(sheets(&t, &mut HashSet::new()).len(), 1);

        assert_eq!(cut("short"), "short");
        let long = cut(&"x".repeat(CELL + 1));
        assert!(long.ends_with("x… and 101 more characters, which do not fit into a cell"), "{long}");
        assert!(long.chars().count() <= CELL);
    }
}
