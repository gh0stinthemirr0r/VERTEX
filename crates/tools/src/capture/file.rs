//! pcap and pcapng files, read without copying the packets.

use crate::{Result, ToolError};

/// Where one packet stands in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Raw {
    /// Microseconds since 1970.
    pub at: i64,
    pub start: usize,
    pub captured: u32,
    /// As long as it was on the wire.
    pub length: u32,
    pub link: u16,
}

struct Reader<'a> {
    data: &'a [u8],
    big: bool,
}

impl Reader<'_> {
    fn u16(&self, at: usize) -> Option<u16> {
        let b = self.data.get(at..at + 2)?.try_into().ok()?;
        Some(if self.big { u16::from_be_bytes(b) } else { u16::from_le_bytes(b) })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let b = self.data.get(at..at + 4)?.try_into().ok()?;
        Some(if self.big { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) })
    }
}

/// Reads what is there. A file that was cut off keeps its complete packets.
pub(super) fn read(data: &[u8]) -> Result<Vec<Raw>> {
    match data.get(..4) {
        Some([0xd4, 0xc3, 0xb2, 0xa1]) => Ok(classic(data, false, 1)),
        Some([0xa1, 0xb2, 0xc3, 0xd4]) => Ok(classic(data, true, 1)),
        Some([0x4d, 0x3c, 0xb2, 0xa1]) => Ok(classic(data, false, 1000)),
        Some([0xa1, 0xb2, 0x3c, 0x4d]) => Ok(classic(data, true, 1000)),
        Some([0x0a, 0x0d, 0x0d, 0x0a]) => Ok(blocks(data)),
        _ => Err(ToolError::Input("This is neither a pcap nor a pcapng file".into())),
    }
}

fn classic(data: &[u8], big: bool, per_micro: i64) -> Vec<Raw> {
    let r = Reader { data, big };
    let link = r.u32(20).unwrap_or(1) as u16;
    let mut out = Vec::new();
    let mut at = 24;
    while let (Some(sec), Some(part), Some(captured), Some(length)) =
        (r.u32(at), r.u32(at + 4), r.u32(at + 8), r.u32(at + 12))
    {
        let start = at + 16;
        let end = start.saturating_add(captured as usize);
        if end > data.len() {
            break;
        }
        let time = i64::from(sec) * 1_000_000 + i64::from(part) / per_micro;
        out.push(Raw { at: time, start, captured, length, link });
        at = end;
    }
    out
}

/// How an interface counts time.
#[derive(Clone, Copy)]
struct Interface {
    link: u16,
    per_second: u64,
    offset: i64,
    limit: u32,
}

fn interface(r: &Reader<'_>, body: usize, end: usize) -> Option<Interface> {
    let mut out = Interface { link: r.u16(body)?, per_second: 1_000_000, offset: 0, limit: r.u32(body + 4)? };
    let mut at = body + 8;
    while at + 4 <= end {
        let (kind, size) = (r.u16(at)?, usize::from(r.u16(at + 2)?));
        match (kind, size) {
            (0, _) => break,
            (9, 1) => {
                let v = *r.data.get(at + 4)?;
                let (base, power) =
                    if v & 0x80 == 0 { (10u64, u32::from(v)) } else { (2, u32::from(v & 0x7f)) };
                out.per_second = base.checked_pow(power).filter(|n| *n > 0)?;
            }
            (14, 8) => {
                let (a, b) = (u64::from(r.u32(at + 4)?), u64::from(r.u32(at + 8)?));
                out.offset = (if r.big { a << 32 | b } else { b << 32 | a }) as i64;
            }
            _ => {}
        }
        at += 4 + size.next_multiple_of(4);
    }
    Some(out)
}

