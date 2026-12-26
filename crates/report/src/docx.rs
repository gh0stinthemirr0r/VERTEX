//! A Word document, written as what it is: a few XML files in an archive.
//!
//! Everything in it has a style, so that it can be edited, restyled and given a
//! table of contents.

use crate::html::escape;
use crate::layout::{across, columns, is_dense, is_turned};
use crate::{Bar, Block, Column, Document, Kind, Table, Tile, Tone};
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};
use zip::ZipWriter;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;

const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const WORD: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
const LINKS: &str = "xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";

const SOFT: &str = "566473";
const LINE: &str = "D9E0E7";
const FILL: &str = "F4F7FA";
const MARK: &str = "0B7285";

/// A4 and its margins. All lengths are in twentieths of a point.
const PAGE: (usize, usize) = (11_906, 16_838);
const MARGIN: usize = 1100;
/// Room at both sides of a cell.
const PAD: usize = 100;
/// Puts the text of a table without lines under the text above it.
const FLUSH: &str = "<w:tblInd w:w=\"-100\" w:type=\"dxa\"/>";

fn color(tone: Tone) -> Option<&'static str> {
    Some(match tone {
        Tone::Plain => return None,
        Tone::Good => "1A7F37",
        Tone::Note => "0B6BCB",
        Tone::Warning => "9A6700",
        Tone::Bad => "C0262D",
    })
}

/// How text of a tone looks.
fn toned(tone: Tone) -> String {
    color(tone).map(|c| format!("<w:b/><w:color w:val=\"{c}\"/>")).unwrap_or_default()
}

/// Text in which line breaks and tabs stay what they are.
fn run(out: &mut String, text: &str, look: &str) {
    out.push_str("<w:r>");
    if !look.is_empty() {
        let _ = write!(out, "<w:rPr>{look}</w:rPr>");
    }
    for (i, line) in text.split('\n').enumerate() {
        out.push_str(if i > 0 { "<w:br/>" } else { "" });
        for (i, part) in line.split('\t').enumerate() {
            out.push_str(if i > 0 { "<w:tab/>" } else { "" });
            if !part.is_empty() {
                let _ = write!(out, "<w:t xml:space=\"preserve\">{}</w:t>", escape(part));
            }
        }
    }
    out.push_str("</w:r>");
}

/// A paragraph of a style, with whatever else holds for this one only.
fn paragraph(out: &mut String, style: &str, more: &str, text: &str, look: &str) {
    let _ = write!(out, "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/>{more}</w:pPr>");
    if !text.is_empty() {
        run(out, text, look);
    }
    out.push_str("</w:p>");
}

fn cell(out: &mut String, width: usize, more: &str, content: impl FnOnce(&mut String)) {
    let _ = write!(out, "<w:tc><w:tcPr><w:tcW w:w=\"{width}\" w:type=\"dxa\"/>{more}</w:tcPr>");
    content(out);
    out.push_str("</w:tc>");
}

/// Begins a table that is as wide as its columns.
fn begin(out: &mut String, widths: &[usize], style: &str, more: &str, look: &str) {
    let all: usize = widths.iter().sum();
    let _ = write!(
        out,
        "<w:tbl><w:tblPr><w:tblStyle w:val=\"{style}\"/><w:tblW w:w=\"{all}\" w:type=\"dxa\"/>{more}\
         <w:tblLayout w:type=\"fixed\"/>{look}</w:tblPr><w:tblGrid>"
    );
    for w in widths {
        let _ = write!(out, "<w:gridCol w:w=\"{w}\"/>");
    }
    out.push_str("</w:tblGrid>");
}

/// Ends a table. Without something in between, Word joins two tables.
fn end(out: &mut String) {
    out.push_str("</w:tbl>");
    paragraph(out, "Gap", "", "", "");
}

/// Roughly how wide a letter is, as a part of its size. Word decides itself
/// where a line ends, so this only has to be close.
fn letter(c: char, mono: bool) -> f32 {
    match c {
        _ if mono => 0.55,
        'i' | 'j' | 'l' | 'I' | ' ' | '.' | ',' | ':' | ';' | '\'' | '|' => 0.25,
        'f' | 'r' | 't' | '-' | '(' | ')' | 'J' => 0.34,
        'm' | 'w' | 'M' | 'W' | '@' => 0.82,
        'A'..='Z' => 0.6,
        _ => 0.51,
    }
}

