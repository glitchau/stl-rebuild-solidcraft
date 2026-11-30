//! Reading STL files, binary and ASCII. Input is hostile: every size is checked and nothing panics.

use crate::geom::V3;

/// The most triangles a file may hold. 2 million triangles is about 100 MB of binary STL, well past
/// what the plugin's memory allows anyway; the check keeps a lying header from asking for more.
pub const MAX_TRIANGLES: usize = 2_000_000;

#[derive(Debug, Clone, PartialEq)]
pub enum StlError {
    Empty,
    Truncated { expected: usize, found: usize },
    TooManyTriangles(usize),
    NotFinite { triangle: usize },
    Ascii { line: usize, reason: String },
}

impl std::fmt::Display for StlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StlError::Empty => write!(f, "the file holds no triangles"),
            StlError::Truncated { expected, found } => {
                write!(f, "the file is cut short: its header says {expected} bytes, it has {found}")
            }
            StlError::TooManyTriangles(n) => {
                write!(f, "the file has {n} triangles, more than the {MAX_TRIANGLES} this plugin reads")
            }
            StlError::NotFinite { triangle } => {
                write!(f, "triangle {triangle} has a coordinate that is not a finite number")
            }
            StlError::Ascii { line, reason } => write!(f, "ASCII STL line {line}: {reason}"),
        }
    }
}

/// A triangle soup: three corners per triangle, in file order. Facet normals are ignored (many
/// exporters write zeros); orientation comes from the corner order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Soup {
    pub triangles: Vec<[V3; 3]>,
    /// True when the file was ASCII.
    pub ascii: bool,
}

/// Read binary or ASCII STL. A file starting `solid` is still read as binary when its size matches
/// the binary layout exactly, since some exporters write `solid` into a binary header.
pub fn parse(bytes: &[u8]) -> Result<Soup, StlError> {
    if bytes.is_empty() {
        return Err(StlError::Empty);
    }
    let binary_size = binary_count(bytes).map(|n| 84 + 50 * n);
    let looks_ascii = bytes
        .iter()
        .skip_while(|b| b.is_ascii_whitespace())
        .take(5)
        .copied()
        .collect::<Vec<u8>>()
        .eq_ignore_ascii_case(b"solid");
    if looks_ascii && binary_size != Some(bytes.len()) {
        return parse_ascii(bytes);
    }
    parse_binary(bytes)
}

fn binary_count(bytes: &[u8]) -> Option<usize> {
    let raw: [u8; 4] = bytes.get(80..84)?.try_into().ok()?;
    usize::try_from(u32::from_le_bytes(raw)).ok()
}

fn parse_binary(bytes: &[u8]) -> Result<Soup, StlError> {
    let count = binary_count(bytes).ok_or(StlError::Truncated { expected: 84, found: bytes.len() })?;
    if count > MAX_TRIANGLES {
        return Err(StlError::TooManyTriangles(count));
    }
    let expected = 84 + 50 * count;
    let body = bytes
        .get(84..expected)
        .ok_or(StlError::Truncated { expected, found: bytes.len() })?;
    let mut triangles = Vec::with_capacity(count);
    for (i, rec) in body.as_chunks::<50>().0.iter().enumerate() {
        let mut tri = [[0.0; 3]; 3];
        for (c, corner) in tri.iter_mut().enumerate() {
            for (k, value) in corner.iter_mut().enumerate() {
                let at = 12 + 12 * c + 4 * k;
                let raw: [u8; 4] = rec
                    .get(at..at + 4)
                    .and_then(|s| s.try_into().ok())
                    .ok_or(StlError::Truncated { expected, found: bytes.len() })?;
                let v = f64::from(f32::from_le_bytes(raw));
                if !v.is_finite() {
                    return Err(StlError::NotFinite { triangle: i });
                }
                *value = v;
            }
        }
        triangles.push(tri);
    }
    if triangles.is_empty() {
        return Err(StlError::Empty);
    }
    Ok(Soup { triangles, ascii: false })
}

