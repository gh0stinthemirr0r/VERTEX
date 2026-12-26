//! Reports as text for a terminal.

use anstyle::{AnsiColor, Style};
use std::fmt::Write;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
use vertex_report::{Block, Cell, Document, Kind, Table, Tone};

/// Columns the terminal has, or enough for a log file.
pub fn width() -> usize {
    terminal_size::terminal_size().map_or(160, |(w, _)| usize::from(w.0)).clamp(40, 240)
}

fn style(t: Tone) -> Style {
    let colour = |c: AnsiColor| Style::new().fg_color(Some(c.into()));
    match t {
        Tone::Plain => Style::new(),
        Tone::Good => colour(AnsiColor::Green),
        Tone::Note => colour(AnsiColor::Cyan),
        Tone::Warning => colour(AnsiColor::Yellow),
        Tone::Bad => colour(AnsiColor::Red),
    }
}

/// Breaks text into lines of at most `room` columns: between words, within
/// long names after a hyphen, and elsewhere only if nothing else is left.
fn wrap(text: &str, room: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let (mut now, mut used) = (String::new(), 0);
        let words = line.split_inclusive([' ', ',']).flat_map(|w| {
            let long = w.trim_end().width() > room;
            w.split_inclusive(move |c| long && ['-', '_', '/', '.'].contains(&c))
        });
        for word in words {
            let wide = word.trim_end().width();
            if used > 0 && used + wide > room {
                out.push(std::mem::take(&mut now).trim_end().to_owned());
                used = 0;
            }
            for c in word.chars() {
                let w = c.width().unwrap_or(0);
                if used + w > room && !c.is_whitespace() {
                    out.push(std::mem::take(&mut now));
                    used = 0;
                }
                now.push(c);
                used += w;
            }
        }
        out.push(now.trim_end().to_owned());
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// The least room for each column. Every one needs a word of its heading, and
/// more so that no word in it is broken, as far as there is room for that. The
/// first column with text has what people look for, so it goes first.
fn least(t: &Table, wanted: &[usize], total: usize) -> Vec<usize> {
    let widest = |words: &mut dyn Iterator<Item = &str>| words.map(UnicodeWidthStr::width).max().unwrap_or(0);
    let column = |(i, wanted): (usize, &usize)| {
        // As they are wrapped: a comma belongs to the word before it.
        let cells = t.rows.iter().filter_map(|r| r.get(i)).flat_map(|c| c.text.lines());
        let words = cells.flat_map(|l| l.split_inclusive([' ', ','])).map(str::trim_end);
        let whole = widest(&mut words.flat_map(|w| w.split_inclusive(['-', '_'])));
        let least = widest(&mut t.columns[i].name.split(' ')).max(6).min(*wanted);
        (least, whole.min(*wanted).max(least))
    };
    let (mut out, whole): (Vec<usize>, Vec<usize>) = wanted.iter().enumerate().map(column).unzip();
    let room = total.saturating_sub(2 * wanted.len().saturating_sub(1));
    let first = t.columns.iter().position(|c| c.kind != Kind::Number);
    let fits = |out: &[usize], i: usize, more: usize| out.iter().sum::<usize>() - out[i] + more <= room;
    if let Some(i) = first.filter(|i| fits(&out, *i, whole[*i])) {
        out[i] = whole[i];
    }
    // The others grow together, so that none of them takes it all.
    let up_to = |most: usize| -> Vec<usize> {
        out.iter().zip(&whole).map(|(least, whole)| (*whole).min(most).max(*least)).collect()
    };
    let best = (0..=room).rev().map(up_to).find(|l| l.iter().sum::<usize>() <= room);
    best.unwrap_or(out)
}

/// Room for each column: narrow ones get what they need, and the wide ones
/// share the rest.
fn rooms(wanted: &[usize], least: &[usize], total: usize) -> Vec<usize> {
    let mut out = wanted.to_vec();
    let mut left = total.saturating_sub(2 * wanted.len().saturating_sub(1)).max(least.iter().sum());
    let mut open: Vec<usize> = (0..wanted.len()).collect();
    while !open.is_empty() {
        let share = left / open.len();
        // What needs less than its share, or cannot do with it, is settled.
        let settled: Vec<(usize, usize)> = open
            .iter()
            .filter_map(|i| {
                if least[*i] > share {
                    Some((*i, least[*i]))
                } else {
                    (wanted[*i] <= share).then_some((*i, wanted[*i]))
                }
            })
            .collect();
        if settled.is_empty() {
            for i in &open {
                out[*i] = share;
            }
            break;
        }
        for (i, room) in &settled {
            out[*i] = *room;
            left = left.saturating_sub(*room);
        }
        open.retain(|i| settled.iter().all(|(s, _)| s != i));
    }
    out
}

fn table(out: &mut String, t: &Table, total: usize) {
    // Columns without a single entry only take room away.
    let used: Vec<usize> = (0..t.columns.len())
        .filter(|i| t.rows.iter().any(|r| r.get(*i).is_some_and(|c| !c.text.is_empty())))
        .collect();
    let pick = |r: &Vec<Cell>| used.iter().filter_map(|i| r.get(*i).cloned()).collect();
    let t = &Table {
        title: t.title.clone(),
        columns: used.iter().filter_map(|i| t.columns.get(*i).cloned()).collect(),
        rows: t.rows.iter().map(pick).collect(),
    };
    let longest = |i: usize| {
        let cells = t.rows.iter().filter_map(|r| r.get(i)).flat_map(|c| c.text.lines());
        cells.map(UnicodeWidthStr::width).max().unwrap_or(0).max(t.columns[i].name.width())
    };
    let wanted: Vec<usize> = (0..t.columns.len()).map(longest).collect();
    // What is the same in every row is said once, if that makes room for the rest.
    let gaps = 2 * wanted.len().saturating_sub(1);
    if t.rows.len() > 1 && wanted.iter().sum::<usize>() + gaps > total {
        let same = |i: usize| i > 1 && t.rows.iter().all(|r| r[i].text == t.rows[0][i].text);
        let (gone, kept): (Vec<usize>, Vec<usize>) = (0..t.columns.len()).partition(|i| same(*i));
        if !gone.is_empty() {
            let pick = |r: &Vec<Cell>| kept.iter().map(|i| r[*i].clone()).collect();
            let short = Table {
                title: t.title.clone(),
                columns: kept.iter().map(|i| t.columns[*i].clone()).collect(),
                rows: t.rows.iter().map(pick).collect(),
            };
            table(out, &short, total);
            let said: Vec<String> =
                gone.iter().map(|i| format!("{} {}", t.columns[*i].name, t.rows[0][*i].text)).collect();
            let dim = Style::new().dimmed();
            for line in wrap(&format!("In every row: {}", said.join(" · ")), total) {
                let _ = writeln!(out, "{dim}{line}{dim:#}");
            }
            return;
        }
    }
    let rooms = rooms(&wanted, &least(t, &wanted, total), total);
    let pad = |text: &str, i: usize| {
        let blank = " ".repeat(rooms[i].saturating_sub(text.width()));
        if t.columns[i].kind == Kind::Number { format!("{blank}{text}") } else { format!("{text}{blank}") }
    };
    let bold = Style::new().bold();
    let heads: Vec<Vec<String>> =
        t.columns.iter().enumerate().map(|(i, c)| wrap(&c.name, rooms[i])).collect();
    for n in 0..heads.iter().map(Vec::len).max().unwrap_or(0) {
        let line: Vec<String> =
            heads.iter().enumerate().map(|(i, h)| pad(h.get(n).map_or("", String::as_str), i)).collect();
        let _ = writeln!(out, "{bold}{}{bold:#}", line.join("  ").trim_end());
    }
    let dim = Style::new().dimmed();
    let line: Vec<String> = rooms.iter().map(|w| "─".repeat(*w)).collect();
    let _ = writeln!(out, "{dim}{}{dim:#}", line.join("  "));
    for r in &t.rows {
        let cells: Vec<(Vec<String>, Tone)> =
            r.iter().enumerate().map(|(i, c): (usize, &Cell)| (wrap(&c.text, rooms[i]), c.tone)).collect();
        for n in 0..cells.iter().map(|c| c.0.len()).max().unwrap_or(0) {
            let mut line = String::new();
            for (i, (text, tone)) in cells.iter().enumerate() {
                let part = pad(text.get(n).map_or("", String::as_str), i);
                let part = if i + 1 == cells.len() { part.trim_end() } else { &part };
                let s = style(*tone);
                let _ = write!(line, "{}{s}{part}{s:#}", if i > 0 { "  " } else { "" });
            }
            let _ = writeln!(out, "{line}");
        }
    }
}

pub fn terminal(d: &Document, total: usize) -> String {
    let d = &d.clean();
    let mut out = String::new();
    let (bold, dim) = (Style::new().bold(), Style::new().dimmed());
    let _ = writeln!(out, "{bold}{}{bold:#}", d.title);
    if !d.subtitle.is_empty() {
        let _ = writeln!(out, "{dim}{}{dim:#}", d.subtitle);
    }
    let prose = total.min(100);
    for b in &d.blocks {
        out.push('\n');
        match b {
            Block::Heading { level, text } => {
                let mark = if *level <= 1 { "━" } else { "─" };
                let _ = writeln!(
                    out,
                    "{bold}{text}{bold:#}\n{dim}{}{dim:#}",
                    mark.repeat(text.width().min(total))
                );
            }
            Block::Text { text } => out.push_str(&(wrap(text, prose).join("\n") + "\n")),
            Block::List { items } => {
                for i in items {
                    let _ = writeln!(out, "- {}", wrap(i, prose - 2).join("\n  "));
                }
            }
            Block::Facts { items } => {
                let wide = items.iter().map(|(n, _)| n.width()).max().unwrap_or(0);
                for (name, value) in items {
                    let lines = wrap(value, total.saturating_sub(wide + 2).max(20));
                    let gap = format!("\n{}", " ".repeat(wide + 2));
                    let blank = " ".repeat(wide - name.width());
                    let _ = writeln!(out, "{dim}{name}{dim:#}{blank}  {}", lines.join(&gap));
                }
            }
            Block::Table { table: t } => table(&mut out, t, total),
            Block::Callout { tone, title, text } => {
                let s = style(*tone).bold();
                let _ = writeln!(out, "{s}{title}{s:#}");
                if !text.is_empty() {
                    let _ = writeln!(out, "{}", wrap(text, prose).join("\n"));
                }
            }
            Block::Code { text } => {
                for l in text.lines() {
                    let _ = writeln!(out, "    {l}");
                }
            }
            Block::Tiles { tiles } => {
                for t in tiles {
                    let s = style(t.tone).bold();
                    let note = if t.note.is_empty() { String::new() } else { format!("  {}", t.note) };
                    let _ = writeln!(out, "{:<24}{s}{}{s:#}{dim}{note}{dim:#}", t.label, t.value);
                }
            }
            Block::Bars { title, bars, most } => {
                if !title.is_empty() {
                    let _ = writeln!(out, "{bold}{title}{bold:#}");
                }
                let most = most.unwrap_or_else(|| bars.iter().map(|b| b.value).fold(0.0, f64::max));
                let wide = bars.iter().map(|b| b.label.width()).max().unwrap_or(0);
                for b in bars {
                    let long = if most > 0.0 {
                        (b.value / most * 30.0).round().clamp(0.0, 30.0) as usize
                    } else {
                        0
                    };
                    let s = style(b.tone);
                    let blank = " ".repeat(wide - b.label.width());
                    let _ = writeln!(
                        out,
                        "{}{blank}  {s}{}{s:#}{dim}{}{dim:#}  {}",
                        b.label,
                        "█".repeat(long),
                        "░".repeat(30 - long),
                        b.text
                    );
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_wider_than_the_terminal() {
        let mut t = Table::new("T", &["Name", "`Addresses", "What it does"]);
        let long = "10.0.0.0/8, ".repeat(30);
        t.row(["a".into(), long.as_str().into(), "verylongwordwithoutanyblank".repeat(5).as_str().into()]);
        t.row(["Zürich–日本語".into(), "10.1.1.1".into(), "short".into()]);
        let mut d = Document::new("Title", "Sub");
        d.table(t, "");
        for total in [40, 80, 200] {
            let plain = anstream::adapter::strip_str(&terminal(&d, total)).to_string();
            for l in plain.lines() {
                assert!(l.width() <= total, "{total}: {l}");
            }
            assert_eq!(plain.matches("10.0.0.0/8").count(), 30);
        }
    }

    #[test]
    fn a_name_cannot_hide_a_line() {
        let mut t = Table::new("T", &["Name", "Action"]);
        t.row(["open\u{1b}[8m\u{1b}[1A".into(), "allow".into()]);
        let mut d = Document::new("Title\u{1b}]0;x\u{7}", "");
        d.table(t, "");
        let text = terminal(&d, 80);
        assert!(!text.contains("\u{1b}[8m") && !text.contains("\u{1b}[1A") && !text.contains("\u{1b}]"));
        assert!(text.contains("open\u{fffd}[8m\u{fffd}[1A"), "{text}");
    }

    #[test]
    fn names_are_broken_where_they_can_be_read() {
        assert_eq!(wrap("Block-Unwanted-Applications", 16), ["Block-Unwanted-", "Applications"]);
        assert_eq!(wrap("tcp/443, tcp/8443", 9), ["tcp/443,", "tcp/8443"]);
        assert_eq!(wrap("abcdefgh", 3), ["abc", "def", "gh"]);
    }

    #[test]
    fn words_stay_whole_if_there_is_room() {
        let mut t = Table::new("T", &["#No.", "Name", "Source", "Applications", "Only if"]);
        let all = "10.1.10.0/24, 10.1.20.0/24, 10.1.30.0/24, partner networks";
        t.row(["1".into(), "temporary".into(), all.into(), "web-browsing, ssl".into(), "a".into()]);
        t.row(["2".into(), "interzone-default".into(), "any".into(), "any".into(), "schedule night".into()]);
        let wanted = [3, 17, 58, 17, 14];
        // The number, a hyphen in a name, a network with its comma, the heading, and a word.
        assert_eq!(least(&t, &wanted, 80), [3, 10, 13, 12, 8]);
        // With less room the name still stays whole, and the others give in.
        assert_eq!(least(&t, &wanted, 48), [3, 10, 7, 12, 7]);
        assert_eq!(least(&t, &wanted, 20), [3, 6, 6, 12, 6]);
        let mut out = String::new();
        table(&mut out, &t, 60);
        for word in ["temporary", "interzone-", "10.1.20.0/24", "Applications", "schedule"] {
            assert!(out.contains(word), "{word}:\n{out}");
        }
    }

    #[test]
    fn what_every_row_says_is_said_once() {
        let mut t = Table::new("T", &["Name", "Action", "Users", "Detail"]);
        for n in 0..3 {
            t.row([
                format!("Rule {n}").into(),
                "allow".into(),
                "any".into(),
                "much to say ".repeat(n + 3).into(),
            ]);
        }
        let text = |total| {
            let mut out = String::new();
            table(&mut out, &t, total);
            anstream::adapter::strip_str(&out).to_string()
        };
        assert!(text(40).ends_with("In every row: Users any\n"), "{}", text(40));
        assert!(!text(200).contains("In every row"));
    }

    #[test]
    fn columns_share_what_there_is() {
        assert_eq!(rooms(&[5, 10], &[5, 6], 40), [5, 10]);
        assert_eq!(rooms(&[5, 100, 100], &[5, 6, 6], 49), [5, 20, 20]);
        assert_eq!(rooms(&[5, 100, 100], &[5, 30, 6], 49), [5, 30, 10]);
    }
}
