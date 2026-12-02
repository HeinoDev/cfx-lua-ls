//! Drawables (`.ydr`, one per `.ydd` entry, the body of a `.yft`): LODs with
//! their geometry counts, shaders and embedded textures. No vertex data is read.
//!
//! Layout, found from known vertex and index counts and texture names in real
//! files (system page):
//!
//! - drawable: `+0x10` shader group, `+0x50` / `+0x58` / `+0x60` / `+0x68` the
//!   high / medium / low / very low model lists, `+0xA8` name (C string, `.ydr`
//!   only)
//! - list: `+0` pointer array, `+8` count (u16)
//! - model: `+0x08` geometry pointer array, `+0x10` count (u16)
//! - geometry: `+0x18` vertex buffer, `+0x58` index count (u32), `+0x5C`
//!   triangle count (u32), `+0x60` vertex count (u16)
//! - vertex buffer: `+0x18` vertex count (u32; the geometry's u16 wraps)
//! - shader group: `+0x08` texture dictionary (see [`crate::ytd`]), `+0x10`
//!   shader pointer array, `+0x18` count (u16)
//! - fragment (`.yft`): `+0x30` its drawable
//! - drawable dictionary (`.ydd`): `+0x20` name hashes, `+0x28` count (u16),
//!   `+0x30` drawable pointers, `+0x38` count (u16)

use crate::ytd::{self, Texture};
use crate::{Resource, SYSTEM_BASE};

const MAX_LIST: usize = 4096;
const MAX_NAME: usize = 256;

/// One level of detail: what the game draws at one distance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lod {
    pub models: u32,
    pub geometries: u32,
    pub vertices: u64,
    pub indices: u64,
    pub triangles: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Drawable {
    pub name: Option<String>,
    /// High, medium, low and very low; `None` where the file has no list.
    pub lods: [Option<Lod>; 4],
    pub shaders: u32,
    pub textures: Vec<Texture>,
}

pub const LOD_NAMES: [&str; 4] = ["high", "medium", "low", "very low"];

/// Reads a pointer list (`+0` array, `+8` u16 count), charging the budget.
fn list(r: &Resource, at: u64, budget: &mut usize) -> Option<Vec<u64>> {
    let array = r.u64(at)?;
    let count = usize::from(r.u16(at + 8)?);
    if count > MAX_LIST {
        return None;
    }
    *budget = budget.checked_sub(count * 8 + 0x10)?;
    (0..count as u64).map(|i| r.u64(array + i * 8)).collect()
}

fn lod(r: &Resource, at: u64, budget: &mut usize) -> Option<Lod> {
    let mut out = Lod::default();
    for model in list(r, at, budget)? {
        out.models += 1;
        for g in list(r, model + 0x08, budget)? {
            *budget = budget.checked_sub(0x98)?;
            out.geometries += 1;
            let vb = r.u64(g + 0x18)?;
            let vertices = r.u32(vb + 0x18).map_or_else(|| r.u16(g + 0x60).map(u32::from), Some)?;
            out.vertices += u64::from(vertices);
            out.indices += u64::from(r.u32(g + 0x58)?);
            out.triangles += u64::from(r.u32(g + 0x5C)?);
        }
    }
    Some(out)
}

/// The drawable at `at` (`SYSTEM_BASE` for a `.ydr`).
pub fn drawable_at(r: &Resource, at: u64) -> Option<Drawable> {
    drawable_in(r, at, &mut r.system.len())
}

/// Every list entry, model, geometry, texture and name takes bytes of the
/// pages, charged to one budget per file: shared or looping pointers in a
/// damaged file run out of it instead of multiplying the work.
fn drawable_in(r: &Resource, at: u64, budget: &mut usize) -> Option<Drawable> {
    *budget = budget.checked_sub(0xB0)?;
    let mut d = Drawable::default();
    for (i, slot) in d.lods.iter_mut().enumerate() {
        let ptr = r.u64(at + 0x50 + 8 * i as u64)?;
        if ptr != 0 {
            *slot = Some(lod(r, ptr, budget)?);
        }
    }
    let name = r.u64(at + 0xA8)?;
    if name != 0 {
        d.name = r.c_str(name, MAX_NAME).map(std::borrow::Cow::into_owned);
    }
    let group = r.u64(at + 0x10)?;
    if group != 0 {
        d.shaders = u32::from(r.u16(group + 0x18)?);
        let dict = r.u64(group + 0x08)?;
        if dict != 0 {
            d.textures = ytd::textures_at(r, dict)?;
            let names: usize = d.textures.iter().map(|t| t.name.as_ref().map_or(0, String::len)).sum();
            *budget = budget.checked_sub(d.textures.len() * 0x90 + names)?;
        }
    }
    Some(d)
}

