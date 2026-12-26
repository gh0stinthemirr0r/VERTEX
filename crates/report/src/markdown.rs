//! Markdown, for tickets and wikis.

use crate::{Block, Document, Kind, Tone};

/// Keeps a text on one line and out of the way of the table.
fn inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '|' | '*' | '_' | '`' | '<' | '[' | ']' | '\\' | '#' | '~' => out.extend(['\\', c]),
            // It would be read as the name of a character.
            '&' if chars.peek().is_some_and(|n| n.is_alphanumeric() || *n == '#') => out.push_str("\\&"),
            '\n' => out.push_str("<br>"),
            c => out.push(c),
        }
    }
    out
}

/// More backticks than the text has next to each other.
fn ticks(text: &str, least: usize) -> String {
    let most = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat(least.max(most + 1))
}

/// Text in backticks, with as many of them as it takes.
fn code(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let text = text.replace('\n', " ").replace('|', "\\|");
    let mark = ticks(&text, 1);
    if mark.len() > 1 { format!("{mark} {text} {mark}") } else { format!("`{text}`") }
}

pub(crate) fn write(d: &Document) -> String {
    let mut out = format!("# {}\n\n", inline(&d.title));
    for line in [&d.subtitle, &d.made].into_iter().filter(|l| !l.is_empty()) {
        out.push_str(&format!("{}\n\n", inline(line)));
    }
    for b in &d.blocks {
        let text = match b {
            Block::Heading { level, text } => {
                format!("{} {}", "#".repeat(usize::from(*level).clamp(1, 4) + 1), inline(text))
            }
            Block::Text { text } => text.split("\n\n").map(inline).collect::<Vec<_>>().join("\n\n"),
            Block::List { items } => {
                items.iter().map(|i| format!("- {}", inline(i))).collect::<Vec<_>>().join("\n")
            }
            Block::Facts { items } => items
                .iter()
                .map(|(k, v)| format!("- **{}:** {}", inline(k), inline(v)))
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Table { table: t } => {
                let line = |cells: Vec<String>| format!("| {} |\n", cells.join(" | "));
                let mut s =
                    if t.title.is_empty() { String::new() } else { format!("**{}**\n\n", inline(&t.title)) };
                s.push_str(&line(t.columns.iter().map(|c| inline(&c.name)).collect()));
                let rule = |k| if k == Kind::Number { "---:" } else { "---" };
                s.push_str(&line(t.columns.iter().map(|c| rule(c.kind).to_owned()).collect()));
                for r in &t.rows {
                    let cell = |(i, c): (usize, &crate::Cell)| match t.columns.get(i).map(|c| c.kind) {
                        Some(Kind::Code) => code(&c.text),
                        _ => inline(&c.text),
                    };
                    s.push_str(&line(r.iter().enumerate().map(cell).collect()));
                }
                s.trim_end().to_owned()
            }
            Block::Callout { tone, title, text } => {
                let kind = match tone {
                    Tone::Bad => "CAUTION",
                    Tone::Warning => "WARNING",
                    Tone::Good => "TIP",
                    Tone::Note | Tone::Plain => "NOTE",
                };
                let text = inline(text).replace("<br><br>", "\n>\n> ");
                format!("> [!{kind}]\n> **{}**\n>\n> {text}", inline(title))
            }
            Block::Code { text } => {
                let fence = ticks(text, 3);
                format!("{fence}\n{text}\n{fence}")
            }
            Block::Tiles { tiles } => tiles
                .iter()
                .map(|t| {
                    format!("- **{}:** {} {}", inline(&t.label), inline(&t.value), inline(&t.note))
                        .trim_end()
                        .to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Bars { title, bars, .. } => {
                let mut s =
                    if title.is_empty() { String::new() } else { format!("**{}**\n\n", inline(title)) };
                s.push_str("| | |\n| --- | ---: |\n");
                bars.iter()
                    .for_each(|b| s.push_str(&format!("| {} | {} |\n", inline(&b.label), inline(&b.text))));
                s.trim_end().to_owned()
            }
        };
        out.push_str(&text);
        out.push_str("\n\n");
    }
    if !d.note.is_empty() {
        out.push_str(&format!("---\n\n{}\n", inline(&d.note)));
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::tests::sample;
    use crate::{Block, Document, Format};

    #[test]
    fn special_characters_stay_text() {
        let text = String::from_utf8(sample(1).write(Format::Markdown).unwrap()).unwrap();
        for part in [
            "## Findings & \\<risks>",
            "- two \\| pipes",
            "| ---: | --- | --- | --- |",
            "| 0 | =cmd\\|0 | `10.0.0.0/8,",
            "> [!CAUTION]\n> **Any to any**",
            "Nothing was found.",
        ] {
            assert!(text.contains(part), "{part}\n{text}");
        }
    }

    #[test]
    fn code_cannot_be_left() {
        assert_eq!(super::code("a"), "`a`");
        assert_eq!(super::code("a``b`c"), "``` a``b`c ```");
        let mut d = Document::new("T", "");
        d.blocks.push(Block::Code { text: "one\n```\n~~~~\n````\n# two".into() });
        d.text("AT&T, R&D &lt;b&gt; & more");
        let text = String::from_utf8(d.write(Format::Markdown).unwrap()).unwrap();
        assert!(text.contains("\n`````\none\n```\n~~~~\n````\n# two\n`````\n"), "{text}");
        assert!(text.contains("AT\\&T, R\\&D \\&lt;b\\&gt; & more"), "{text}");
    }
}
