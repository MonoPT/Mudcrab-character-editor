use super::{Error, Head, Limits, Morph, Offsets, Shape};

type Result<T> = std::result::Result<T, Error>;

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    cursor: usize,
    budget: Limits,
    pub section: &'static str,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], budget: Limits) -> Result<Self> {
        let reader = Self {
            bytes,
            cursor: 0,
            budget,
            section: "header",
        };
        if bytes.len() > budget.input_bytes {
            return Err(reader.error("input limit"));
        }
        Ok(reader)
    }

    pub fn error(&self, reason: &'static str) -> Error {
        Error {
            offset: self.cursor,
            section: self.section,
            reason,
        }
    }

    pub fn done(&self) -> bool {
        self.cursor == self.bytes.len()
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .cursor
            .checked_add(n)
            .ok_or_else(|| self.error("span overflow"))?;
        let data = self
            .bytes
            .get(self.cursor..end)
            .ok_or_else(|| self.error("truncated"))?;
        self.cursor = end;
        Ok(data)
    }

    // Charge nested vectors, names and temporary arrays before any reservation.
    fn reserve<T>(&mut self, count: usize, min_wire_size: usize) -> Result<Vec<T>> {
        if count > (self.bytes.len() - self.cursor) / min_wire_size {
            return Err(self.error("truncated records"));
        }
        let bytes = count
            .checked_mul(size_of::<T>())
            .ok_or_else(|| self.error("storage overflow"))?;
        if bytes > self.budget.storage_bytes || count > self.budget.entries {
            return Err(self.error("decode budget exceeded"));
        }
        self.budget.storage_bytes -= bytes;
        self.budget.entries -= count;
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|_| self.error("allocation failed"))?;
        Ok(values)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?
            .try_into()
            .map_err(|_| self.error("invalid width"))
    }

    fn word(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn short(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    fn finite(&self, value: f32) -> Result<f32> {
        value
            .is_finite()
            .then_some(value)
            .ok_or_else(|| self.error("nonfinite value"))
    }

    fn float(&mut self) -> Result<f32> {
        let value = f32::from_le_bytes(self.array()?);
        self.finite(value)
    }

    fn name(&mut self, terminated: bool) -> Result<Vec<u8>> {
        let length = if terminated {
            self.word()? as usize
        } else {
            self.array::<1>()?[0] as usize
        };
        if length <= usize::from(terminated) || length > self.budget.name_bytes {
            return Err(self.error("invalid name length"));
        }
        let mut name = self.reserve(length, 1)?;
        let bytes = self.take(length)?;
        let raw = if terminated {
            bytes
                .strip_suffix(&[0])
                .ok_or_else(|| self.error("missing terminator"))?
        } else {
            bytes
        };
        if raw.contains(&0) {
            return Err(self.error("embedded NUL"));
        }
        name.extend_from_slice(raw);
        Ok(name)
    }

    fn delta<const N: usize>(&mut self, scale: f32) -> Result<[f32; N]> {
        let mut delta = [0.; N];
        for component in &mut delta {
            let signed = i16::from_le_bytes(self.array()?);
            *component = self.finite(f32::from(signed) * scale)?;
        }
        Ok(delta)
    }

    fn points<const N: usize>(&mut self, count: usize) -> Result<Vec<[f32; N]>> {
        let mut points = self.reserve(count, N * 4)?;
        for _ in 0..count {
            let mut point = [0.; N];
            for component in &mut point {
                *component = self.float()?;
            }
            points.push(point);
        }
        Ok(points)
    }

    fn triangles(&mut self, count: usize, bound: usize) -> Result<Vec<[u32; 3]>> {
        let mut faces = self.reserve(count, 12)?;
        for _ in 0..count {
            let indices = [self.word()?, self.word()?, self.word()?];
            if indices.iter().any(|&i| i as usize >= bound) {
                return Err(self.error("index out of range"));
            }
            faces.push(indices);
        }
        Ok(faces)
    }

    fn unique<const N: usize>(&mut self, values: &[(u32, [f32; N])]) -> Result<()> {
        // Check a separate copy to preserve source order.
        let mut ids = Vec::new();
        let bytes = size_of::<u32>() * values.len();
        if bytes > self.budget.storage_bytes {
            return Err(self.error("scratch limit"));
        }
        ids.try_reserve_exact(values.len())
            .map_err(|_| self.error("allocation failed"))?;
        ids.extend(values.iter().map(|v| v.0));
        ids.sort_unstable();
        if ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(self.error("duplicate sparse index"));
        }
        Ok(())
    }

    pub fn table<const N: usize>(&mut self) -> Result<Vec<Shape<N>>> {
        let count = self.short()? as usize;
        let mut shapes = self.reserve(count, 4)?;
        for _ in 0..count {
            let name = self.name(false)?;
            let targets = self.short()? as usize;
            let mut morphs = self.reserve(targets, 8)?;
            for _ in 0..targets {
                let name = self.name(false)?;
                let scale = self.float()?;
                let count = self.short()? as usize;
                let mut entries = self.reserve(count, 2 + 2 * N)?;
                for _ in 0..count {
                    entries.push((u32::from(self.short()?), self.delta(scale)?));
                }
                self.unique(&entries)?;
                morphs.push(Morph {
                    name,
                    offsets: Offsets::Sparse(entries),
                });
            }
            shapes.push(Shape { name, morphs });
        }
        Ok(shapes)
    }

    pub fn head(&mut self) -> Result<Head> {
        let vertices = self.word()? as usize;
        let faces = self.word()? as usize;
        if [self.word()?, self.word()?, self.word()?] != [0; 3] {
            return Err(self.error("unsupported quads or unknown sections"));
        }
        let uv_count = self.word()? as usize;
        if faces > 0 && uv_count == 0 {
            return Err(self.error("unsupported faces without UVs"));
        }
        let flags = self.word()?;
        let dense = self.word()? as usize;
        let modifiers = self.word()? as usize;
        let extra = self.word()? as usize;
        let reserved = [self.word()?, self.word()?, self.word()?, self.word()?];
        self.section = "basis";
        let positions = self.points(vertices)?;
        let additional = self.points::<3>(extra)?;
        self.section = "triangles";
        let triangles = self.triangles(faces, vertices)?;
        self.section = "UVs";
        let uvs = self.points(uv_count)?;
        let uv_triangles = self.triangles(faces, uv_count)?;
        self.section = "dense morphs";
        let count = dense
            .checked_add(modifiers)
            .ok_or_else(|| self.error("count overflow"))?;
        let mut morphs = self.reserve(count, 10)?;
        for _ in 0..dense {
            let name = self.name(true)?;
            let scale = self.float()?;
            let mut offsets = self.reserve(vertices, 6)?;
            for _ in 0..vertices {
                offsets.push(self.delta(scale)?);
            }
            morphs.push(Morph {
                name,
                offsets: Offsets::Dense(offsets),
            });
        }
        self.section = "modifiers";
        let mut pool = additional.into_iter();
        for _ in 0..modifiers {
            let name = self.name(true)?;
            let count = self.word()? as usize;
            if count > pool.len() {
                return Err(self.error("missing modifier points"));
            }
            let mut entries = self.reserve(count, 4)?;
            for point in pool.by_ref().take(count) {
                let index = self.word()?;
                let base = positions
                    .get(index as usize)
                    .ok_or_else(|| self.error("bad modifier index"))?;
                let mut delta = [0.; 3];
                for axis in 0..3 {
                    delta[axis] = self.finite(point[axis] - base[axis])?;
                }
                entries.push((index, delta));
            }
            self.unique(&entries)?;
            morphs.push(Morph {
                name,
                offsets: Offsets::Sparse(entries),
            });
        }
        if pool.len() != 0 {
            return Err(self.error("unused modifier points"));
        }
        Ok(Head {
            flags,
            reserved,
            positions,
            triangles,
            uvs,
            uv_triangles,
            morphs,
        })
    }
}