fn parse_ascii(bytes: &[u8]) -> Result<Soup, StlError> {
    let text = String::from_utf8_lossy(bytes);
    let mut triangles = Vec::new();
    let mut corners: Vec<V3> = Vec::with_capacity(3);
    for (n, line) in text.lines().enumerate() {
        let mut words = line.split_ascii_whitespace();
        let Some(word) = words.next() else { continue };
        if word.eq_ignore_ascii_case("vertex") {
            let mut p = [0.0; 3];
            for value in &mut p {
                let w = words
                    .next()
                    .ok_or_else(|| StlError::Ascii { line: n + 1, reason: "a vertex needs three numbers".into() })?;
                *value = w
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| StlError::Ascii { line: n + 1, reason: format!("`{w}` is not a finite number") })?;
            }
            corners.push(p);
        } else if word.eq_ignore_ascii_case("endloop") {
            let tri: [V3; 3] = std::mem::take(&mut corners)
                .try_into()
                .map_err(|c: Vec<V3>| StlError::Ascii {
                    line: n + 1,
                    reason: format!("a facet has {} vertices, not 3", c.len()),
                })?;
            if triangles.len() >= MAX_TRIANGLES {
                return Err(StlError::TooManyTriangles(triangles.len() + 1));
            }
            triangles.push(tri);
        }
    }
    if triangles.is_empty() {
        return Err(StlError::Empty);
    }
    Ok(Soup { triangles, ascii: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binary(tris: &[[V3; 3]]) -> Vec<u8> {
        let mut out = vec![0u8; 80];
        out.extend_from_slice(&(tris.len() as u32).to_le_bytes());
        for t in tris {
            out.extend_from_slice(&[0u8; 12]);
            for c in t {
                for v in c {
                    out.extend_from_slice(&(*v as f32).to_le_bytes());
                }
            }
            out.extend_from_slice(&[0u8; 2]);
        }
        out
    }

    const TRI: [V3; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

    #[test]
    fn binary_round_trip() {
        let soup = parse(&binary(&[TRI, TRI])).unwrap();
        assert_eq!(soup.triangles, vec![TRI, TRI]);
        assert!(!soup.ascii);
    }

    #[test]
    fn binary_with_solid_header_is_binary() {
        let mut b = binary(&[TRI]);
        b[..5].copy_from_slice(b"solid");
        assert!(!parse(&b).unwrap().ascii);
    }

    #[test]
    fn ascii_reads() {
        let text = "solid x\n facet normal 0 0 1\n  outer loop\n   vertex 0 0 0\n   vertex 1 0 0\n   vertex 0 1 0\n  endloop\n endfacet\nendsolid x\n";
        let soup = parse(text.as_bytes()).unwrap();
        assert_eq!(soup.triangles, vec![TRI]);
        assert!(soup.ascii);
    }

    #[test]
    fn hostile_inputs_are_errors_not_panics() {
        assert_eq!(parse(b""), Err(StlError::Empty));
        assert!(matches!(parse(&[0u8; 10]), Err(StlError::Truncated { .. })));
        let mut lying = binary(&[TRI]);
        lying[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(parse(&lying), Err(StlError::TooManyTriangles(_))));
        let mut short = binary(&[TRI, TRI]);
        short.truncate(120);
        assert!(matches!(parse(&short), Err(StlError::Truncated { .. })));
        let mut nan = binary(&[TRI]);
        nan[84 + 12..84 + 16].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(parse(&nan), Err(StlError::NotFinite { triangle: 0 }));
        assert!(parse(b"solid x\nvertex 1 2\nendloop\n").is_err());
        assert!(parse(b"solid x\nvertex 1 2 3\nendloop\n").is_err());
        assert!(parse(b"solid x\nvertex 1 2 inf\n").is_err());
        assert_eq!(parse(b"solid empty\nendsolid empty\n"), Err(StlError::Empty));
        assert_eq!(parse(&binary(&[])), Err(StlError::Empty));
    }

    #[test]
    fn random_bytes_never_panic() {
        // A small xorshift so the test needs no dependency.
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        for len in [1usize, 5, 83, 84, 85, 133, 134, 135, 400, 4096] {
            for _ in 0..50 {
                let bytes: Vec<u8> = (0..len)
                    .map(|_| {
                        s ^= s << 13;
                        s ^= s >> 7;
                        s ^= s << 17;
                        s as u8
                    })
                    .collect();
                let _ = parse(&bytes);
                let mut text = b"solid ".to_vec();
                let alphabet = b"vertex 0123456789.e-+\n endloop";
                text.extend(bytes.iter().map(|b| alphabet[usize::from(*b) % alphabet.len()]));
                let _ = parse(&text);
            }
        }
    }
}
