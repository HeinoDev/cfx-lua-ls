//! Clip playback: the animations of a `.ycd` decoded to bone transforms, posed
//! on the freemode ped skeletons (embedded, made by `tools/gen_skeletons.ps1`).
//!
//! Layout as the files show it (found from known frame counts, lengths, bone
//! tags and channel values, checked against CodeWalker's XML export of 600
//! files, CodeWalker used as a tool only):
//! - dictionary `+0x18`: animation map; map `+0x18` bucket array, `+0x20`
//!   bucket count (u16); entry `+0x00` hash, `+0x08` animation, `+0x10` next.
//! - animation: `+0x14` frames (u16), `+0x16` frames per sequence minus one
//!   (u16), `+0x18` seconds (f32), `+0x40` sequence pointers, `+0x48` sequence
//!   count (u16), `+0x50` tracks (u32 each: bone tag in the low 16 bits, value
//!   kind in bits 16..24, track in bits 24..32; track 0 is a bone's
//!   translation, 1 its rotation), `+0x58` track count (u16).
//! - sequence k covers frames `k * limit ..= k * limit + limit` (one frame
//!   shared at each joint). Block: `+0x0C` static size, `+0x10` block length,
//!   `+0x16` frames (u16), `+0x18` bytes per frame (u16), `+0x1C` bits of the
//!   quantized values per frame (u16). From `+0x20` the static part, then the
//!   frames, then nine channel counts (u16) and, per kind, one u16 per channel
//!   naming its slot (track * 4 + component), padded to a multiple of four.
//! - kinds in that order: 0 static quaternion (x y z, w >= 0 rebuilt), 1 static
//!   vector (x y z), 2 static float, 3 (not seen), 4 quantized float (static
//!   part: bits, quantum, offset; per frame: `bits` value bits), 5 indirect
//!   quantized float (static part: index bits, value bits, table words,
//!   quantum, offset, table; per frame: an index into the table, after all
//!   kind 4 values), 6 a float coded as second differences (static part only,
//!   see [`linear`]), 7 a quaternion whose component `slot & 3` is
//!   rebuilt (>= 0) from the three stored before it, 8 a quaternion stored
//!   whole (its `slot & 3` is not needed to read it).
//! - frame values are packed from the lowest bit of each byte up.

use crate::Resource;
use std::sync::OnceLock;

static SKELETONS: &str = include_str!("../data/skeletons.txt");

/// More would not be a real file.
const MAX_ANIMATIONS: usize = 65_536;
const MAX_SEQUENCES: usize = 4096;
/// Kind 6 values decoded for one animation (frames times channels): 159,642
/// is the most in the 600 checked files.
const MAX_LINEAR_VALUES: usize = 1 << 22;

#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub tag: u16,
    /// Index of the parent bone (before this one), `-1` for the root.
    pub parent: i16,
    /// Rest pose relative to the parent.
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Skeleton {
    pub bones: Vec<Bone>,
}

/// The embedded `mp_f_freemode_01` (female) or `mp_m_freemode_01` skeleton.
pub fn freemode(female: bool) -> &'static Skeleton {
    static PEDS: OnceLock<[Skeleton; 2]> = OnceLock::new();
    let peds = PEDS.get_or_init(|| {
        let mut out = [Skeleton { bones: Vec::new() }, Skeleton { bones: Vec::new() }];
        for line in SKELETONS.lines() {
            let mut f = line.split('\t');
            let (Some(ped), Some(name), Some(tag), Some(parent), Some(t), Some(q)) =
                (f.next(), f.next(), f.next(), f.next(), f.next(), f.next())
            else {
                continue;
            };
            let nums = |s: &str| s.split(' ').map(|x| x.parse::<f32>().unwrap_or(0.0)).collect::<Vec<_>>();
            let (t, q) = (nums(t), nums(q));
            let (Ok(tag), Ok(parent), [tx, ty, tz], [qx, qy, qz, qw]) = (tag.parse(), parent.parse(), &t[..], &q[..])
            else {
                continue;
            };
            let i = usize::from(ped == "mp_f_freemode_01");
            out[i].bones.push(Bone {
                name: name.to_owned(),
                tag,
                parent,
                translation: [*tx, *ty, *tz],
                rotation: [*qx, *qy, *qz, *qw],
            });
        }
        out
    });
    &peds[usize::from(female)]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub bone: u16,
    /// 0 translation, 1 rotation, others (mover, face, shader values) unused here.
    pub track: u8,
    pub kind: u8,
}