/// Width of a text in a cell, with room for bold letters.
fn width(text: &str, size: usize, mono: bool) -> f32 {
    // Sizes are in halves of a point, widths in twentieths.
    text.chars().map(|c| letter(c, mono)).sum::<f32>() * (size * 10) as f32 * 1.05 + 20.0
}

/// Sizes of text and code in tables.
fn sizes(dense: bool) -> (usize, usize) {
    if dense { (15, 14) } else { (18, 16) }
}

fn table(out: &mut String, t: &Table, room: usize, dense: bool) {
    if t.columns.is_empty() {
        return;
    }
    let (text, code) = sizes(dense);
    let free = room.saturating_sub(2 * PAD * t.columns.len());
    let widths = columns(t, free as f32, |i, s, head| {
        let mono = !head && t.columns.get(i).is_some_and(|c| c.kind == Kind::Code);
        width(s, if mono { code } else { text }, mono)
    });
    let widths: Vec<usize> = widths.into_iter().map(|w| w as usize + 2 * PAD).collect();
    let look = "<w:tblLook w:val=\"0620\" w:firstRow=\"1\" w:lastRow=\"0\" w:firstColumn=\"0\" \
                w:lastColumn=\"0\" w:noHBand=\"1\" w:noVBand=\"1\"/>";
    begin(out, &widths, "Report", "", look);
    let style = |c: &Column| match c.kind {
        Kind::Text => "TableText",
        Kind::Number => "TableNumber",
        Kind::Code => "TableCode",
    };
    out.push_str("<w:tr><w:trPr><w:cantSplit/><w:tblHeader/></w:trPr>");
    for (c, w) in t.columns.iter().zip(&widths) {
        let style = if c.kind == Kind::Number { "TableNumber" } else { "TableText" };
        cell(out, *w, "", |out| paragraph(out, style, "<w:keepNext/>", &c.name, ""));
    }
    out.push_str("</w:tr>");
    for r in &t.rows {
        out.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
        for (i, (c, w)) in t.columns.iter().zip(&widths).enumerate() {
            let (text, tone) = r.get(i).map_or(("", Tone::Plain), |c| (c.text.as_str(), c.tone));
            cell(out, *w, "", |out| paragraph(out, style(c), "", text, &toned(tone)));
        }
        out.push_str("</w:tr>");
    }
    end(out);
}

fn tiles(out: &mut String, tiles: &[Tile], room: usize) {
    let across = across(tiles.len());
    if across == 0 {
        return;
    }
    let widths = vec![room / across.max(3); across];
    let gaps = "<w:tblBorders><w:insideH w:val=\"single\" w:sz=\"48\" w:space=\"0\" w:color=\"FFFFFF\"/>\
                <w:insideV w:val=\"single\" w:sz=\"48\" w:space=\"0\" w:color=\"FFFFFF\"/></w:tblBorders>";
    begin(out, &widths, "TableNormal", gaps, "");
    let shade = format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{FILL}\"/>");
    for line in tiles.chunks(across) {
        out.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
        for (i, w) in widths.iter().enumerate() {
            let Some(t) = line.get(i) else {
                cell(out, *w, "", |out| paragraph(out, "TableText", "", "", ""));
                continue;
            };
            cell(out, *w, &shade, |out| {
                paragraph(out, "TileLabel", "<w:keepNext/>", &t.label, "");
                paragraph(out, "TileValue", "<w:keepNext/>", &t.value, &toned(t.tone));
                paragraph(out, "TileLabel", "", &t.note, "");
            });
        }
        out.push_str("</w:tr>");
    }
    end(out);
}

