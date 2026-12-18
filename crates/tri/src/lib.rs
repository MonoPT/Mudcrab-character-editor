//! Bounded, little-endian Skyrim TRI readers. Names and coordinates stay in file space.
#![forbid(unsafe_code)]

use std::fmt;
mod reader;
use reader::Reader;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub input_bytes: usize,
    pub storage_bytes: usize,
    pub entries: usize,
    pub name_bytes: usize,
    pub allow_zero_magic: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            input_bytes: 128 << 20,
            storage_bytes: 256 << 20,
            entries: 16_000_000,
            name_bytes: 4096,
            allow_zero_magic: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Error {
    pub offset: usize,
    pub section: &'static str,
    pub reason: &'static str,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at byte {}: {}",
            self.section, self.offset, self.reason
        )
    }
}
impl std::error::Error for Error {}

#[derive(Debug)]
pub enum Tri {
    Head(Head),
    Body(Body),
}

#[derive(Debug)]
pub struct Head {
    pub flags: u32,
    pub reserved: [u32; 4],
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub uv_triangles: Vec<[u32; 3]>,
    /// Dense targets followed by sparse modifiers converted to relative offsets.
    pub morphs: Vec<Morph<3>>,
}

#[derive(Debug)]
pub struct Body {
    pub positions: Vec<Shape<3>>,
    pub uvs: Vec<Shape<2>>,
}

#[derive(Debug)]
pub struct Shape<const N: usize> {
    pub name: Vec<u8>,
    pub morphs: Vec<Morph<N>>,
}

#[derive(Debug)]
pub struct Morph<const N: usize> {
    pub name: Vec<u8>,
    pub offsets: Offsets<N>,
}

#[derive(Debug)]
pub enum Offsets<const N: usize> {
    Dense(Vec<[f32; N]>),
    Sparse(Vec<(u32, [f32; N])>),
}

/// Decode exactly one file. Optional body UV tables must be complete.
pub fn decode(bytes: &[u8], limits: Limits) -> Result<Tri, Error> {
    let mut r = Reader::new(bytes, limits)?;
    let tri = match r.take(4)? {
        b"FRTR" if r.take(4)? == b"I003" => Tri::Head(r.head()?),
        magic if magic == b"PIRT" || (magic == b"\0IRT" && limits.allow_zero_magic) => {
            r.section = "body positions";
            let positions = r.table()?;
            r.section = "body UVs";
            let uvs = if r.done() { Vec::new() } else { r.table()? };
            Tri::Body(Body { positions, uvs })
        }
        _ => return Err(r.error("unsupported signature or version")),
    };
    if !r.done() {
        return Err(r.error("trailing bytes"));
    }
    Ok(tri)
}
