//! GTA V stream files (`ydr`, `yft`, `ytd`, `ycd`, ...): what a file is and, for a
//! RAGE resource (`RSC7`), its two decompressed page blocks.
//!
//! Written from the files themselves and public format descriptions, not from
//! another tool's source (see the repository's `CLAUDE.md`). Every read is bounds
//! checked: a file that is encrypted, damaged or of an unknown layout comes back as
//! a [`Skip`] with the reason, never as a panic.

pub mod anim;
pub mod drawable;
pub mod game;
pub mod ycd;
pub mod ytd;

use std::fmt;
use std::path::Path;

/// The stream file types the readers know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetType {
    Ydr,
    Yft,
    Ydd,
    Ytd,
    Ycd,
    Ybn,
    Ymap,
    Ytyp,
}

impl AssetType {
    /// The type of a file name, from its extension (any case).
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "ydr" => Self::Ydr,
            "yft" => Self::Yft,
            "ydd" => Self::Ydd,
            "ytd" => Self::Ytd,
            "ycd" => Self::Ycd,
            "ybn" => Self::Ybn,
            "ymap" => Self::Ymap,
            "ytyp" => Self::Ytyp,
            _ => return None,
        })
    }

    /// The resource version GTA V (Legacy) files of this type carry. Every
    /// `RSC7` file of corpora A-E has exactly this one (56,630 files).
    pub fn version(self) -> u32 {
        match self {
            Self::Ydr | Self::Ydd => 165,
            Self::Yft => 162,
            Self::Ytd => 13,
            Self::Ycd => 46,
            Self::Ybn => 43,
            Self::Ymap | Self::Ytyp => 2,
        }
    }
}

/// What a file is, from its first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// FiveM Asset Escrow: encrypted, starts with `FXAP`.
    Escrow,
    /// A RAGE resource (`RSC7`).
    Resource(Header),
    /// An XML file (CodeWalker / OpenFormats export), possibly with a BOM.
    Xml,
    Empty,
    /// None of the above; the first bytes (zero padded).
    Unknown([u8; 4]),
}

/// The 16-byte `RSC7` header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub version: u32,
    pub system_flags: u32,
    pub graphics_flags: u32,
}

impl Header {
    pub const LEN: usize = 16;

    /// Bytes of the system (CPU) pages.
    pub fn system_size(&self) -> u64 {
        page_size(self.system_flags)
    }

    /// Bytes of the graphics (GPU) pages.
    pub fn graphics_size(&self) -> u64 {
        page_size(self.graphics_flags)
    }
}

/// The size a page-flags word describes: a base page size (`0x200 << (flags & 0xf)`)
/// times the page counts packed in the other bits, each count weighted by its
/// page size (16 pages of the largest down to one of the smallest).
pub fn page_size(flags: u32) -> u64 {
    let field = |shift: u32, mask: u32| u64::from((flags >> shift) & mask);
    let units = field(27, 1)
        + (field(26, 1) << 1)
        + (field(25, 1) << 2)
        + (field(24, 1) << 3)
        + (field(17, 0x7f) << 4)
        + (field(11, 0x3f) << 5)
        + (field(7, 0xf) << 6)
        + (field(5, 0x3) << 7)
        + (field(4, 1) << 8);
    (0x200u64 << (flags & 0xf)) * units
}

/// What a file's first bytes say it is.
pub fn classify(bytes: &[u8]) -> Kind {
    if bytes.is_empty() {
        return Kind::Empty;
    }
    if bytes.starts_with(b"FXAP") {
        return Kind::Escrow;
    }
    if bytes.starts_with(b"RSC7") && bytes.len() >= Header::LEN {
        let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        return Kind::Resource(Header { version: word(4), system_flags: word(8), graphics_flags: word(12) });
    }
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    if text.trim_ascii_start().starts_with(b"<") {
        return Kind::Xml;
    }
    let mut head = [0u8; 4];
    let n = bytes.len().min(4);
    head[..n].copy_from_slice(&bytes[..n]);
    Kind::Unknown(head)
}

/// Why a file was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skip {
    Escrow,
    Empty,
    Xml,
    NotResource([u8; 4]),
    /// `RSC7` with a version this type does not have in GTA V Legacy (Enhanced /
    /// Gen9 layouts differ and are not read).
    Version { found: u32, expected: u32 },
    /// The pages declare more than [`MAX_PAGES`] bytes.
    TooLarge(u64),
    /// The compressed data ends before the pages it declares.
    Truncated { declared: u64, got: u64 },
    /// The compressed data is not valid deflate.
    Damaged,
}