/// Each bar is the shade behind an empty line of the right length.
fn bars(out: &mut String, title: &str, bars: &[Bar], most: Option<f64>, room: usize) {
    if !title.is_empty() {
        paragraph(out, "Caption", "", title, "");
    }
    let top = most.unwrap_or_else(|| bars.iter().map(|b| b.value).fold(0.0, f64::max));
    let need = |text: fn(&Bar) -> &str| {
        let longest = bars.iter().map(|b| width(text(b), 18, false)).fold(0.0, f32::max);
        (longest as usize + 2 * PAD).clamp(800, room * 2 / 5)
    };
    let (label, value) = (need(|b| &b.label), need(|b| &b.text));
    let widths = [label, room - label - value, value];
    begin(out, &widths, "TableNormal", FLUSH, "");
    let long = (widths[1] - 2 * PAD) as f64;
    for b in bars {
        out.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
        cell(out, widths[0], "", |out| paragraph(out, "TableText", "", &b.label, ""));
        cell(out, widths[1], "<w:vAlign w:val=\"center\"/>", |out| {
            let share = if top > 0.0 { (b.value / top).clamp(0.0, 1.0) } else { 0.0 };
            if share > 0.0 {
                let rest = (long * (1.0 - share)).min(long - 40.0) as usize;
                let shade = color(b.tone).unwrap_or(MARK);
                let more = format!(
                    "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{shade}\"/><w:ind w:right=\"{rest}\"/>"
                );
                paragraph(out, "Bar", &more, "", "");
            } else {
                paragraph(out, "Bar", "", "", "");
            }
        });
        cell(out, widths[2], "", |out| paragraph(out, "TableNumber", "", &b.text, &toned(b.tone)));
        out.push_str("</w:tr>");
    }
    end(out);
}

fn facts(out: &mut String, items: &[(String, String)], room: usize) {
    if items.is_empty() {
        return;
    }
    let longest = items.iter().map(|(k, _)| width(k, 18, false)).fold(0.0, f32::max);
    let name = (longest as usize + 2 * PAD + 100).clamp(1400, room * 2 / 5);
    begin(out, &[name, room - name], "TableNormal", FLUSH, "");
    let soft = format!("<w:color w:val=\"{SOFT}\"/>");
    for (k, v) in items {
        out.push_str("<w:tr>");
        cell(out, name, "", |out| paragraph(out, "TableText", "", k, &soft));
        cell(out, room - name, "", |out| paragraph(out, "TableText", "", v, ""));
        out.push_str("</w:tr>");
    }
    end(out);
}

fn callout(out: &mut String, tone: Tone, title: &str, text: &str) {
    let edge = color(tone).unwrap_or(LINE);
    let parts: Vec<&str> = text.split("\n\n").filter(|p| !p.is_empty()).collect();
    let line = |out: &mut String, text: &str, look: &str, last: bool| {
        // Lines that belong together have the same frame, or Word draws several.
        let more = format!(
            "{}<w:pBdr><w:left w:val=\"single\" w:sz=\"24\" w:space=\"8\" w:color=\"{edge}\"/></w:pBdr>{}",
            if last { "" } else { "<w:keepNext/>" },
            if last { "<w:spacing w:after=\"180\"/>" } else { "" },
        );
        paragraph(out, "Callout", &more, text, look);
    };
    let bold = if tone == Tone::Plain { "<w:b/>".to_owned() } else { toned(tone) };
    line(out, title, &bold, parts.is_empty());
    for (i, p) in parts.iter().enumerate() {
        line(out, p, "", i + 1 == parts.len());
    }
}