/// Every animation of a clip dictionary: (hash, pointer). Charged against the
/// system pages like [`crate::ycd::clips`].
pub fn animations(r: &Resource) -> Option<Vec<(u32, u64)>> {
    let map = r.u64(crate::SYSTEM_BASE + 0x18)?;
    let array = r.u64(map + 0x18)?;
    let buckets = r.u16(map + 0x20)?;
    let mut budget = r.system.len();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for b in 0..u64::from(buckets) {
        budget = budget.checked_sub(8)?;
        let mut entry = r.u64(array + b * 8)?;
        while entry != 0 {
            budget = budget.checked_sub(0x18)?;
            if !seen.insert(entry) || out.len() >= MAX_ANIMATIONS {
                return None;
            }
            out.push((r.u32(entry)?, r.u64(entry + 8)?));
            entry = r.u64(entry + 0x10)?;
        }
    }
    Some(out)
}

struct Quantized {
    slot: usize,
    bits: u32,
    quantum: f32,
    offset: f32,
}

struct Indirect<'r> {
    slot: usize,
    index_bits: u32,
    value_bits: u32,
    table: &'r [u8],
    quantum: f32,
    offset: f32,
}

struct Linear {
    slot: usize,
    /// One value per frame of the sequence.
    values: Vec<f32>,
}

struct Sequence<'r> {
    frames: usize,
    stride: usize,
    data: &'r [u8],
    /// Static values; NaN where a frame value or nothing goes.
    base: Vec<f32>,
    quantized: Vec<Quantized>,
    indirect: Vec<Indirect<'r>>,
    linear: Vec<Linear>,
    rebuilt: Vec<usize>,
}

pub struct Animation<'r> {
    pub frames: usize,
    pub seconds: f32,
    pub tracks: Vec<Track>,
    /// Channels left at the rest pose: a kind 6 channel that does not read
    /// (damage; every channel of the 600 checked files reads).
    pub skipped: usize,
    limit: usize,
    sequences: Vec<Sequence<'r>>,
}

/// `n` bits (at most 32) at bit `pos` of `data`, lowest bit first.
fn bits(data: &[u8], pos: usize, n: u32) -> Option<u32> {
    let mut v = 0u64;
    let first = pos / 8;
    let last = (pos + n as usize).div_ceil(8);
    for (i, b) in data.get(first..last)?.iter().enumerate() {
        v |= u64::from(*b) << (8 * i);
    }
    let v = v >> (pos % 8);
    Some(if n == 32 { v as u32 } else { (v & ((1u64 << n) - 1)) as u32 })
}

fn le16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn f32_at(b: &[u8], at: usize) -> Option<f32> {
    le32(b, at).map(f32::from_bits)
}