/// The drawable of a `.ydr`.
pub fn ydr(r: &Resource) -> Option<Drawable> {
    drawable_at(r, SYSTEM_BASE)
}

/// The drawables of a `.ydd` with the hash of each name.
pub fn ydd(r: &Resource) -> Option<Vec<(u32, Drawable)>> {
    let hashes = r.u64(SYSTEM_BASE + 0x20)?;
    let list = r.u64(SYSTEM_BASE + 0x30)?;
    let count = usize::from(r.u16(SYSTEM_BASE + 0x38)?);
    if count > MAX_LIST || usize::from(r.u16(SYSTEM_BASE + 0x28)?) != count {
        return None;
    }
    let mut budget = r.system.len();
    (0..count as u64).map(|i| Some((r.u32(hashes + i * 4)?, drawable_in(r, r.u64(list + i * 8)?, &mut budget)?))).collect()
}

/// The drawable of a `.yft` (the whole body; broken-off parts are not read).
pub fn yft(r: &Resource) -> Option<Drawable> {
    drawable_at(r, r.u64(SYSTEM_BASE + 0x30)?)
}

/// The positions and triangles of one LOD, every model and geometry joined.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    /// x, y, z per vertex.
    pub positions: Vec<f32>,
    /// Three per triangle, into `positions / 3`.
    pub indices: Vec<u32>,
    /// Geometries left out: positions that are not three floats first in the
    /// vertex, primitives that are not triangle lists, indices past the
    /// vertices, or data outside the pages.
    pub skipped: u32,
}

/// The bounding box the file stores (`+0x30` min, `+0x40` max).
pub fn bounds_at(r: &Resource, at: u64) -> Option<([f32; 3], [f32; 3])> {
    let v = |p: u64| Some([r.f32(p)?, r.f32(p + 4)?, r.f32(p + 8)?]);
    Some((v(at + 0x30)?, v(at + 0x40)?))
}

/// The mesh of LOD `lod` (0 high .. 3 very low) of the drawable at `at`.
///
/// Geometry (beyond the counts above): `+0x38` index buffer (`+0x08` count,
/// `+0x10` u16 data), `+0x62` primitive type (3 = triangle list); vertex
/// buffer `+0x08` stride (u16), `+0x20` data (`+0x10` holds it too in most
/// files, null in some), `+0x30` declaration (`+0` flags,
/// bit 0 = position; `+8` one type nibble per element, 6 = three floats).
pub fn mesh_at(r: &Resource, at: u64, lod: usize) -> Option<Mesh> {
    let list_ptr = r.u64(at + 0x50 + 8 * lod.min(3) as u64)?;
    let mut out = Mesh::default();
    if list_ptr == 0 {
        return Some(out);
    }
    // Every byte copied must exist in the pages once: shared buffers in a
    // damaged file run out of budget instead of multiplying.
    let mut budget = r.system.len() + r.graphics.len();
    for model in list(r, list_ptr, &mut budget)? {
        for g in list(r, model + 0x08, &mut budget)? {
            if geometry(r, g, &mut out, &mut budget).is_none() {
                out.skipped += 1;
            }
        }
    }
    Some(out)
}

fn geometry(r: &Resource, g: u64, out: &mut Mesh, budget: &mut usize) -> Option<()> {
    if r.u16(g + 0x62)? != 3 {
        return None;
    }
    let vb = r.u64(g + 0x18)?;
    let stride = usize::from(r.u16(vb + 0x08)?);
    let count = r.u32(vb + 0x18)? as usize;
    let decl = r.u64(vb + 0x30)?;
    if r.u32(decl)? & 1 == 0 || r.u64(decl + 8)? & 0xf != 6 || stride < 12 {
        return None;
    }
    let data = r.bytes(r.u64(vb + 0x20)?, count.checked_mul(stride)?)?;
    let ib = r.u64(g + 0x38)?;
    let n = r.u32(ib + 0x08)? as usize;
    let idx = r.bytes(r.u64(ib + 0x10)?, n.checked_mul(2)?)?;
    *budget = budget.checked_sub(count * 12 + n * 2)?;
    let base = u32::try_from(out.positions.len() / 3).ok()?;
    let mut indices = Vec::with_capacity(n - n % 3);
    for c in idx.as_chunks::<2>().0.iter().take(n - n % 3) {
        let i = u32::from(u16::from_le_bytes(*c));
        if i as usize >= count {
            return None;
        }
        indices.push(base + i);
    }
    for v in data.chunks_exact(stride) {
        for k in 0..3 {
            out.positions.push(f32::from_le_bytes([v[4 * k], v[4 * k + 1], v[4 * k + 2], v[4 * k + 3]]));
        }
    }
    out.indices.extend(indices);
    Some(())
}