fn body(d: &Document) -> String {
    let (wide, dense) = (is_turned(d), is_dense(d));
    let (width, height) = if wide { (PAGE.1, PAGE.0) } else { PAGE };
    let room = width - 2 * MARGIN;
    let mut out = format!("{HEAD}<w:document {WORD} {LINKS}><w:body>");
    let o = &mut out;
    paragraph(o, "Title", "", &d.title, "");
    for line in [&d.subtitle, &d.made].into_iter().filter(|l| !l.is_empty()) {
        paragraph(o, "Subtitle", "", line, "");
    }
    paragraph(o, "Gap", "", "", "");
    for b in &d.blocks {
        match b {
            Block::Heading { level, text } => {
                paragraph(o, &format!("Heading{}", level.clamp(&1, &3)), "", text, "");
            }
            Block::Text { text } => {
                for p in text.split("\n\n").filter(|p| !p.is_empty()) {
                    paragraph(o, "Normal", "", p, "");
                }
            }
            Block::List { items } => items.iter().for_each(|i| paragraph(o, "ListBullet", "", i, "")),
            Block::Facts { items } => facts(o, items, room),
            Block::Callout { tone, title, text } => callout(o, *tone, title, text),
            Block::Code { text } => paragraph(o, "Code", "", text, ""),
            Block::Tiles { tiles: t } => tiles(o, t, room),
            Block::Bars { title, bars: b, most } => bars(o, title, b, *most, room),
            Block::Table { table: t } => {
                if !t.title.is_empty() {
                    paragraph(o, "Caption", "", &t.title, "");
                }
                table(o, t, room, dense);
            }
        }
    }
    let turned = if wide { " w:orient=\"landscape\"" } else { "" };
    let _ = write!(
        o,
        "<w:sectPr><w:footerReference w:type=\"default\" r:id=\"foot\"/>\
         <w:pgSz w:w=\"{width}\" w:h=\"{height}\"{turned}/>\
         <w:pgMar w:top=\"{MARGIN}\" w:right=\"{MARGIN}\" w:bottom=\"{MARGIN}\" w:left=\"{MARGIN}\" \
         w:header=\"600\" w:footer=\"600\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>"
    );
    out
}

fn footer(d: &Document) -> String {
    let end = if is_turned(d) { PAGE.1 } else { PAGE.0 } - 2 * MARGIN;
    let mut out = format!(
        "{HEAD}<w:ftr {WORD}><w:p><w:pPr><w:pStyle w:val=\"Footer\"/>\
         <w:tabs><w:tab w:val=\"right\" w:pos=\"{end}\"/></w:tabs></w:pPr>"
    );
    run(&mut out, &format!("{}\tPage ", d.note.replace(['\n', '\t'], " ")), "");
    out.push_str("<w:fldSimple w:instr=\" PAGE \"><w:r><w:t>1</w:t></w:r></w:fldSimple>");
    run(&mut out, " of ", "");
    out.push_str("<w:fldSimple w:instr=\" NUMPAGES \"><w:r><w:t>1</w:t></w:r></w:fldSimple></w:p></w:ftr>");
    out
}

