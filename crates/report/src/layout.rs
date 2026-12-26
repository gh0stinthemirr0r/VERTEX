//! What formats with pages have in common: how wide columns become, and which
//! way round the page is.

use crate::{Document, Table};

/// More columns than this need the page on its side.
const UPRIGHT: usize = 6;
/// More than this need smaller letters as well.
const DENSE: usize = 10;

fn most_columns(d: &Document) -> usize {
    d.tables().map(|t| t.columns.len()).max().unwrap_or(0)
}

pub(crate) fn is_turned(d: &Document) -> bool {
    most_columns(d) > UPRIGHT
}

pub(crate) fn is_dense(d: &Document) -> bool {
    most_columns(d) > DENSE
}

/// How many tiles stand next to each other, so that no row looks lost.
pub(crate) fn across(tiles: usize) -> usize {
    match tiles {
        0..=4 => tiles,
        5 | 6 => 3,
        _ => 4,
    }
}

/// The parts of a text that should not be broken. Lines end after spaces,
/// commas and hyphens.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive([' ', ',', '\n', '-', '\\', '_']).map(str::trim_end)
}

/// Gives every column what its longest word needs, and shares out the rest by
/// how much more each could use. `measure` tells how wide a text is in a cell
/// of that column, or in its head.
pub(crate) fn columns(t: &Table, room: f32, measure: impl Fn(usize, &str, bool) -> f32) -> Vec<f32> {
    // One long text is no reason to leave nothing to the others.
    let (word, line) = (room * 0.3, room * 0.6);
    let (mut least, mut best) = (Vec::new(), Vec::new());
    for (i, c) in t.columns.iter().enumerate() {
        let cells = t.rows.iter().take(400).filter_map(|r| r.get(i)).map(|c| (c.text.as_str(), false));
        let (mut a, mut b) = (0.0_f32, 0.0_f32);
        for (text, head) in cells.chain([(c.name.as_str(), true)]) {
            a = words(text).map(|w| measure(i, w, head)).fold(a, f32::max);
            b = text.lines().map(|l| measure(i, l, head)).fold(b, f32::max);
        }
        least.push(a.min(word));
        best.push(b.min(line).max(a.min(word)));
    }
    share(&least, &best, room)
}

fn share(least: &[f32], best: &[f32], room: f32) -> Vec<f32> {
    let (low, high): (f32, f32) = (least.iter().sum(), best.iter().sum());
    let count = least.len().max(1) as f32;
    if high <= room {
        // Everything fits on one line. Spread what is left evenly.
        return best.iter().map(|b| b + (room - high) / count).collect();
    }
    if low < room {
        let part = (room - low) / (high - low);
        return least.iter().zip(best).map(|(l, b)| l + (b - l) * part).collect();
    }
    // Too little for every word: the widest give way first, so that a number
    // is never broken.
    let mut sorted = least.to_vec();
    sorted.sort_by(f32::total_cmp);
    let mut left = room;
    for (i, l) in sorted.iter().enumerate() {
        let even = left / (sorted.len() - i) as f32;
        if *l >= even {
            return least.iter().map(|l| l.min(even)).collect();
        }
        left -= l;
    }
    least.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_columns_stay_whole() {
        let close = |a: Vec<f32>, b: &[f32]| {
            assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01), "{a:?}");
        };
        close(share(&[10.0, 20.0], &[20.0, 40.0], 100.0), &[40.0, 60.0]);
        close(share(&[10.0, 20.0], &[20.0, 60.0], 55.0), &[15.0, 40.0]);
        close(share(&[10.0, 90.0, 60.0], &[10.0, 200.0, 90.0], 90.0), &[10.0, 40.0, 40.0]);
        close(share(&[10.0, 30.0, 90.0], &[10.0, 30.0, 90.0], 100.0), &[10.0, 30.0, 60.0]);
        close(share(&[], &[], 100.0), &[]);
    }

    #[test]
    fn what_belongs_together_is_not_broken() {
        let all: Vec<&str> = words("panw-known-ip-list, 10.0.0.0/8 lab\\grp-users").collect();
        assert_eq!(all, ["panw-", "known-", "ip-", "list,", "", "10.0.0.0/8", "lab\\", "grp-", "users"]);
    }
}