/// A kind 6 channel's values for `frames` frames. `ch` is the whole channel:
/// `+0x00` length in words (u32), `+0x04` offset bits, `+0x05` anchor bits,
/// `+0x06` Rice parameter `k`, `+0x08` quantum, `+0x0C` offset (f32), then a
/// bit stream read from the lowest bit up. Frames go in blocks of 64: the
/// stream starts with each block's code offset (offset bits each), then each
/// block's first value (anchor bits each), then the codes. A block's codes
/// start at its offset (counted from the end of the anchors), one per frame
/// after the first: `k` low bits, zero bits up to a 1 (the high part), and a
/// sign bit (1 negative) when the value is not 0. Each code is the change of
/// the step: `step += code; value += step`, the step 0 at the block's start.
/// Checked against CodeWalker's XML export: 16,578 channels in 600 files equal.
/// A block may not start inside the codes of the one before (the files never
/// do), so each value costs at least one bit of the channel.
fn linear(ch: &[u8], frames: usize) -> Option<Vec<f32>> {
    let (offset_bits, anchor_bits, k) = (u32::from(*ch.get(4)?), u32::from(*ch.get(5)?), u32::from(*ch.get(6)?));
    if offset_bits > 32 || anchor_bits > 32 || k > 31 {
        return None;
    }
    let (quantum, offset) = (f32_at(ch, 8)?, f32_at(ch, 12)?);
    let data = ch.get(16..)?;
    let blocks = frames.div_ceil(64);
    let codes = blocks * (offset_bits + anchor_bits) as usize;
    let mut out = Vec::with_capacity(frames);
    let mut used = codes;
    for block in 0..blocks {
        let mut p = codes.checked_add(bits(data, block * offset_bits as usize, offset_bits)? as usize)?;
        if p < used {
            return None;
        }
        let mut value =
            i64::from(bits(data, blocks * offset_bits as usize + block * anchor_bits as usize, anchor_bits)?);
        let mut step = 0i64;
        out.push(value);
        for _ in 1..(frames - 64 * block).min(64) {
            let low = bits(data, p, k)?;
            p += k as usize;
            let mut high = 0i64;
            while bits(data, p, 1)? == 0 {
                // 30 is the most seen; more is damage.
                high += 1;
                p += 1;
                if high > 64 {
                    return None;
                }
            }
            p += 1;
            let mut code = (high << k) | i64::from(low);
            if code != 0 {
                if bits(data, p, 1)? == 1 {
                    code = -code;
                }
                p += 1;
            }
            step = step.wrapping_add(code);
            value = value.wrapping_add(step);
            out.push(value);
        }
        used = p;
    }
    Some(out.into_iter().map(|n| n as f32 * quantum + offset).collect())
}