fn styles(dense: bool) -> String {
    let (text, code) = sizes(dense);
    let mut out = format!(
        "{HEAD}<w:styles {WORD}><w:docDefaults><w:rPrDefault><w:rPr>\
         <w:rFonts w:ascii=\"Calibri\" w:eastAsia=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Calibri\"/>\
         <w:color w:val=\"16202B\"/><w:sz w:val=\"21\"/><w:szCs w:val=\"21\"/>\
         <w:lang w:val=\"en-US\" w:eastAsia=\"en-US\" w:bidi=\"ar-SA\"/></w:rPr></w:rPrDefault>\
         <w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"264\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault>\
         </w:docDefaults>\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>\
         <w:style w:type=\"character\" w:default=\"1\" w:styleId=\"DefaultParagraphFont\">\
         <w:name w:val=\"Default Paragraph Font\"/><w:uiPriority w:val=\"1\"/><w:semiHidden/><w:unhideWhenUsed/></w:style>\
         <w:style w:type=\"table\" w:default=\"1\" w:styleId=\"TableNormal\"><w:name w:val=\"Normal Table\"/>\
         <w:uiPriority w:val=\"99\"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w=\"0\" w:type=\"dxa\"/>\
         <w:tblCellMar><w:top w:w=\"30\" w:type=\"dxa\"/><w:left w:w=\"{PAD}\" w:type=\"dxa\"/>\
         <w:bottom w:w=\"30\" w:type=\"dxa\"/><w:right w:w=\"{PAD}\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr></w:style>\
         <w:style w:type=\"numbering\" w:default=\"1\" w:styleId=\"NoList\"><w:name w:val=\"No List\"/>\
         <w:uiPriority w:val=\"99\"/><w:semiHidden/><w:unhideWhenUsed/></w:style>"
    );
    // Name for people, how paragraphs stand, and how their text looks.
    let mut style = |id: &str, name: &str, from: &str, paragraph: &str, text: &str| {
        let own = if name.starts_with("heading") || matches!(id, "Title" | "Subtitle" | "Caption" | "Code") {
            "<w:qFormat/>"
        } else {
            ""
        };
        let next = if name.starts_with("heading") || matches!(id, "Title" | "Subtitle") {
            "<w:next w:val=\"Normal\"/>"
        } else {
            ""
        };
        let _ = write!(
            out,
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>\
             <w:basedOn w:val=\"{from}\"/>{next}{own}<w:pPr>{paragraph}</w:pPr><w:rPr>{text}</w:rPr></w:style>"
        );
    };
    let size = |n: usize| format!("<w:sz w:val=\"{n}\"/><w:szCs w:val=\"{n}\"/>");
    let mono = |n: usize| {
        let face = "<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\" w:cs=\"Consolas\"/><w:noProof/>";
        format!("{face}{}", size(n))
    };
    let soft = |n: usize| format!("<w:color w:val=\"{SOFT}\"/>{}", size(n));
    let shade = format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{FILL}\"/>");
    let tight = "<w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>";
    style("Title", "Title", "Normal", "<w:spacing w:after=\"40\"/>", &format!("<w:b/>{}", size(44)));
    style("Subtitle", "Subtitle", "Normal", "<w:spacing w:after=\"0\"/>", &soft(21));
    for (level, n, before) in [(1, 32, 360), (2, 26, 280), (3, 22, 220)] {
        let stand = format!(
            "<w:keepNext/><w:keepLines/><w:spacing w:before=\"{before}\" w:after=\"100\"/>\
             <w:outlineLvl w:val=\"{}\"/>",
            level - 1
        );
        let (id, name) = (format!("Heading{level}"), format!("heading {level}"));
        style(&id, &name, "Normal", &stand, &format!("<w:b/>{}", size(n)));
    }
    let point = "<w:numPr><w:numId w:val=\"1\"/></w:numPr><w:spacing w:after=\"60\"/>";
    style("ListBullet", "List Bullet", "Normal", point, "");
    style(
        "Caption",
        "caption",
        "Normal",
        "<w:keepNext/><w:spacing w:before=\"160\" w:after=\"80\"/>",
        "<w:b/>",
    );
    let stand = format!("{shade}<w:spacing w:after=\"160\" w:line=\"240\" w:lineRule=\"auto\"/>");
    style("Code", "Code", "Normal", &stand, &mono(17));
    let stand = format!("{shade}<w:spacing w:after=\"0\"/><w:ind w:left=\"220\"/>");
    style("Callout", "Callout", "Normal", &stand, "");
    style("TableText", "Table Text", "Normal", tight, &size(text));
    style("TableNumber", "Table Number", "TableText", "<w:jc w:val=\"right\"/>", "");
    style("TableCode", "Table Code", "TableText", "", &mono(code));
    style("TileLabel", "Tile Label", "TableText", "", &soft(17));
    style("TileValue", "Tile Value", "TableText", "", &format!("<w:b/>{}", size(36)));
    let thin = |n: usize| format!("<w:spacing w:after=\"0\" w:line=\"{n}\" w:lineRule=\"exact\"/>");
    style("Bar", "Bar", "Normal", &thin(150), &size(8));
    style("Gap", "Gap", "Normal", &thin(140), &size(12));
    style("Footer", "footer", "Normal", tight, &soft(16));
    let line =
        |side: &str| format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{LINE}\"/>");
    let _ = write!(
        out,
        "<w:style w:type=\"table\" w:styleId=\"Report\"><w:name w:val=\"Report\"/><w:basedOn w:val=\"TableNormal\"/>\
         <w:tblPr><w:tblBorders>{}{}{}</w:tblBorders><w:tblCellMar><w:top w:w=\"50\" w:type=\"dxa\"/>\
         <w:left w:w=\"{PAD}\" w:type=\"dxa\"/><w:bottom w:w=\"50\" w:type=\"dxa\"/>\
         <w:right w:w=\"{PAD}\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr>\
         <w:tblStylePr w:type=\"firstRow\"><w:rPr><w:b/><w:color w:val=\"{SOFT}\"/></w:rPr>\
         <w:tcPr>{shade}</w:tcPr></w:tblStylePr></w:style></w:styles>",
        line("top"),
        line("bottom"),
        line("insideH"),
    );
    out
}

