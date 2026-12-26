//! Makes a PDF smaller. The library writes every small object as plain text,
//! and the structure of a long table takes a hundred thousand of them. Since
//! version 1.5 of PDF, such objects can go into compressed streams together,
//! and the list of where everything is can be a stream as well.

use flate2::Compression;
use flate2::write::ZlibEncoder;
use rayon::prelude::*;
use std::io::Write;

/// So many objects share a stream. Who reads one of them has to unpack all.
const TOGETHER: usize = 200;

/// The same file, smaller, or just the same if it is not built as expected.
pub(crate) fn pack(file: Vec<u8>) -> Vec<u8> {
    match packed(&file) {
        Some(small) if small.len() < file.len() => small,
        _ => file,
    }
}

#[derive(Clone, Copy)]
enum Place {
    Nowhere,
    /// So far from the start of the file.
    At(usize),
    /// In the stream with this number, and which of its objects it is.
    In(usize, usize),
}

/// What a file says at its end.
struct Contents<'a> {
    /// Where each object starts.
    objects: Vec<Option<usize>>,
    /// Where this list does.
    list: usize,
    /// Everything else, for example which object is the root.
    rest: &'a [u8],
}

impl<'a> Contents<'a> {
    fn of(file: &'a [u8]) -> Option<Self> {
        let number = |text: &[u8]| str::from_utf8(text).ok()?.trim().parse::<usize>().ok();
        let end = file.strip_suffix(b"\n%%EOF")?;
        let list = number(end.get(end.iter().rposition(|b| *b == b'\n')?..)?)?;
        let table = file.get(list..)?.strip_prefix(b"xref\n0 ")?;
        let (count, table) = table.split_at_checked(table.iter().position(|b| *b == b'\n')?)?;
        let (entries, rest) = table.get(1..)?.split_at_checked(number(count)?.checked_mul(20)?)?;
        let entry = |e: &[u8; 20]| match e[17] {
            b'n' => number(&e[..10]).map(Some),
            b'f' => Some(None),
            _ => None,
        };
        let objects = entries.as_chunks().0.iter().map(entry).collect::<Option<_>>()?;
        let rest = rest.strip_prefix(b"trailer\n<</Size ")?;
        let rest = rest.get(rest.iter().position(|b| !b.is_ascii_digit())?..)?;
        let close = b">>\nstartxref\n";
        let rest = rest.get(..rest.windows(close.len()).rposition(|w| w == close)?)?;
        Some(Self { objects, list, rest })
    }

    /// Every object with its number, in the order they stand in the file.
    fn each(&self, file: &'a [u8]) -> Option<Vec<(usize, &'a [u8])>> {
        let mut found: Vec<(usize, usize)> =
            self.objects.iter().enumerate().filter_map(|(n, at)| Some(((*at)?, n))).collect();
        found.sort_unstable();
        let ends = found.iter().skip(1).map(|f| f.0).chain([self.list]);
        found.iter().zip(ends).map(|(&(at, n), end)| Some((n, file.get(at..end)?))).collect()
    }
}

/// What an object says, without its number.
fn body(n: usize, object: &[u8]) -> Option<&[u8]> {
    let body = object.strip_prefix(format!("{n} 0 obj\n").as_bytes())?;
    Some(body.trim_ascii_end().strip_suffix(b"endobj")?.trim_ascii_end())
}

fn packed(file: &[u8]) -> Option<Vec<u8>> {
    let contents = Contents::of(file)?;
    let objects = contents.each(file)?;
    let mut places = vec![Place::Nowhere; contents.objects.len()];
    let mut out = file.get(..contents.objects.iter().flatten().copied().min()?)?.to_vec();
    let mut small = Vec::new();
    for (n, object) in objects {
        let body = body(n, object)?;
        if body.ends_with(b"endstream") {
            places[n] = Place::At(out.len());
            out.extend_from_slice(object);
        } else {
            small.push((n, body));
        }
    }

    // Packing takes the time, and one part does not depend on the others.
    let parts: Vec<(String, Vec<u8>)> = small.par_chunks(TOGETHER).map(together).collect::<Option<_>>()?;
    for (part, (about, data)) in small.chunks(TOGETHER).zip(parts) {
        for (i, (n, _)) in part.iter().enumerate() {
            places[*n] = Place::In(places.len(), i);
        }
        let start = out.len();
        write_stream(&mut out, places.len(), about.as_bytes(), &data);
        places.push(Place::At(start));
    }

    // The list of all objects is the last one of them, and names itself too.
    let start = out.len();
    places.push(Place::At(start));
    let wide = (usize::BITS - start.leading_zeros()).div_ceil(8) as usize;
    let mut list = Vec::with_capacity(places.len() * (wide + 3));
    for (n, place) in places.iter().enumerate() {
        let (kind, first, second) = match *place {
            // The first one is always there, and never used.
            Place::Nowhere => (0, 0, if n == 0 { u16::MAX } else { 0 }),
            Place::At(at) => (1, at, 0),
            Place::In(stream, i) => (2, stream, u16::try_from(i).ok()?),
        };
        let first = first.to_be_bytes();
        list.push(kind);
        list.extend_from_slice(first.get(first.len().checked_sub(wide)?..)?);
        list.extend_from_slice(&second.to_be_bytes());
    }
    let about = format!("/Type/XRef/W[1 {wide} 2]/Size {}", places.len());
    write_stream(&mut out, places.len() - 1, &[about.as_bytes(), contents.rest].concat(), &squeezed(&list)?);
    out.extend_from_slice(format!("startxref\n{start}\n%%EOF").as_bytes());
    Some(out)
}