fn blocks(data: &[u8]) -> Vec<Raw> {
    let mut r = Reader { data, big: false };
    let mut interfaces: Vec<Interface> = Vec::new();
    let mut out: Vec<Raw> = Vec::new();
    let mut at = 0;
    while let Some(kind) = r.u32(at) {
        // The first block of a section says how numbers are written in it.
        if kind == 0x0a0d_0d0a {
            r.big = data.get(at + 8..at + 12) == Some(&[0x1a, 0x2b, 0x3c, 0x4d]);
            interfaces.clear();
        }
        let Some(size) = r.u32(at + 4).map(|s| s as usize).filter(|s| *s >= 12 && s % 4 == 0) else { break };
        let (body, end) = (at + 8, at + size - 4);
        if end > data.len() {
            break;
        }
        match kind {
            1 => match interface(&r, body, end) {
                Some(i) => interfaces.push(i),
                None => break,
            },
            6 => {
                let head =
                    (r.u32(body), r.u32(body + 4), r.u32(body + 8), r.u32(body + 12), r.u32(body + 16));
                if let (Some(i), Some(high), Some(low), Some(captured), Some(length)) = head
                    && let Some(i) = interfaces.get(i as usize)
                    && body + 20 + captured as usize <= end
                {
                    let ticks = u128::from(u64::from(high) << 32 | u64::from(low));
                    let time = (ticks * 1_000_000 / u128::from(i.per_second)) as i64;
                    let time = time.saturating_add(i.offset.saturating_mul(1_000_000));
                    out.push(Raw { at: time, start: body + 20, captured, length, link: i.link });
                }
            }
            3 => {
                if let (Some(length), Some(i)) = (r.u32(body), interfaces.first()) {
                    let room = end.saturating_sub(body + 4) as u32;
                    let limit = if i.limit == 0 { room } else { i.limit };
                    let captured = length.min(limit).min(room);
                    // Such packets have no time, so they take that of the one before.
                    let time = out.last().map_or(0, |p| p.at);
                    out.push(Raw { at: time, start: body + 4, captured, length, link: i.link });
                }
            }
            _ => {}
        }
        at += size;
    }
    out
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(in crate::capture) fn block(kind: u32, body: &[u8]) -> Vec<u8> {
        let size = (body.len().next_multiple_of(4) + 12) as u32;
        let mut out = [kind.to_le_bytes(), size.to_le_bytes()].concat();
        out.extend(body);
        out.resize(size as usize - 4, 0);
        out.extend(size.to_le_bytes());
        out
    }

    #[test]
    fn newer_files_are_read() {
        let mut f =
            block(0x0a0d_0d0a, &[0x4d, 0x3c, 0x2b, 0x1a, 1, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255]);
        // Nanoseconds.
        f.extend(block(1, &[1, 0, 0, 0, 0, 0, 4, 0, 9, 0, 1, 0, 9, 0, 0, 0, 0, 0, 0, 0]));
        let ns: u64 = 1_700_000_000_123_456_789;
        let mut body = vec![0; 4];
        body.extend(((ns >> 32) as u32).to_le_bytes());
        body.extend((ns as u32).to_le_bytes());
        body.extend([5, 0, 0, 0, 60, 0, 0, 0, 1, 2, 3, 4, 5]);
        f.extend(block(6, &body));
        f.extend(block(99, &[1]));
        f.extend(block(3, &[2, 0, 0, 0, 8, 9]));
        let p = read(&f).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].at, p[0].captured, p[0].length), (1_700_000_000_123_456, 5, 60));
        assert_eq!(&f[p[0].start..p[0].start + 5], [1, 2, 3, 4, 5]);
        assert_eq!((&f[p[1].start..p[1].start + 2], p[1].at), (&[8u8, 9][..], p[0].at));
        // Every cut leaves something readable and nothing crashes.
        for n in 4..f.len() {
            assert!(read(&f[..n]).unwrap().len() <= 2);
        }
    }

    #[test]
    fn made_up_numbers_do_no_harm() {
        let head =
            block(0x0a0d_0d0a, &[0x4d, 0x3c, 0x2b, 0x1a, 1, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255]);
        // Seconds as the unit, and the largest and smallest offset there is.
        for offset in [i64::MAX, i64::MIN] {
            let mut f = head.clone();
            let mut body = vec![1, 0, 0, 0, 0, 0, 4, 0, 9, 0, 1, 0, 0, 0, 0, 0, 14, 0, 8, 0];
            body.extend(offset.to_le_bytes());
            f.extend(block(1, &body));
            f.extend(block(6, &[&[0; 4][..], &[255; 8], &[0; 8]].concat()));
            f.extend(block(6, &[0; 20]));
            // Without room for even its own length.
            f.extend(block(3, &[]));
            let p = read(&f).unwrap();
            assert_eq!((p.len(), p[2].captured), (3, 0));
            assert!(p[2].start <= f.len());
        }
    }

    #[test]
    fn other_files_are_refused() {
        assert!(read(b"").is_err() && read(b"PK\x03\x04").is_err());
    }
}