fn properties(d: &Document) -> String {
    format!(
        "{HEAD}<cp:coreProperties \
         xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" \
         xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:subject>{}</dc:subject>\
         <dc:creator>VERTEX</dc:creator><dc:description>{}</dc:description></cp:coreProperties>",
        escape(&d.title),
        escape(&d.subtitle),
        escape(&d.made),
    )
}

/// Every file with its type and with what leads to it.
fn parts(d: &Document) -> Vec<(&'static str, String)> {
    let office = "http://schemas.openxmlformats.org/officeDocument/2006";
    let package = "http://schemas.openxmlformats.org/package/2006";
    let word = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let types = [
        ("word/document.xml", format!("{word}.document.main+xml")),
        ("word/styles.xml", format!("{word}.styles+xml")),
        ("word/numbering.xml", format!("{word}.numbering+xml")),
        ("word/settings.xml", format!("{word}.settings+xml")),
        ("word/footer.xml", format!("{word}.footer+xml")),
        ("docProps/core.xml", "application/vnd.openxmlformats-package.core-properties+xml".to_owned()),
        (
            "docProps/app.xml",
            "application/vnd.openxmlformats-officedocument.extended-properties+xml".to_owned(),
        ),
    ];
    let mut content = format!(
        "{HEAD}<Types xmlns=\"{package}/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>"
    );
    for (name, kind) in &types {
        let _ = write!(content, "<Override PartName=\"/{name}\" ContentType=\"{kind}\"/>");
    }
    content.push_str("</Types>");
    let links = |list: &[(&str, String, &str)]| {
        let mut out = format!("{HEAD}<Relationships xmlns=\"{package}/relationships\">");
        for (id, kind, to) in list {
            let _ = write!(out, "<Relationship Id=\"{id}\" Type=\"{kind}\" Target=\"{to}\"/>");
        }
        out + "</Relationships>"
    };
    let of_file = links(&[
        ("document", format!("{office}/relationships/officeDocument"), "word/document.xml"),
        ("core", format!("{package}/relationships/metadata/core-properties"), "docProps/core.xml"),
        ("app", format!("{office}/relationships/extended-properties"), "docProps/app.xml"),
    ]);
    let of_document = links(&[
        ("styles", format!("{office}/relationships/styles"), "styles.xml"),
        ("numbering", format!("{office}/relationships/numbering"), "numbering.xml"),
        ("settings", format!("{office}/relationships/settings"), "settings.xml"),
        ("foot", format!("{office}/relationships/footer"), "footer.xml"),
    ]);
    let numbering = format!(
        "{HEAD}<w:numbering {WORD}><w:abstractNum w:abstractNumId=\"0\"><w:multiLevelType w:val=\"singleLevel\"/>\
         <w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:pStyle w:val=\"ListBullet\"/>\
         <w:lvlText w:val=\"•\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"340\" w:hanging=\"227\"/></w:pPr>\
         </w:lvl></w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num></w:numbering>"
    );
    // Without this, Word treats it as a document of an old version.
    let settings = format!(
        "{HEAD}<w:settings {WORD}><w:zoom w:percent=\"100\"/><w:defaultTabStop w:val=\"720\"/>\
         <w:characterSpacingControl w:val=\"doNotCompress\"/><w:compat><w:compatSetting \
         w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/>\
         </w:compat></w:settings>"
    );
    let app = format!(
        "{HEAD}<Properties xmlns=\"{office}/extended-properties\"><Application>VERTEX</Application></Properties>"
    );
    vec![
        ("[Content_Types].xml", content),
        ("_rels/.rels", of_file),
        ("word/document.xml", body(d)),
        ("word/_rels/document.xml.rels", of_document),
        ("word/styles.xml", styles(is_dense(d))),
        ("word/numbering.xml", numbering),
        ("word/settings.xml", settings),
        ("word/footer.xml", footer(d)),
        ("docProps/core.xml", properties(d)),
        ("docProps/app.xml", app),
    ]
}