impl fmt::Display for Skip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Escrow => f.write_str("encrypted (FiveM Asset Escrow)"),
            Self::Empty => f.write_str("empty file"),
            Self::Xml => f.write_str("XML export, not a game resource"),
            Self::NotResource(h) => write!(f, "not a game resource (starts with {h:02x?})"),
            Self::Version { found, expected } => write!(f, "resource version {found}, this type is {expected} in GTA V"),
            Self::TooLarge(n) => write!(f, "declares {n} bytes, over the {MAX_PAGES} byte limit"),
            Self::Truncated { declared, got } => write!(f, "damaged: {got} of {declared} bytes"),
            Self::Damaged => f.write_str("damaged: not valid compressed data"),
        }
    }
}

/// The most page bytes a file may declare before it is refused unread. The largest
/// file of corpora A-E declares about 8.3 MiB; the game itself streams far less.
pub const MAX_PAGES: u64 = 512 << 20;

/// A decompressed RAGE resource: its header and the two page blocks.
pub struct Resource {
    pub header: Header,
    pub system: Vec<u8>,
    pub graphics: Vec<u8>,
}

/// Virtual base of the system pages in resource pointers.
pub const SYSTEM_BASE: u64 = 0x5000_0000;
/// Virtual base of the graphics pages in resource pointers.
pub const GRAPHICS_BASE: u64 = 0x6000_0000;

/// Reads a file of type `ty`: checks what it is and the version its type has,
/// then inflates its pages.
pub fn open(bytes: &[u8], ty: AssetType) -> Result<Resource, Skip> {
    open_pages(bytes, ty, true)
}

/// [`open`] without the graphics pages (texture pixels, vertex data), which
/// are left empty: enough for names, sizes and counts, and stops inflating
/// once the system pages are out.
pub fn open_system(bytes: &[u8], ty: AssetType) -> Result<Resource, Skip> {
    open_pages(bytes, ty, false)
}

/// [`open_system`] reading a piece at a time: stops once the system pages are
/// out, so a 40 MB texture file costs a few KB of reading. `Err` only for a
/// read error; the inner result is what [`open_system`] says of the same bytes.
pub fn read_system(mut file: impl std::io::Read, ty: AssetType) -> std::io::Result<Result<Resource, Skip>> {
    use miniz_oxide::inflate::stream::{InflateState, inflate};
    use miniz_oxide::{DataFormat, MZError, MZFlush, MZStatus};
    let mut chunk = vec![0u8; 64 << 10];
    // The first piece: enough to say what the file is.
    let mut input = Vec::new();
    let mut eof = false;
    while input.len() < 512 && !eof {
        let n = file.read(&mut chunk)?;
        eof = n == 0;
        input.extend_from_slice(&chunk[..n]);
    }
    let header = match classify(&input) {
        Kind::Resource(h) => h,
        Kind::Escrow => return Ok(Err(Skip::Escrow)),
        Kind::Empty => return Ok(Err(Skip::Empty)),
        Kind::Xml => return Ok(Err(Skip::Xml)),
        Kind::Unknown(h) => return Ok(Err(Skip::NotResource(h))),
    };
    if header.version != ty.version() {
        return Ok(Err(Skip::Version { found: header.version, expected: ty.version() }));
    }
    let declared = header.system_size() + header.graphics_size();
    if declared > MAX_PAGES {
        return Ok(Err(Skip::TooLarge(declared)));
    }
    let mut system = vec![0u8; header.system_size() as usize];
    input.drain(..Header::LEN);
    let mut state = InflateState::new_boxed(DataFormat::Raw);
    let mut filled = 0;
    while filled < system.len() {
        let flush = if eof { MZFlush::Finish } else { MZFlush::None };
        let r = inflate(&mut state, &input, &mut system[filled..], flush);
        input.drain(..r.bytes_consumed);
        filled += r.bytes_written;
        match r.status {
            Ok(MZStatus::StreamEnd) => break,
            Ok(_) | Err(MZError::Buf) => {
                if r.bytes_consumed == 0 && r.bytes_written == 0 {
                    // No progress: more input, or the data ends here.
                    if eof {
                        break;
                    }
                    let n = file.read(&mut chunk)?;
                    eof = n == 0;
                    input.extend_from_slice(&chunk[..n]);
                }
            }
            Err(_) => return Ok(Err(Skip::Damaged)),
        }
    }
    if filled < system.len() {
        return Ok(Err(Skip::Truncated { declared, got: filled as u64 }));
    }
    Ok(Ok(Resource { header, system, graphics: Vec::new() }))
}

