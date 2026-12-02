//! Clip dictionaries (`.ycd`): the clips a dict holds, with their lengths.
//!
//! Layout as the files show it (every offset below was found by locating known
//! clip names, hashes and times in real files):
//! - dictionary (system page start): `+0x18` animation map, `+0x28` clip map
//!   (an array of bucket pointers), `+0x30` bucket count (u16), `+0x32` clip
//!   count (u16);
//! - bucket entry: `+0x00` name hash (u32), `+0x08` clip, `+0x10` next entry;
//! - clip: `+0x10` kind (1 one animation, 2 several played together), `+0x18`
//!   name (`pack:/x.clip` or `x`), `+0x20` name length (u16);
//!   kind 1: `+0x50` animation, `+0x58` start, `+0x5C` end, `+0x60` rate (f32);
//!   kind 2: `+0x50` parts, `+0x58` part count (u16), `+0x60` length (f32);
//!   a part is 0x18 bytes: start, end, rate (f32), animation at `+0x10`.

use crate::Resource;

/// More would not be a real file: a guard against loops and huge counts.
const MAX_CLIPS: usize = 65_536;
const MAX_PARTS: usize = 256;
const MAX_NAME: usize = 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub start: f32,
    pub end: f32,
    pub rate: f32,
    /// Pointer to the animation it plays.
    pub animation: u64,
}

impl Part {
    /// Seconds at rate `rate` (the range alone when the rate is not positive).
    pub fn seconds(&self) -> f32 {
        let range = self.end - self.start;
        if self.rate > 0.0 { range / self.rate } else { range }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClipKind {
    /// One animation.
    Single(Part),
    /// Several animations played together (body and face), with the length the
    /// file declares.
    List { seconds: f32, parts: Vec<Part> },
    /// A kind this reader does not know.
    Other(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub hash: u32,
    /// As stored (`pack:/idle_a.clip` or `idle_a`); some files keep a clip by
    /// its hash only.
    pub full_name: Option<String>,
    pub kind: ClipKind,
}

impl Clip {
    /// The name scripts use: lower case, without `pack:/` and `.clip`.
    pub fn name(&self) -> Option<String> {
        self.full_name.as_deref().map(short_name)
    }

    pub fn seconds(&self) -> Option<f32> {
        match &self.kind {
            ClipKind::Single(p) => Some(p.seconds()),
            // Some files declare 0: the longest part then.
            ClipKind::List { seconds, parts } if *seconds <= 0.0 => parts.iter().map(Part::seconds).reduce(f32::max),
            ClipKind::List { seconds, .. } => Some(*seconds),
            ClipKind::Other(_) => None,
        }
    }
}

/// `pack:/Idle_A.clip` -> `idle_a`.
pub fn short_name(full: &str) -> String {
    let s = full.strip_prefix("pack:/").unwrap_or(full);
    let s = s.strip_suffix(".clip").unwrap_or(s);
    s.to_ascii_lowercase()
}

fn part(r: &Resource, at: u64) -> Option<Part> {
    Some(Part { start: r.f32(at)?, end: r.f32(at + 4)?, rate: r.f32(at + 8)?, animation: r.u64(at + 0x10)? })
}

fn clip(r: &Resource, hash: u32, at: u64) -> Option<Clip> {
    let len = usize::from(r.u16(at + 0x20)?).min(MAX_NAME);
    let ptr = r.u64(at + 0x18)?;
    let full_name = if ptr == 0 || len == 0 { None } else { Some(String::from_utf8_lossy(r.bytes(ptr, len)?).into_owned()) };
    let kind = match r.u32(at + 0x10)? {
        1 => ClipKind::Single(Part { start: r.f32(at + 0x58)?, end: r.f32(at + 0x5C)?, rate: r.f32(at + 0x60)?, animation: r.u64(at + 0x50)? }),
        2 => {
            let count = usize::from(r.u16(at + 0x58)?);
            if count > MAX_PARTS {
                return None;
            }
            let base = r.u64(at + 0x50)?;
            let parts = (0..count as u64).map(|i| part(r, base + i * 0x18)).collect::<Option<Vec<_>>>()?;
            ClipKind::List { seconds: r.f32(at + 0x60)?, parts }
        }
        k => ClipKind::Other(k),
    };
    Some(Clip { hash, full_name, kind })
}

/// The clips of a clip dictionary, or `None` when its map is not readable.
pub fn clips(r: &Resource) -> Option<Vec<Clip>> {
    let base = crate::SYSTEM_BASE;
    let map = r.u64(base + 0x28)?;
    let buckets = usize::from(r.u16(base + 0x30)?);
    let mut out = Vec::new();
    let mut steps = 0;
    for b in 0..buckets as u64 {
        let mut entry = r.u64(map + b * 8)?;
        while entry != 0 {
            steps += 1;
            if steps > MAX_CLIPS {
                return None;
            }
            let hash = r.u32(entry)?;
            out.push(clip(r, hash, r.u64(entry + 8)?)?);
            entry = r.u64(entry + 0x10)?;
        }
    }
    Some(out)
}
