//! A single file without scripts or anything loaded from elsewhere.

use crate::{Bar, Block, Cell, Column, Document, Kind, Table, Tone};
use std::fmt::Write;

const STYLE: &str = r#"
:root{color-scheme:light dark;--ink:#16202b;--soft:#566473;--line:#d9e0e7;--page:#fff;--fill:#f4f7fa;--mark:#0b7285;
--good:#1a7f37;--note:#0b6bcb;--warning:#9a6700;--bad:#c0262d}
@media(prefers-color-scheme:dark){:root{--ink:#e4ebf2;--soft:#94a3b3;--line:#26364a;--page:#0c1422;--fill:#121d2e;--mark:#4cc9e0;
--good:#4ac26b;--note:#6cb6ff;--warning:#e3b341;--bad:#ff7b72}}
*{box-sizing:border-box}
body{margin:0;background:var(--page);color:var(--ink);font:15px/1.55 "Atkinson Hyperlegible Next","Segoe UI",system-ui,sans-serif}
main{max-width:1080px;margin:0 auto;padding:40px 24px 64px}
header{border-bottom:2px solid var(--mark);padding-bottom:16px;margin-bottom:28px}
h1{font-size:30px;line-height:1.2;margin:0 0 4px}h2{font-size:21px;margin:36px 0 10px}h3{font-size:17px;margin:26px 0 8px}h4{font-size:15px;margin:20px 0 6px}
p{margin:0 0 12px;max-width:75ch}.soft{color:var(--soft)}
.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:0 0 20px}
.tile{background:var(--fill);border:1px solid var(--line);border-radius:8px;padding:12px 14px}
.tile b{display:block;font-size:26px;line-height:1.25}.tile span{color:var(--soft);font-size:13px}
.callout{border:1px solid var(--line);border-left:4px solid var(--tone,var(--line));background:var(--fill);border-radius:6px;padding:12px 16px;margin:0 0 14px}
.callout p:last-child{margin:0}
.scroll{overflow-x:auto;margin:0 0 20px}
table{border-collapse:collapse;width:100%;font-size:13.5px}
caption{text-align:left;font-weight:700;padding:0 0 6px}
th,td{text-align:left;vertical-align:top;padding:7px 10px;border-bottom:1px solid var(--line)}
th{color:var(--soft);font-weight:600;background:var(--fill)}
.n{text-align:right;font-variant-numeric:tabular-nums}
.c,pre{font-family:"Atkinson Hyperlegible Mono","Cascadia Mono",Consolas,monospace;font-size:12.5px;overflow-wrap:anywhere}
pre{background:var(--fill);border:1px solid var(--line);border-radius:6px;padding:12px 14px;white-space:pre-wrap;margin:0 0 16px}
dl{display:grid;grid-template-columns:max-content 1fr;gap:4px 20px;margin:0 0 18px}dt{color:var(--soft)}dd{margin:0;overflow-wrap:anywhere}
.bars{display:grid;grid-template-columns:max-content 1fr max-content;gap:6px 12px;align-items:center;margin:0 0 20px;font-size:13.5px}
.bars i{display:block;height:12px;border-radius:0 4px 4px 0;background:var(--tone,var(--mark));min-width:2px}
.good{--tone:var(--good)}.note{--tone:var(--note)}.warning{--tone:var(--warning)}.bad{--tone:var(--bad)}
.t{color:var(--tone);font-weight:600}
footer{margin-top:44px;padding-top:14px;border-top:1px solid var(--line);color:var(--soft);font-size:13px}
@media print{:root{color-scheme:light}main{max-width:none;padding:0}thead{display:table-header-group}tr,.tile,.callout{break-inside:avoid}h2,h3{break-after:avoid}.scroll{overflow:visible}}
"#;

pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_control() && c != '\n' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

fn class(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain => "",
        Tone::Good => "good",
        Tone::Note => "note",
        Tone::Warning => "warning",
        Tone::Bad => "bad",
    }
}

fn paragraphs(text: &str) -> String {
    let parts = text.split("\n\n").map(str::trim).filter(|p| !p.is_empty());
    parts.map(|p| format!("<p>{}</p>", escape(p).replace('\n', "<br>"))).collect()
}

fn cell(c: &Cell, column: Option<&Column>) -> String {
    let kind = match column.map(|c| c.kind) {
        Some(Kind::Number) => " class=\"n\"",
        Some(Kind::Code) => " class=\"c\"",
        _ => "",
    };
    let text = escape(&c.text).replace('\n', "<br>");
    match c.tone {
        Tone::Plain => format!("<td{kind}>{text}</td>"),
        tone => format!("<td{kind}><span class=\"t {}\">{text}</span></td>", class(tone)),
    }
}

fn table(t: &Table, out: &mut String) {
    out.push_str("<div class=\"scroll\"><table>");
    if !t.title.is_empty() {
        let _ = write!(out, "<caption>{}</caption>", escape(&t.title));
    }
    out.push_str("<thead><tr>");
    for c in &t.columns {
        let right = if c.kind == Kind::Number { " class=\"n\"" } else { "" };
        let _ = write!(out, "<th scope=\"col\"{right}>{}</th>", escape(&c.name));
    }
    out.push_str("</tr></thead><tbody>");
    for r in &t.rows {
        let cells: String = r.iter().enumerate().map(|(i, c)| cell(c, t.columns.get(i))).collect();
        let _ = write!(out, "<tr>{cells}</tr>");
    }
    out.push_str("</tbody></table></div>");
}

fn bars(title: &str, bars: &[Bar], most: Option<f64>, out: &mut String) {
    let most =
        most.unwrap_or_else(|| bars.iter().map(|b| b.value).fold(0.0, f64::max)).max(f64::MIN_POSITIVE);
    if !title.is_empty() {
        let _ = write!(out, "<h4>{}</h4>", escape(title));
    }
    out.push_str("<div class=\"bars\">");
    for b in bars {
        let part = (100.0 * b.value / most).clamp(0.0, 100.0);
        let _ = write!(
            out,
            "<span>{}</span><i class=\"{}\" style=\"width:{part:.1}%\"></i><span class=\"n\">{}</span>",
            escape(&b.label),
            class(b.tone),
            escape(&b.text)
        );
    }
    out.push_str("</div>");
}

pub(crate) fn write(d: &Document) -> String {
    let title = escape(&d.title);
    let mut out = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
         <title>{title}</title><style>{STYLE}</style></head><body><main><header><h1>{title}</h1>"
    );
    for line in [&d.subtitle, &d.made].into_iter().filter(|l| !l.is_empty()) {
        let _ = write!(out, "<div class=\"soft\">{}</div>", escape(line));
    }
    out.push_str("</header>");
    for b in &d.blocks {
        match b {
            Block::Heading { level, text } => {
                let n = level.clamp(&1, &3) + 1;
                let _ = write!(out, "<h{n}>{}</h{n}>", escape(text));
            }
            Block::Text { text } => out.push_str(&paragraphs(text)),
            Block::List { items } => {
                let items: String = items.iter().map(|i| format!("<li>{}</li>", escape(i))).collect();
                let _ = write!(out, "<ul>{items}</ul>");
            }
            Block::Facts { items } => {
                let line =
                    |(k, v): &(String, String)| format!("<dt>{}</dt><dd>{}</dd>", escape(k), escape(v));
                let _ = write!(out, "<dl>{}</dl>", items.iter().map(line).collect::<String>());
            }
            Block::Table { table: t } => table(t, &mut out),
            Block::Callout { tone, title, text } => {
                let _ = write!(
                    out,
                    "<div class=\"callout {}\"><b>{}</b>{}</div>",
                    class(*tone),
                    escape(title),
                    paragraphs(text)
                );
            }
            Block::Code { text } => {
                let _ = write!(out, "<pre>{}</pre>", escape(text));
            }
            Block::Tiles { tiles } => {
                out.push_str("<div class=\"tiles\">");
                for t in tiles {
                    let tone = if t.tone == Tone::Plain {
                        String::new()
                    } else {
                        format!(" class=\"t {}\"", class(t.tone))
                    };
                    let _ = write!(
                        out,
                        "<div class=\"tile\"><span>{}</span><b{tone}>{}</b><span>{}</span></div>",
                        escape(&t.label),
                        escape(&t.value),
                        escape(&t.note)
                    );
                }
                out.push_str("</div>");
            }
            Block::Bars { title, bars: b, most } => bars(title, b, *most, &mut out),
        }
    }
    if !d.note.is_empty() {
        let _ = write!(out, "<footer>{}</footer>", escape(&d.note));
    }
    out.push_str("</main></body></html>\n");
    out
}

#[cfg(test)]
mod tests {
    use crate::Format;
    use crate::tests::sample;

    #[test]
    fn nothing_from_outside_becomes_markup() {
        let mut d = sample(1);
        d.title = "<script>alert(1)</script>".into();
        let text = String::from_utf8(d.write(Format::Html).unwrap()).unwrap();
        assert!(!text.contains("<script") && text.contains("&lt;script&gt;"));
        assert!(text.contains("Findings &amp; &lt;risks&gt;") && text.contains("  indented &lt;tag&gt;"));
    }
}