/// One stream with these objects: what it says about itself, and its content.
fn together(objects: &[(usize, &[u8])]) -> Option<(String, Vec<u8>)> {
    let (mut index, mut bodies) = (String::new(), Vec::new());
    for (n, body) in objects {
        index.push_str(&format!("{n} {} ", bodies.len()));
        bodies.extend_from_slice(body);
        bodies.push(b'\n');
    }
    let about = format!("/Type/ObjStm/N {}/First {}", objects.len(), index.len());
    Some((about, squeezed(&[index.as_bytes(), &bodies].concat())?))
}

fn squeezed(content: &[u8]) -> Option<Vec<u8>> {
    let mut packer = ZlibEncoder::new(Vec::new(), Compression::default());
    packer.write_all(content).ok()?;
    packer.finish().ok()
}

fn write_stream(out: &mut Vec<u8>, n: usize, about: &[u8], data: &[u8]) {
    out.extend_from_slice(format!("{n} 0 obj\n<<").as_bytes());
    out.extend_from_slice(about);
    out.extend_from_slice(format!("/Filter/FlateDecode/Length {}>>\nstream\n", data.len()).as_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream\nendobj\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::unpacked;
    use crate::tests::sample;
    use std::io::Read;

    fn after<'a>(text: &'a [u8], mark: &str) -> &'a [u8] {
        let at = text.windows(mark.len()).position(|w| w == mark.as_bytes()).unwrap();
        &text[at + mark.len()..]
    }

    fn number(text: &[u8]) -> usize {
        let digits: String = text.iter().map(|b| char::from(*b)).take_while(char::is_ascii_digit).collect();
        digits.parse().unwrap()
    }

    fn content(object: &[u8]) -> Vec<u8> {
        let (data, mut out) = (after(object, "stream\n"), Vec::new());
        let data = &data[..number(after(object, "/Length "))];
        flate2::read::ZlibDecoder::new(data).read_to_end(&mut out).unwrap();
        out
    }

    /// Reads a packed file as the standard describes it.
    fn read(file: &[u8]) -> Vec<Option<Vec<u8>>> {
        let start = file.windows(10).rposition(|w| w == b"startxref\n").unwrap() + 10;
        let list = &file[number(&file[start..])..];
        let wide = number(after(list, "/W[1 "));
        let rows = content(list);
        assert_eq!(rows.len(), number(after(list, "/Size ")) * (wide + 3));
        let value = |bytes: &[u8]| bytes.iter().fold(0, |n, b| n << 8 | usize::from(*b));
        let at = |n: usize| {
            let row = &rows[n * (wide + 3)..][..wide + 3];
            (row[0], value(&row[1..=wide]), value(&row[wide + 1..]))
        };
        let object = |n: usize| match at(n) {
            (0, ..) => None,
            (1, at, 0) => {
                let end = file[at..].windows(7).position(|w| w == b"endobj\n").unwrap();
                body(n, &file[at..at + end + 7]).map(<[u8]>::to_vec)
            }
            (2, stream, i) => {
                let stream = &file[at(stream).1..];
                let (first, all) = (number(after(stream, "/First ")), content(stream));
                let index = String::from_utf8(all[..first].to_vec()).unwrap();
                let index: Vec<usize> = index.split_whitespace().map(|n| n.parse().unwrap()).collect();
                assert!(index.len() == 2 * number(after(stream, "/N ")) && index[2 * i] == n);
                let end = index.get(2 * i + 3).map_or(all.len(), |next| first + next);
                Some(all[first + index[2 * i + 1]..end].trim_ascii_end().to_vec())
            }
            other => panic!("{n}: {other:?}"),
        };
        (0..rows.len() / (wide + 3)).map(object).collect()
    }

    #[test]
    fn a_packed_file_holds_the_same_objects() {
        let file = unpacked(&sample(200)).unwrap();
        let contents = Contents::of(&file).unwrap();
        let small = pack(file.clone());
        assert!(small.len() * 2 < file.len(), "{} of {}", small.len(), file.len());
        let read = read(&small);
        let objects = contents.each(&file).unwrap();
        assert!(objects.len() > 3 * TOGETHER, "{}", objects.len());
        for (n, object) in &objects {
            assert_eq!(read[*n].as_deref(), body(*n, object), "object {n}");
        }
        let left = read.iter().take(contents.objects.len()).filter(|o| o.is_some()).count();
        assert_eq!(left, objects.len());
        assert!(small.starts_with(b"%PDF-1.7\n") && small.ends_with(b"\n%%EOF"));
    }

    #[test]
    fn what_is_not_understood_stays_as_it_is() {
        let file = unpacked(&sample(1)).unwrap();
        for part in [&file[..file.len() - 1], &file[..file.len() / 2], b"%PDF-1.7", b""] {
            assert_eq!(pack(part.to_vec()), part);
        }
        // A list that does not fit what is there.
        let wrong = String::from_utf8_lossy(&file).replace(" 00000 n", " 00001 n").into_bytes();
        assert_eq!(pack(wrong.clone()), wrong);
        let once = pack(file);
        assert_eq!(pack(once.clone()), once);
    }
}