fn sequence<'r>(
    r: &'r Resource,
    at: u64,
    slots: usize,
    skipped: &mut usize,
    budget: &mut usize,
) -> Option<Sequence<'r>> {
    let len = r.u32(at + 0x10)? as usize;
    let b = r.bytes(at, len)?;
    let frames = usize::from(le16(b, 0x16)?);
    let stride = usize::from(le16(b, 0x18)?);
    let start = 0x20usize.checked_add(le32(b, 0x0C)? as usize)?;
    let tail = start.checked_add(frames.checked_mul(stride)?)?;
    let data = b.get(start..tail)?;
    let mut counts = [0usize; 9];
    for (i, c) in counts.iter_mut().enumerate() {
        *c = usize::from(le16(b, tail + 2 * i)?);
    }
    if counts[3] != 0 {
        // Its static part sits before the quantized headers: nothing after it can be found.
        return None;
    }
    let mut lists: Vec<Vec<usize>> = Vec::with_capacity(9);
    let mut p = tail + 18;
    for &c in &counts {
        let list = (0..c).map(|i| le16(b, p + 2 * i).map(usize::from)).collect::<Option<Vec<_>>>()?;
        lists.push(list);
        p += c.div_ceil(4) * 8;
    }
    if p > len {
        return None;
    }
    // A slot and the components written after it must lie in the tracks.
    let within = |k: usize, end: fn(usize) -> usize| lists[k].iter().all(|&s| end(s) <= slots);
    let whole = |s: usize| (s & !3) + 4;
    if !(within(0, |s| s + 4)
        && within(1, |s| s + 3)
        && [2, 4, 5, 6].into_iter().all(|k| within(k, |s| s + 1))
        && within(7, whole)
        && within(8, whole))
    {
        return None;
    }
    let mut base = vec![f32::NAN; slots];
    let mut o = 0x20;
    for &s in &lists[0] {
        let (x, y, z) = (f32_at(b, o)?, f32_at(b, o + 4)?, f32_at(b, o + 8)?);
        base[s..s + 4].copy_from_slice(&[x, y, z, (1.0 - x * x - y * y - z * z).max(0.0).sqrt()]);
        o += 12;
    }
    for &s in &lists[1] {
        base[s..s + 3].copy_from_slice(&[f32_at(b, o)?, f32_at(b, o + 4)?, f32_at(b, o + 8)?]);
        o += 12;
    }
    for &s in &lists[2] {
        base[s] = f32_at(b, o)?;
        o += 4;
    }
    let mut frame_bits = 0usize;
    let mut quantized = Vec::with_capacity(counts[4]);
    for &slot in &lists[4] {
        let bits = le32(b, o)?;
        if bits > 32 {
            return None;
        }
        frame_bits += bits as usize;
        quantized.push(Quantized { slot, bits, quantum: f32_at(b, o + 4)?, offset: f32_at(b, o + 8)? });
        o += 12;
    }
    let mut indirect = Vec::with_capacity(counts[5]);
    for &slot in &lists[5] {
        let (index_bits, value_bits, words) = (le32(b, o)?, le32(b, o + 4)?, le32(b, o + 8)? as usize);
        if index_bits > 32 || value_bits > 32 {
            return None;
        }
        frame_bits += index_bits as usize;
        let table = b.get(o + 20..(o + 20).checked_add(words.checked_mul(4)?)?)?;
        indirect.push(Indirect {
            slot,
            index_bits,
            value_bits,
            table,
            quantum: f32_at(b, o + 12)?,
            offset: f32_at(b, o + 16)?,
        });
        o += 20 + words * 4;
    }
    *budget = budget.checked_sub(frames.checked_mul(counts[6])?)?;
    let mut linear_channels = Vec::with_capacity(counts[6]);
    for &slot in &lists[6] {
        let words = le32(b, o)? as usize;
        let end = o.checked_add(words.checked_mul(4)?)?;
        if words < 4 || end > start {
            return None;
        }
        match linear(&b[o..end], frames) {
            Some(values) => linear_channels.push(Linear { slot, values }),
            None => *skipped += 1,
        }
        o = end;
    }
    // A sequence without frames (seen last in a dict, never reached) may declare bits anyway.
    if (frames > 0 && frame_bits > stride * 8) || o > start {
        return None;
    }
    Some(Sequence {
        frames,
        stride,
        data,
        base,
        quantized,
        indirect,
        linear: linear_channels,
        rebuilt: lists[7].clone(),
    })
}

/// The animation at `at`, its sequences parsed (values are read per frame).
pub fn animation_at(r: &Resource, at: u64) -> Option<Animation<'_>> {
    let frames = usize::from(r.u16(at + 0x14)?);
    let limit = usize::from(r.u16(at + 0x16)?);
    let seconds = r.f32(at + 0x18)?;
    let count = usize::from(r.u16(at + 0x48)?);
    let tracks_at = r.u64(at + 0x50)?;
    let ntracks = usize::from(r.u16(at + 0x58)?);
    // Each sequence keeps one value per slot: more than the pages' bytes is damage.
    if count > MAX_SEQUENCES || count.saturating_mul(ntracks * 4) > r.system.len() {
        return None;
    }
    let tracks = (0..ntracks as u64)
        .map(|i| {
            r.u32(tracks_at + 4 * i).map(|t| Track { bone: t as u16, kind: (t >> 16) as u8, track: (t >> 24) as u8 })
        })
        .collect::<Option<Vec<_>>>()?;
    let list = r.u64(at + 0x40)?;
    let mut skipped = 0;
    let mut budget = MAX_LINEAR_VALUES;
    let mut sequences = Vec::with_capacity(count);
    // Shared or repeated sequence pointers are damage: each block is read once.
    let mut seen = std::collections::HashSet::new();
    for k in 0..count as u64 {
        let s = r.u64(list + 8 * k)?;
        if !seen.insert(s) {
            return None;
        }
        sequences.push(sequence(r, s, ntracks * 4, &mut skipped, &mut budget)?);
    }
    Some(Animation { frames, seconds, tracks, skipped, limit, sequences })
}