pub(crate) fn write(d: &Document) -> Result<Vec<u8>, ZipError> {
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts(d) {
        file.start_file(name, SimpleFileOptions::default())?;
        file.write_all(content.as_bytes())?;
    }
    Ok(file.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::sample;
    use std::collections::HashSet;
    use vertex_xml::Doc;

    fn read(d: &Document) -> Vec<(&'static str, Doc)> {
        parts(d).into_iter().map(|(name, text)| (name, Doc::parse(text.as_bytes()).unwrap())).collect()
    }

    fn part<'a>(all: &'a [(&str, Doc)], name: &str) -> &'a Doc {
        &all.iter().find(|(n, _)| *n == name).unwrap().1
    }

    /// Every value of `w:val` at elements with this name.
    fn values<'a>(doc: &'a Doc, tag: &str) -> HashSet<&'a str> {
        let all = doc.root().descend().filter(|n| n.tag() == tag);
        all.filter_map(|n| n.attr("w:val")).collect()
    }

    #[test]
    fn everything_that_is_named_is_there() {
        let all = read(&sample(3));
        let names: HashSet<&str> = all.iter().map(|(n, _)| *n).collect();
        for (at, folder) in [("_rels/.rels", ""), ("word/_rels/document.xml.rels", "word/")] {
            for link in part(&all, at).root().children() {
                assert!(names.contains(format!("{folder}{}", link.attr("Target").unwrap()).as_str()));
            }
        }
        for kind in part(&all, "[Content_Types].xml").root().children() {
            let Some(name) = kind.attr("PartName") else { continue };
            assert!(names.contains(name.trim_start_matches('/')), "{name}");
        }
        let styles: HashSet<&str> = {
            let all = part(&all, "word/styles.xml").root().children();
            all.filter_map(|s| s.attr("w:styleId")).collect()
        };
        for (doc, tag) in [
            ("word/document.xml", "w:pStyle"),
            ("word/document.xml", "w:tblStyle"),
            ("word/footer.xml", "w:pStyle"),
            ("word/numbering.xml", "w:pStyle"),
            ("word/styles.xml", "w:basedOn"),
            ("word/styles.xml", "w:next"),
        ] {
            let used = values(part(&all, doc), tag);
            assert!(!used.is_empty() && used.is_subset(&styles), "{tag} in {doc}: {used:?}");
        }
    }

    #[test]
    fn all_text_arrives() {
        let mut d = sample(2);
        d.text("a <b> & \"c\"\u{1}");
        d.blocks.push(Block::Code { text: "one\n\ttwo   three".into() });
        let all = read(&d);
        let doc = part(&all, "word/document.xml");
        let texts: Vec<&str> =
            doc.root().descend().filter(|n| n.tag() == "w:t").map(|n| n.text().trim()).collect();
        for t in ["Policy audit", "a <b> & \"c\"", "=cmd|1", "Shadowed", "two | pipes", "PA-440", "one"] {
            assert!(texts.contains(&t), "{t}: {texts:?}");
        }
        let rows: Vec<_> = doc.root().descend().filter(|n| n.tag() == "w:tr").collect();
        // A line of tiles, one fact, two bars, the head of the table and its rows.
        assert_eq!(rows.len(), 1 + 1 + 2 + 1 + 2);
        assert_eq!(doc.root().descend().filter(|n| n.tag() == "w:tblHeader").count(), 1);
        assert_eq!(doc.root().descend().filter(|n| n.tag() == "w:tab").count(), 1);
    }

    #[test]
    fn many_columns_turn_the_page() {
        let page = |columns: usize| {
            let mut t = Table::new("", &vec!["Name"; columns]);
            t.rows.push(vec!["x".into(); columns + 3]);
            let mut d = Document::new("Rules", "");
            d.table(t, "");
            let all = read(&d);
            let nodes: Vec<_> = part(&all, "word/document.xml").root().descend().collect();
            assert_eq!(nodes.iter().filter(|n| n.tag() == "w:tc").count(), 2 * columns);
            let number = |tag, name| {
                let n = nodes.iter().find(|n| n.tag() == tag).unwrap();
                n.attr(name).unwrap().parse::<usize>().unwrap()
            };
            let (width, height) = (number("w:pgSz", "w:w"), number("w:pgSz", "w:h"));
            assert!(number("w:tblW", "w:w") <= width - 2 * MARGIN);
            width > height
        };
        assert_eq!([1, 6, 7, 15].map(page), [false, false, true, true]);
    }
}
