//! Texture dictionaries (`.ytd`, also embedded in models): names, sizes and
//! formats of the textures, not their pixels.
//!
//! Layout, found from known texture names and sizes in real files (system
//! page):
//!
//! - dictionary: `+0x20` name hashes (u32 array), `+0x28` hash count (u16),
//!   `+0x30` texture pointers (u64 array), `+0x38` texture count (u16)
//! - texture: `+0x28` name pointer (C string), `+0x50` width (u16), `+0x52`
//!   height, `+0x54` depth, `+0x56` row stride, `+0x58` format (u32: a FourCC
//!   such as `DXT5`, else a `D3DFORMAT` number), `+0x5D` mip levels (u8),
//!   `+0x70` pixel data pointer (graphics pages)

use crate::{Resource, SYSTEM_BASE};

/// More textures than this in one dictionary is damage.
const MAX_TEXTURES: usize = 4096;
const MAX_NAME: usize = 256;
/// Bytes one texture record takes, for the budget against the page size.
const RECORD: usize = 0x90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Format(pub u32);

impl Format {
    /// `DXT5`, `A8R8G8B8`, ...: the names `D3DFORMAT` uses without `D3DFMT_`.
    pub fn name(self) -> String {
        let b = self.0.to_le_bytes();
        if b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b' ') {
            return String::from_utf8_lossy(&b).trim_end().to_string();
        }
        match self.0 {
            20 => "R8G8B8",
            21 => "A8R8G8B8",
            22 => "X8R8G8B8",
            23 => "R5G6B5",
            24 => "X1R5G5B5",
            25 => "A1R5G5B5",
            26 => "A4R4G4B4",
            28 => "A8",
            31 => "A2B10G10R10",
            32 => "A8B8G8R8",
            33 => "X8B8G8R8",
            34 => "G16R16",
            35 => "A2R10G10B10",
            36 => "A16B16G16R16",
            50 => "L8",
            51 => "A8L8",
            81 => "L16",
            111 => "R16F",
            112 => "G16R16F",
            113 => "A16B16G16R16F",
            114 => "R32F",
            115 => "G32R32F",
            116 => "A32B32G32R32F",
            n => return format!("format {n}"),
        }
        .to_string()
    }

    /// Bits per pixel of the stored data (block formats averaged), when known.
    pub fn bits(self) -> Option<u32> {
        Some(match self.0 {
            0x3154_5844 /* DXT1 */ | 0x3149_5441 /* ATI1 */ => 4,
            0x3354_5844 | 0x3554_5844 | 0x3249_5441 | 0x2037_4342 /* DXT3 DXT5 ATI2 BC7 */ => 8,
            28 | 50 => 8,
            23..=26 | 51 | 81 | 111 => 16,
            20 => 24,
            21 | 22 | 31..=35 | 112 | 114 => 32,
            36 | 113 | 115 => 64,
            116 => 128,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Texture {
    pub name: Option<String>,
    pub width: u16,
    pub height: u16,
    pub levels: u8,
    pub format: Format,
    /// Pointer to the pixels, every mip level one after the other.
    pub data: u64,
}

impl Texture {
    /// Bytes of the pixel data with every mip level, when the format is known.
    pub fn bytes(&self) -> Option<u64> {
        (0..self.levels.max(1)).map(|l| self.mip_bytes(l)).sum()
    }
}

fn texture(r: &Resource, at: u64) -> Option<Texture> {
    let name_ptr = r.u64(at + 0x28)?;
    let name = if name_ptr == 0 { None } else { r.c_str(name_ptr, MAX_NAME).map(std::borrow::Cow::into_owned) };
    Some(Texture {
        name,
        width: r.u16(at + 0x50)?,
        height: r.u16(at + 0x52)?,
        levels: *r.bytes(at + 0x5D, 1)?.first()?,
        format: Format(r.u32(at + 0x58)?),
        data: r.u64(at + 0x70)?,
    })
}

impl Texture {
    /// Bytes of mip level `level` alone, when the format is known.
    pub fn mip_bytes(&self, level: u8) -> Option<u64> {
        let bits = u64::from(self.format.bits()?);
        let w = (u64::from(self.width) >> level).max(1);
        let h = (u64::from(self.height) >> level).max(1);
        Some(if self.format.0 > 0xff { w.div_ceil(4) * h.div_ceil(4) * bits * 2 } else { w * h * bits / 8 })
    }

    /// Mip level `level`: its width, height and bytes in the stored format.
    pub fn mip<'a>(&self, r: &'a Resource, level: u8) -> Option<(u16, u16, &'a [u8])> {
        if level >= self.levels.max(1) {
            return None;
        }
        let offset: u64 = (0..level).map(|l| self.mip_bytes(l)).sum::<Option<u64>>()?;
        let len = usize::try_from(self.mip_bytes(level)?).ok()?;
        let bytes = r.bytes(self.data.checked_add(offset)?, len)?;
        Some(((self.width >> level).max(1), (self.height >> level).max(1), bytes))
    }
}

/// The textures of the dictionary at `at` (`SYSTEM_BASE` for a `.ytd`), or
/// `None` when it is not readable.
pub fn textures_at(r: &Resource, at: u64) -> Option<Vec<Texture>> {
    let list = r.u64(at + 0x30)?;
    let count = usize::from(r.u16(at + 0x38)?);
    if count > MAX_TEXTURES || count.checked_mul(RECORD)? > r.system.len() {
        return None;
    }
    (0..count as u64).map(|i| texture(r, r.u64(list + i * 8)?)).collect()
}

/// The textures of a `.ytd`.
pub fn textures(r: &Resource) -> Option<Vec<Texture>> {
    textures_at(r, SYSTEM_BASE)
}