impl Animation<'_> {
    /// Slot values (track * 4 + component) at `frame`; NaN where the track
    /// has no value for that component.
    pub fn values(&self, frame: usize) -> Option<Vec<f32>> {
        let mut k = frame.checked_div(self.limit).unwrap_or(0).min(self.sequences.len().saturating_sub(1));
        while k > 0 && self.sequences[k].frames == 0 {
            k -= 1;
        }
        let s = self.sequences.get(k)?;
        let local = frame.saturating_sub(k * self.limit).min(s.frames.checked_sub(1)?);
        let mut v = s.base.clone();
        let mut pos = local * s.stride * 8;
        for q in &s.quantized {
            v[q.slot] = bits(s.data, pos, q.bits)? as f32 * q.quantum + q.offset;
            pos += q.bits as usize;
        }
        for q in &s.indirect {
            let i = bits(s.data, pos, q.index_bits)? as usize;
            pos += q.index_bits as usize;
            v[q.slot] = match i.checked_mul(q.value_bits as usize).and_then(|p| bits(q.table, p, q.value_bits)) {
                Some(n) => n as f32 * q.quantum + q.offset,
                None => f32::NAN,
            };
        }
        for l in &s.linear {
            v[l.slot] = l.values.get(local).copied().unwrap_or(f32::NAN);
        }
        for &e in &s.rebuilt {
            let (b, missing) = (e & !3, e & 3);
            let [x, y, z] = [v[b], v[b + 1], v[b + 2]];
            let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
            let q = [x, y, z];
            let mut out = [0.0; 4];
            let mut j = 0;
            for (c, slot) in out.iter_mut().enumerate() {
                if c == missing {
                    *slot = w;
                } else {
                    *slot = q[j];
                    j += 1;
                }
            }
            v[b..b + 4].copy_from_slice(&out);
        }
        Some(v)
    }
}

fn qmul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

fn qrot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [
        v[0] + w * t[0] + (y * t[2] - z * t[1]),
        v[1] + w * t[1] + (z * t[0] - x * t[2]),
        v[2] + w * t[2] + (x * t[1] - y * t[0]),
    ]
}

/// How many of the animation's bone translations and rotations land on a bone
/// of `skeleton`, out of how many it has.
pub fn matched(skeleton: &Skeleton, animation: &Animation) -> (usize, usize) {
    let tags: std::collections::HashSet<u16> = skeleton.bones.iter().map(|b| b.tag).collect();
    let body = animation.tracks.iter().filter(|t| t.track <= 1);
    let total = body.clone().count();
    (body.filter(|t| tags.contains(&t.bone)).count(), total)
}

