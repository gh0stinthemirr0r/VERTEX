//! Tech-support files, read in memory. Nothing is ever unpacked to disk, so a
//! hostile archive cannot write anywhere.

use flate2::read::GzDecoder;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::Read;
use std::ops::Range;
use ts_rs::TS;

/// Largest file that is kept. Longer ones are cut.
const FILE_LIMIT: u64 = 64 << 20;
/// Everything kept together.
const TOTAL_LIMIT: usize = 768 << 20;
/// Everything unpacked, kept or not. Stops an archive that never ends.
const UNPACK_LIMIT: u64 = 16 << 30;
/// Matching lines returned by a search.
const FOUND: usize = 1000;

#[derive(Debug, thiserror::Error)]
pub enum BundleError {
    #[error("This is not a support file: {0}")]
    Unreadable(String),
    #[error("The archive holds more than can be read safely")]
    TooLarge,
    #[error("The archive contains neither command output nor a configuration")]
    Nothing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BundleFile {
    pub path: String,
    #[ts(type = "number")]
    pub size: u64,
    /// Only the beginning was kept.
    pub cut: bool,
}

/// A line that matched a search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub path: String,
    pub line: u32,
    pub text: String,
}

/// What a search came upon.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundLines {
    pub lines: Vec<Found>,
    /// Lines that match as well, but are not listed.
    pub more: u32,
}

struct Kept {
    info: BundleFile,
    text: String,
}

/// The contents of a support file.
pub struct Bundle {
    files: Vec<Kept>,
    /// Command, file and the place of its output in there.
    commands: Vec<(String, usize, Range<usize>)>,
}

/// Whether a file in the archive is of any use here.
fn wanted(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    let last = p.rsplit('/').next().unwrap_or(&p);
    let ending = [".txt", ".xml", ".log", ".log.old", ".conf", ".info"].iter().any(|e| last.ends_with(e));
    // Dumps and databases are large and mean nothing as text.
    ending && !p.contains("/core") && !p.contains(".pcap")
}

impl Bundle {
    /// Reads a `.tgz` as the firewall produces it.
    pub fn read(archive: impl Read) -> Result<Self, BundleError> {
        let unreadable = |e: std::io::Error| BundleError::Unreadable(e.to_string());
        let mut unpacked = GzDecoder::new(archive).take(UNPACK_LIMIT);
        let mut files = Vec::new();
        let mut total = 0;
        {
            let mut tar = tar::Archive::new(&mut unpacked);
            for entry in tar.entries().map_err(unreadable)? {
                let entry = match entry {
                    Ok(e) => e,
                    // A truncated archive still has a useful beginning.
                    Err(_) if !files.is_empty() => break,
                    Err(e) => return Err(unreadable(e)),
                };
                if !entry.header().entry_type().is_file() {
                    continue;
                }
                let path =
                    entry.path().map_err(unreadable)?.to_string_lossy().trim_start_matches("./").to_owned();
                if !wanted(&path) {
                    continue;
                }
                let size = entry.size();
                let mut raw = Vec::new();
                if entry.take(FILE_LIMIT).read_to_end(&mut raw).is_err() && raw.is_empty() {
                    break;
                }
                total += raw.len();
                if total > TOTAL_LIMIT {
                    return Err(BundleError::TooLarge);
                }
                let text = match String::from_utf8(raw) {
                    Ok(t) => t,
                    Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
                };
                files.push(Kept { info: BundleFile { path, size, cut: size > FILE_LIMIT }, text });
            }
        }
        if unpacked.limit() == 0 {
            return Err(BundleError::TooLarge);
        }
        files.sort_by(|a, b| a.info.path.cmp(&b.info.path));
        let commands = files.iter().enumerate().flat_map(|(i, f)| {
            let output = f.info.path.contains("techsupport")
                || f.info.path.contains("/cli/")
                || f.info.path.starts_with("cli/");
            let found = if output { outputs(&f.text) } else { Vec::new() };
            found.into_iter().map(move |(command, place)| (command, i, place))
        });
        let commands: Vec<_> = commands.collect();
        let bundle = Self { files, commands };
        if bundle.commands.is_empty() && bundle.configuration().is_none() {
            return Err(BundleError::Nothing);
        }
        Ok(bundle)
    }

    pub fn files(&self) -> impl Iterator<Item = &BundleFile> {
        self.files.iter().map(|f| &f.info)
    }

    pub fn text(&self, path: &str) -> Option<&str> {
        self.files.iter().find(|f| f.info.path == path).map(|f| f.text.as_str())
    }

    /// The commands whose output is in the file.
    pub fn commands(&self) -> impl Iterator<Item = &str> {
        self.commands.iter().map(|(c, ..)| c.as_str())
    }

    pub fn output(&self, command: &str) -> Option<&str> {
        let (_, file, place) = self.commands.iter().find(|(c, ..)| c == command)?;
        self.files.get(*file)?.text.get(place.clone())
    }

    /// The running configuration. With pushed policy merged in, if there is one.
    pub fn configuration(&self) -> Option<&str> {
        let is = |f: &&Kept, name: &str| f.info.path.rsplit('/').next() == Some(name);
        let names = ["merged-running-config.xml", ".merged-running-config.xml", "running-config.xml"];
        let mut found =
            names.iter().filter_map(|n| self.files.iter().find(|f| is(f, n) && f.text.contains("<config")));
        found.next().map(|f| f.text.as_str())
    }

