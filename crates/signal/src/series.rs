//! A long history in little memory. Finished pieces are compressed: regular
//! measurements take two to four bytes each instead of twelve.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use ts_rs::TS;

/// Points in a finished piece.
const FULL: usize = 256;

/// A compressed piece of a series with a summary of what is inside.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub first: i64,
    pub last: i64,
    pub points: u32,
    pub low: f32,
    pub high: f32,
    pub sum: f64,
    pub data: Vec<u8>,
}

fn put(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn take(data: &mut &[u8]) -> Option<u64> {
    let (mut v, mut shift) = (0u64, 0);
    loop {
        let (b, rest) = data.split_first()?;
        *data = rest;
        v |= u64::from(b & 0x7f).checked_shl(shift)?;
        if b & 0x80 == 0 {
            return Some(v);
        }
        shift += 7;
    }
}

fn zigzag(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzigzag(v: u64) -> i64 {
    (v >> 1) as i64 ^ -((v & 1) as i64)
}

impl Chunk {
    /// Times are stored as changes of their distance, values as the bits that
    /// differ from the previous one. Both are nearly always tiny.
    pub fn pack(points: &[(i64, f32)]) -> Option<Self> {
        let (first, last) = (points.first()?.0, points.last()?.0);
        let mut data = Vec::with_capacity(points.len() * 4);
        let (mut time, mut step, mut bits) = (0i64, 0i64, 0u32);
        for (t, v) in points {
            let next = t.wrapping_sub(time);
            put(&mut data, zigzag(next.wrapping_sub(step)));
            put(&mut data, u64::from((v.to_bits() ^ bits).reverse_bits()));
            (time, step, bits) = (*t, next, v.to_bits());
        }
        data.shrink_to_fit();
        let values = || points.iter().map(|p| p.1);
        Some(Self {
            first,
            last,
            points: points.len() as u32,
            low: values().fold(f32::INFINITY, f32::min),
            high: values().fold(f32::NEG_INFINITY, f32::max),
            sum: values().map(f64::from).sum(),
            data,
        })
    }

    /// Restores a piece whose summary was not kept.
    pub fn from_data(data: &[u8], points: u32) -> Option<Self> {
        let list = unpack(data, points);
        let chunk = Self::pack(&list)?;
        (chunk.points == points).then_some(chunk)
    }

    pub fn unpack(&self) -> Vec<(i64, f32)> {
        unpack(&self.data, self.points)
    }
}

fn unpack(mut data: &[u8], points: u32) -> Vec<(i64, f32)> {
    let mut out = Vec::with_capacity((points as usize).min(data.len()));
    let (mut time, mut step, mut bits) = (0i64, 0i64, 0u32);
    for _ in 0..points {
        let (Some(a), Some(b)) = (take(&mut data), take(&mut data)) else { break };
        step = step.wrapping_add(unzigzag(a));
        time = time.wrapping_add(step);
        bits ^= (b as u32).reverse_bits();
        out.push((time, f32::from_bits(bits)));
    }
    out
}

/// Several measurements seen as one, for drawing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    #[ts(type = "number")]
    pub at: i64,
    pub low: f32,
    pub high: f32,
    pub mean: f32,
}

/// One metric over time, oldest first.
#[derive(Debug, Clone, Default)]
pub struct Series {
    packed: VecDeque<Chunk>,
    open: Vec<(i64, f32)>,
}

impl Series {
    /// Adds a measurement. Returns the piece it completed, for storage.
    /// Measurements out of order or without a number are dropped.
    pub fn push(&mut self, at: i64, value: f64) -> Option<&Chunk> {
        if !value.is_finite() || self.last().is_some_and(|(t, _)| t >= at) {
            return None;
        }
        self.open.push((at, value as f32));
        if self.open.len() < FULL {
            return None;
        }
        let chunk = Chunk::pack(&std::mem::take(&mut self.open))?;
        self.packed.push_back(chunk);
        self.packed.back()
    }

    /// Puts stored history in front of what has been measured since.
    pub fn prepend(&mut self, mut older: Vec<Chunk>) {
        let start = self.first().unwrap_or(i64::MAX);
        older.retain(|c| c.last < start);
        older.sort_by_key(|c| c.first);
        for c in older.into_iter().rev() {
            self.packed.push_front(c);
        }
    }

    /// The unfinished piece, so that nothing is lost on exit.
    pub fn unfinished(&self) -> Option<Chunk> {
        Chunk::pack(&self.open)
    }

    pub fn first(&self) -> Option<i64> {
        self.packed.front().map(|c| c.first).or_else(|| self.open.first().map(|p| p.0))
    }

    pub fn last(&self) -> Option<(i64, f32)> {
        self.open.last().copied().or_else(|| self.packed.back().and_then(|c| c.unpack().last().copied()))
    }

    pub fn len(&self) -> usize {
        self.packed.iter().map(|c| c.points as usize).sum::<usize>() + self.open.len()
    }

    pub fn is_empty(&self) -> bool {
        self.open.is_empty() && self.packed.is_empty()
    }

    /// Bytes held by the finished pieces.
    pub fn bytes(&self) -> usize {
        self.packed.iter().map(|c| c.data.len()).sum()
    }

    pub fn forget_before(&mut self, at: i64) {
        while self.packed.front().is_some_and(|c| c.last < at) {
            self.packed.pop_front();
        }
    }

    pub fn range(&self, from: i64, to: i64) -> Vec<(i64, f32)> {
        let mut out = Vec::new();
        for c in self.packed.iter().filter(|c| c.last >= from && c.first <= to) {
            out.extend(c.unpack().into_iter().filter(|p| p.0 >= from && p.0 <= to));
        }
        out.extend(self.open.iter().filter(|p| p.0 >= from && p.0 <= to));
        out
    }

    pub fn values(&self, from: i64, to: i64) -> Vec<f64> {
        self.range(from, to).into_iter().map(|p| f64::from(p.1)).collect()
    }

    /// At most `count` buckets of equal length. Peaks and dips stay visible,
    /// however much is drawn into one pixel. Empty stretches have no bucket.
    pub fn buckets(&self, from: i64, to: i64, count: usize) -> Vec<Bucket> {
        let width = ((to - from) / count.max(1) as i64).max(1);
        let slot = |t: i64| (t - from) / width;
        // Slot, lowest, highest, sum and number of measurements.
        let mut out: Vec<(i64, f32, f32, f64, u32)> = Vec::new();
        let mut add = |s: i64, low: f32, high: f32, sum: f64, n: u32| match out.last_mut() {
            Some(l) if l.0 == s => *l = (s, l.1.min(low), l.2.max(high), l.3 + sum, l.4 + n),
            _ => out.push((s, low, high, sum, n)),
        };
        for c in self.packed.iter().filter(|c| c.last >= from && c.first <= to) {
            // A piece inside one bucket needs no unpacking.
            if c.first >= from && c.last <= to && slot(c.first) == slot(c.last) {
                add(slot(c.first), c.low, c.high, c.sum, c.points);
                continue;
            }
            for (t, v) in c.unpack().into_iter().filter(|p| p.0 >= from && p.0 <= to) {
                add(slot(t), v, v, f64::from(v), 1);
            }
        }
        for (t, v) in self.open.iter().filter(|p| p.0 >= from && p.0 <= to) {
            add(slot(*t), *v, *v, f64::from(*v), 1);
        }
        let bucket = |(s, low, high, sum, n): (i64, f32, f32, f64, u32)| Bucket {
            at: from + s * width + width / 2,
            low,
            high,
            mean: (sum / f64::from(n)) as f32,
        };
        out.into_iter().map(bucket).collect()
    }
}
