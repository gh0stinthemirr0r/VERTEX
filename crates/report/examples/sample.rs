//! Writes one sample report in every format: `sample <folder>`.
#![allow(clippy::unwrap_used)]

use vertex_report::{Bar, Block, Cell, Document, Format, Table, Tile, Tone};

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let mut d = Document::new("Policy audit", "hq-fw-a (PA-3430, PAN-OS 11.1.4)");
    d.made = "22 December 2026, 10:00, from the running configuration".into();
    d.note = "Lab data".into();
    let tile =
        |l: &str, v: &str, n: &str, tone| Tile { label: l.into(), value: v.into(), note: n.into(), tone };
    d.blocks.push(Block::Tiles {
        tiles: vec![
            tile("Score", "71", "of 100", Tone::Warning),
            tile("Rules", "240", "12 disabled", Tone::Plain),
            tile("Critical findings", "3", "in 2 checks", Tone::Bad),
            tile("Never matched", "41", "in 90 days", Tone::Note),
        ],
    });
    d.heading(1, "Summary").text(
        "This report lists what was found in the policy, most severe first. Every finding names the rule, what is \
         wrong with it, and what to change.\n\nNothing was changed on the firewall.",
    );
    d.blocks.push(Block::Callout {
        tone: Tone::Bad,
        title: "Any service from the Internet reaches the management network".into(),
        text: "Rule 17 allows every address in untrust to reach 10.10.20.0/24 on any port.".into(),
    });
    let bar = |l: &str, v: f64, tone| Bar { label: l.into(), value: v, text: format!("{v}"), tone };
    d.blocks.push(Block::Bars {
        title: "Findings by area".into(),
        bars: vec![
            bar("Exposure", 14.0, Tone::Bad),
            bar("Threat prevention", 31.0, Tone::Warning),
            bar("Hygiene", 58.0, Tone::Note),
            bar("Logging", 6.0, Tone::Plain),
        ],
        most: None,
    });
    d.heading(1, "Findings").heading(2, "Exposure");
    let mut t = Table::new(
        "Rules open to the Internet",
        &["#Position", "Rule", "`Source", "`Destination", "Verdict"],
    );
    for n in 1..60 {
        t.row([
            n.to_string().into(),
            format!("Allow partner access {n}").into(),
            "10.0.0.0/8, 192.168.0.0/16, 172.16.0.0/12".into(),
            if n % 7 == 0 {
                "2001:db8:aaaa:bbbb::/64, 203.0.113.0/24, 198.51.100.7".into()
            } else {
                "any".into()
            },
            Cell::toned(
                if n % 3 == 0 { "Critical" } else { "Shadowed" },
                if n % 3 == 0 { Tone::Bad } else { Tone::Warning },
            ),
        ]);
    }
    d.table(t, "No rules.");
    d.heading(2, "How to fix it");
    d.blocks.push(Block::List {
        items: vec!["Limit the source to known partners.".into(), "Log at session end.".into()],
    });
    d.blocks.push(Block::Code {
        text:
            "set rulebase security rules \"Allow partner access 17\" source [ Partner-A Partner-B ]\ncommit"
                .into(),
    });
    d.blocks.push(Block::Facts {
        items: vec![("Model".into(), "PA-3430".into()), ("Serial number".into(), "000000000102".into())],
    });
    for f in Format::ALL {
        std::fs::write(folder.join(format!("sample.{}", f.extension())), d.write(f).unwrap()).unwrap();
    }
}