    /// `name: value` lines of `show system info`.
    pub fn info(&self, name: &str) -> Option<&str> {
        let lines = self.output("show system info")?.lines();
        lines.filter_map(|l| l.split_once(':')).find(|(n, _)| n.trim() == name).map(|(_, v)| v.trim())
    }

    /// Searches all files, or those whose path contains `within`.
    pub fn search(&self, pattern: &str, within: &str) -> Result<FoundLines, regex::Error> {
        let r = RegexBuilder::new(pattern).case_insensitive(true).size_limit(1 << 20).build()?;
        let mut out = FoundLines::default();
        for f in self.files.iter().filter(|f| f.info.path.contains(within)) {
            for (n, line) in f.text.lines().enumerate().filter(|(_, l)| r.is_match(l)) {
                if out.lines.len() == FOUND {
                    out.more += 1;
                    continue;
                }
                let line = line.trim_end();
                let text = match line.char_indices().nth(400) {
                    Some((end, _)) => format!("{}…", &line[..end]),
                    None => line.to_owned(),
                };
                out.lines.push(Found { path: f.info.path.clone(), line: n as u32 + 1, text });
            }
        }
        Ok(out)
    }
}

/// Finds `> show system info` headings and what follows each of them.
fn outputs(text: &str) -> Vec<(String, Range<usize>)> {
    static HEADING: std::sync::LazyLock<Option<Regex>> = std::sync::LazyLock::new(|| {
        Regex::new(r"(?m)^> ((?:show|debug|request|test|less) [^\r\n]+?)\s*$").ok()
    });
    let Some(heading) = HEADING.as_ref() else { return Vec::new() };
    let places: Vec<(String, usize, usize)> = heading
        .captures_iter(text)
        .filter_map(|c| Some((c.get(1)?.as_str().to_owned(), c.get(0)?.start(), c.get(0)?.end())))
        .collect();
    let mut seen = HashSet::new();
    let mut out: Vec<(String, Range<usize>)> = Vec::new();
    for (i, (command, _, start)) in places.iter().enumerate() {
        let end = places.get(i + 1).map_or(text.len(), |(_, next, _)| *next);
        // The same command may appear again. The first output is kept.
        if seen.insert(command.as_str()) {
            out.push((command.clone(), *start..end));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        for (path, data) in files {
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            // Written directly, because the library refuses dangerous paths.
            h.as_mut_bytes()[..path.len()].copy_from_slice(path.as_bytes());
            h.set_cksum();
            tar.append(&h, *data).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap()
    }

    const OUTPUT: &[u8] = b"\n> show system info\n\nhostname: edge\nsw-version: 11.1.6\n\n> show clock\n\nTue Dec 22\n> show system info\nagain\n";

    #[test]
    fn reads_commands_configuration_and_logs() {
        let raw = archive(&[
            ("./tmp/cli/techsupport_1.txt", OUTPUT),
            ("opt/pancfg/mgmt/saved-configs/running-config.xml", b"<config version=\"11.1.0\"/>"),
            ("var/log/pan/ms.log", b"one\nError: something\nthree \xff\n"),
            ("var/cores/dp.core", b"binary"),
        ]);
        let b = Bundle::read(&raw[..]).unwrap();
        assert_eq!(b.files().count(), 3);
        assert_eq!(b.commands().collect::<Vec<_>>(), ["show system info", "show clock"]);
        assert_eq!(b.info("sw-version"), Some("11.1.6"));
        assert!(b.output("show clock").unwrap().contains("Tue"));
        assert!(b.configuration().unwrap().starts_with("<config"));
        let FoundLines { lines, more } = b.search("error", "").unwrap();
        assert_eq!((lines.len(), lines[0].line, more), (1, 2, 0));
        assert_eq!(lines[0].path, "var/log/pan/ms.log");
        assert!(b.search("(", "").is_err());
    }

    #[test]
    fn many_commands_take_no_time() {
        let text: String = (0..100_000).map(|n| format!("> show thing number {n}\n\nx\n")).collect();
        let found = outputs(&text);
        assert_eq!((found.len(), found[7].0.as_str()), (100_000, "show thing number 7"));
    }

    #[test]
    fn hostile_and_useless_files_do_no_harm() {
        // A path that leaves the folder is only a name here.
        let raw = archive(&[("../../../evil.txt", b"x"), ("cli/techsupport.txt", OUTPUT)]);
        let b = Bundle::read(&raw[..]).unwrap();
        assert!(b.text("../../../evil.txt").is_some());
        assert!(!std::path::Path::new("../../../evil.txt").exists());
        assert!(matches!(Bundle::read(&b"not an archive"[..]), Err(BundleError::Unreadable(_))));
        assert!(matches!(Bundle::read(&archive(&[("notes.txt", b"hello")])[..]), Err(BundleError::Nothing)));
        // A file that was cut off in transfer still helps.
        let long = vec![b'a'; 400_000];
        let noise: Vec<u8> =
            long.iter().enumerate().map(|(i, b)| b.wrapping_add((i * 7919 % 97) as u8 % 25)).collect();
        let whole = archive(&[("cli/techsupport.txt", OUTPUT), ("var/log/pan/big.log", &noise)]);
        let b = Bundle::read(&whole[..whole.len() / 2]).unwrap();
        assert_eq!(b.info("hostname"), Some("edge"));
    }
}