/// World positions of every bone of `skeleton` with `values` applied (a value
/// that is missing or NaN keeps the rest pose).
pub fn pose(skeleton: &Skeleton, animation: &Animation, values: &[f32]) -> Vec<[f32; 3]> {
    let mut translation: std::collections::HashMap<u16, [f32; 3]> = Default::default();
    let mut rotation: std::collections::HashMap<u16, [f32; 4]> = Default::default();
    for (i, t) in animation.tracks.iter().enumerate() {
        let Some(v) = values.get(i * 4..i * 4 + 4) else { break };
        match t.track {
            0 if v[..3].iter().all(|x| x.is_finite()) => {
                translation.insert(t.bone, [v[0], v[1], v[2]]);
            }
            1 if v.iter().all(|x| x.is_finite()) => {
                rotation.insert(t.bone, [v[0], v[1], v[2], v[3]]);
            }
            _ => {}
        }
    }
    let mut world: Vec<([f32; 4], [f32; 3])> = Vec::with_capacity(skeleton.bones.len());
    for b in &skeleton.bones {
        let t = translation.get(&b.tag).copied().unwrap_or(b.translation);
        let q = rotation.get(&b.tag).copied().unwrap_or(b.rotation);
        let n = q.iter().map(|c| c * c).sum::<f32>().sqrt();
        let q = if n > 0.0 { q.map(|c| c / n) } else { b.rotation };
        let parent = usize::try_from(b.parent).ok().and_then(|p| world.get(p).copied());
        world.push(match parent {
            Some((pq, pt)) => {
                let r = qrot(pq, t);
                (qmul(pq, q), [pt[0] + r[0], pt[1] + r[1], pt[2] + r[2]])
            }
            None => (q, t),
        });
    }
    world.into_iter().map(|(_, t)| t).collect()
}

#[cfg(test)]
mod tests {
    use super::linear;

    /// Writes `values` the way kind 6 stores them (`k` low bits, the high part
    /// as zeros and a 1, a sign bit when not 0), offsets and anchors 16 bits.
    fn encode(values: &[i64], k: u32) -> Vec<u8> {
        let mut codes: Vec<bool> = Vec::new();
        let put = |out: &mut Vec<bool>, v: u64, n: u32| (0..n).for_each(|i| out.push((v >> i) & 1 == 1));
        let blocks = values.len().div_ceil(64);
        let mut offsets = Vec::new();
        for block in 0..blocks {
            offsets.push(codes.len() as u64);
            let mut step = 0i64;
            for t in 64 * block + 1..values.len().min(64 * block + 64) {
                let code = values[t] - values[t - 1] - step;
                step += code;
                let m = code.unsigned_abs();
                put(&mut codes, m & ((1 << k) - 1), k);
                (0..m >> k).for_each(|_| codes.push(false));
                codes.push(true);
                if m != 0 {
                    codes.push(code < 0);
                }
            }
        }
        let mut bits = Vec::new();
        offsets.iter().for_each(|&o| put(&mut bits, o, 16));
        (0..blocks).for_each(|b| put(&mut bits, values[64 * b] as u64, 16));
        bits.extend(codes);
        let mut data = vec![0u8; bits.len().div_ceil(32) * 4];
        for (i, b) in bits.iter().enumerate() {
            data[i / 8] |= u8::from(*b) << (i % 8);
        }
        let mut ch = ((data.len() / 4 + 4) as u32).to_le_bytes().to_vec();
        ch.extend([16, 16, k as u8, 0]);
        ch.extend(0.5f32.to_le_bytes());
        ch.extend((-1.0f32).to_le_bytes());
        ch.extend(data);
        ch
    }

    #[test]
    fn linear_round_trip() {
        // Two blocks and a part of a third: a curve, a jump at the block start, a flat run.
        let values: Vec<i64> = (0..150)
            .map(|t| {
                if t < 64 {
                    t * t / 8
                } else if t < 128 {
                    3000 - 7 * t
                } else {
                    5
                }
            })
            .collect();
        for k in [0, 1, 3] {
            let got = linear(&encode(&values, k), values.len()).unwrap();
            let want: Vec<f32> = values.iter().map(|&v| v as f32 * 0.5 - 1.0).collect();
            assert_eq!(got, want, "k = {k}");
        }
        // Cut short: no panic, no values.
        let ch = encode(&values, 1);
        assert_eq!(linear(&ch[..ch.len() - 8], values.len()), None);
        // The second block pointed back at the first one's codes.
        let mut shared = ch.clone();
        shared[18..20].copy_from_slice(&0u16.to_le_bytes());
        assert_eq!(linear(&shared, values.len()), None);
    }
}