fn open_pages(bytes: &[u8], ty: AssetType, with_graphics: bool) -> Result<Resource, Skip> {
    let header = match classify(bytes) {
        Kind::Resource(h) => h,
        Kind::Escrow => return Err(Skip::Escrow),
        Kind::Empty => return Err(Skip::Empty),
        Kind::Xml => return Err(Skip::Xml),
        Kind::Unknown(h) => return Err(Skip::NotResource(h)),
    };
    if header.version != ty.version() {
        return Err(Skip::Version { found: header.version, expected: ty.version() });
    }
    let (system, graphics) = (header.system_size(), header.graphics_size());
    let declared = system + graphics;
    if declared > MAX_PAGES {
        return Err(Skip::TooLarge(declared));
    }
    // `declared` fits in usize: it is at most MAX_PAGES.
    let declared_len = if with_graphics { declared } else { system } as usize;
    use miniz_oxide::inflate::TINFLStatus::{FailedCannotMakeProgress, HasMoreOutput};
    let mut pages = match miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes[Header::LEN..], declared_len) {
        Ok(v) => v,
        // More data than the flags declare (some tools write it: 19 files of
        // corpora A-E; the game reads the declared pages only), or the data
        // ends early: what was inflated is checked against `declared` below.
        Err(e) if matches!(e.status, HasMoreOutput | FailedCannotMakeProgress) => e.output,
        Err(_) => return Err(Skip::Damaged),
    };
    if pages.len() < declared_len {
        return Err(Skip::Truncated { declared, got: pages.len() as u64 });
    }
    pages.truncate(declared_len);
    let graphics = if with_graphics { pages.split_off(system as usize) } else { Vec::new() };
    Ok(Resource { header, system: pages, graphics })
}

impl Resource {
    /// `len` bytes at a resource pointer (`0x5...` system, `0x6...` graphics), or
    /// `None` when the pointer is null, of another kind or out of its block.
    pub fn bytes(&self, ptr: u64, len: usize) -> Option<&[u8]> {
        let (block, base) = match ptr >> 28 {
            5 => (&self.system, SYSTEM_BASE),
            6 => (&self.graphics, GRAPHICS_BASE),
            _ => return None,
        };
        let start = usize::try_from(ptr - base).ok()?;
        block.get(start..start.checked_add(len)?)
    }

    pub fn u16(&self, ptr: u64) -> Option<u16> {
        self.bytes(ptr, 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn u32(&self, ptr: u64) -> Option<u32> {
        self.bytes(ptr, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn u64(&self, ptr: u64) -> Option<u64> {
        self.bytes(ptr, 8).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    pub fn f32(&self, ptr: u64) -> Option<f32> {
        self.u32(ptr).map(f32::from_bits)
    }

    /// A NUL-terminated string at `ptr`, at most `max` bytes long.
    /// A NUL-ended string of at most `max` bytes; bytes that are not UTF-8
    /// (some tools write Latin-1) become U+FFFD.
    pub fn c_str(&self, ptr: u64, max: usize) -> Option<std::borrow::Cow<'_, str>> {
        let (block, base) = match ptr >> 28 {
            5 => (&self.system, SYSTEM_BASE),
            6 => (&self.graphics, GRAPHICS_BASE),
            _ => return None,
        };
        let start = usize::try_from(ptr - base).ok()?;
        let rest = block.get(start..)?;
        let rest = &rest[..rest.len().min(max)];
        let end = rest.iter().position(|&b| b == 0)?;
        Some(String::from_utf8_lossy(&rest[..end]))
    }
}

/// Runs every reader that applies to a file of type `ty` and drops the result
/// (the damage gate calls it on broken copies).
pub fn readers(r: &Resource, ty: AssetType) {
    let pixels = |list: &[ytd::Texture]| {
        for t in list {
            for level in 0..t.levels {
                let _ = t.mip(r, level);
            }
        }
    };
    let model = |at: u64| {
        for lod in 0..4 {
            drop(drawable::mesh_at(r, at, lod));
        }
        let _ = drawable::bounds_at(r, at);
        if let Some(d) = drawable::drawable_at(r, at) {
            pixels(&d.textures);
        }
    };
    match ty {
        AssetType::Ycd => {
            drop(ycd::clips(r));
            for (_, at) in anim::animations(r).unwrap_or_default().into_iter().take(64) {
                if let Some(a) = anim::animation_at(r, at) {
                    for frame in [0, a.frames / 2, a.frames.saturating_sub(1), usize::MAX] {
                        if let Some(v) = a.values(frame) {
                            let _ = anim::pose(anim::freemode(false), &a, &v);
                        }
                    }
                }
            }
        }
        AssetType::Ytd => pixels(&ytd::textures(r).unwrap_or_default()),
        AssetType::Ydr => model(SYSTEM_BASE),
        AssetType::Ydd => {
            drop(drawable::ydd(r));
            if let (Some(list), Some(n)) = (r.u64(SYSTEM_BASE + 0x30), r.u16(SYSTEM_BASE + 0x38)) {
                for i in 0..u64::from(n.min(64)) {
                    if let Some(at) = r.u64(list + i * 8) {
                        model(at);
                    }
                }
            }
        }
        AssetType::Yft => {
            if let Some(at) = r.u64(SYSTEM_BASE + 0x30) {
                model(at);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
