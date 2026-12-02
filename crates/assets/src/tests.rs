use super::*;

/// Flags for `n` (< 128) pages of 0x2000 bytes (base 0x200, the 16-page field).
fn flags(n: u32) -> u32 {
    n << 17
}

/// An `RSC7` file of `ty` with the given page bytes, raw-deflated.
fn build(version: u32, system: &[u8], graphics: &[u8], sys_flags: u32, gfx_flags: u32) -> Vec<u8> {
    let mut pages = system.to_vec();
    pages.extend_from_slice(graphics);
    let mut out = b"RSC7".to_vec();
    for w in [version, sys_flags, gfx_flags] {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out.extend(miniz_oxide::deflate::compress_to_vec(&pages, 6));
    out
}

fn pages(n: u32, fill: u8) -> Vec<u8> {
    vec![fill; page_size(flags(n)) as usize]
}

#[test]
fn page_size_fields() {
    assert_eq!(page_size(0), 0);
    // Each count field on its own, base 0x200.
    assert_eq!(page_size(1 << 27), 0x200);
    assert_eq!(page_size(1 << 24), 0x200 * 8);
    assert_eq!(page_size(1 << 17), 0x200 * 16);
    assert_eq!(page_size(1 << 11), 0x200 * 32);
    assert_eq!(page_size(1 << 7), 0x200 * 64);
    assert_eq!(page_size(1 << 5), 0x200 * 128);
    assert_eq!(page_size(1 << 4), 0x200 * 256);
    // The low nibble doubles the base page.
    assert_eq!(page_size((1 << 27) | 3), 0x200 << 3);
    // Every field at its maximum stays in u64.
    assert!(page_size(u32::MAX) > 0);
}

#[test]
fn classify_kinds() {
    assert_eq!(classify(b""), Kind::Empty);
    assert_eq!(classify(b"FXAP\x01\x02rest"), Kind::Escrow);
    assert_eq!(classify(b"<?xml version=\"1.0\"?>"), Kind::Xml);
    assert_eq!(classify(b"\xEF\xBB\xBF<CMapTypes>"), Kind::Xml);
    assert_eq!(classify(b"\0\0\0\0\0\0"), Kind::Unknown([0; 4]));
    assert_eq!(classify(b"\x01"), Kind::Unknown([1, 0, 0, 0]));
    // `RSC7` too short for its header is not a resource.
    assert_eq!(classify(b"RSC7\x02"), Kind::Unknown(*b"RSC7"));
    let file = build(13, &pages(1, 1), &[], flags(1), 0);
    assert_eq!(classify(&file), Kind::Resource(Header { version: 13, system_flags: flags(1), graphics_flags: 0 }));
}

#[test]
fn open_reads_both_blocks() {
    let file = build(165, &pages(2, 0xaa), &pages(1, 0xbb), flags(2), flags(1));
    let r = open(&file, AssetType::Ydr).unwrap();
    assert_eq!(r.system.len(), 0x4000);
    assert_eq!(r.graphics.len(), 0x2000);
    assert!(r.system.iter().all(|&b| b == 0xaa));
    assert!(r.graphics.iter().all(|&b| b == 0xbb));
}

#[test]
fn open_skips_with_reason() {
    assert_eq!(open(b"FXAP....", AssetType::Ydr).err(), Some(Skip::Escrow));
    assert_eq!(open(b"", AssetType::Ytd).err(), Some(Skip::Empty));
    assert_eq!(open(b"<x/>", AssetType::Ytyp).err(), Some(Skip::Xml));
    assert_eq!(open(b"\0\0\0\0", AssetType::Ycd).err(), Some(Skip::NotResource([0; 4])));
    let file = build(165, &pages(1, 0), &[], flags(1), 0);
    assert_eq!(open(&file, AssetType::Ytd).err(), Some(Skip::Version { found: 165, expected: 13 }));
    let huge = build(13, &[], &[], u32::MAX, 0);
    assert!(matches!(open(&huge, AssetType::Ytd), Err(Skip::TooLarge(_))));
    // Garbage after the header.
    let mut bad = file.clone();
    bad.truncate(Header::LEN);
    bad.extend_from_slice(&[0xff; 64]);
    assert!(matches!(open(&bad, AssetType::Ydr), Err(Skip::Damaged | Skip::Truncated { .. })));
}

#[test]
fn open_truncated_and_longer() {
    let file = build(165, &pages(4, 7), &[], flags(4), 0);
    let cut = &file[..file.len() / 2];
    assert!(matches!(open(cut, AssetType::Ydr), Err(Skip::Truncated { .. } | Skip::Damaged)));
    // More data than declared: the declared pages are kept.
    let long = build(165, &pages(4, 7), &[], flags(3), 0);
    let r = open(&long, AssetType::Ydr).unwrap();
    assert_eq!(r.system.len(), 0x6000);
}

#[test]
fn pointers_are_bounds_checked() {
    let mut sys = pages(1, 0);
    sys[0x10..0x14].copy_from_slice(&0x1234_5678u32.to_le_bytes());
    sys[0x20..0x26].copy_from_slice(b"hello\0");
    let file = build(165, &sys, &pages(1, 9), flags(1), flags(1));
    let r = open(&file, AssetType::Ydr).unwrap();
    assert_eq!(r.u32(SYSTEM_BASE + 0x10), Some(0x1234_5678));
    assert_eq!(r.c_str(SYSTEM_BASE + 0x20, 64).as_deref(), Some("hello"));
    assert_eq!(r.c_str(SYSTEM_BASE + 0x20, 3), None);
    assert_eq!(r.bytes(GRAPHICS_BASE, 1), Some(&[9u8][..]));
    assert_eq!(r.u32(SYSTEM_BASE + 0x1ffe), None);
    assert_eq!(r.u64(GRAPHICS_BASE + 0x2000), None);
    assert_eq!(r.u32(0), None);
    assert_eq!(r.u32(0x7000_0000), None);
    assert_eq!(r.bytes(SYSTEM_BASE, usize::MAX), None);
}

#[test]
fn damaged_copies_never_panic() {
    let file = build(165, &pages(3, 0x5a), &pages(2, 0xa5), flags(3), flags(2));
    for len in 0..file.len() {
        let _ = open(&file[..len], AssetType::Ydr);
    }
    let mut seed = 0x9e37_79b9u32;
    for _ in 0..2000 {
        let mut copy = file.clone();
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let at = seed as usize % copy.len();
        copy[at] ^= 1 << (seed >> 29);
        let _ = open(&copy, AssetType::Ydr);
    }
}

#[test]
fn joaat_known_values() {
    assert_eq!(game::joaat("adder"), 0xB779_A091);
    assert_eq!(game::joaat("ADDER"), 0xB779_A091);
}

#[test]
fn embedded_game_lists() {
    let g = game::game();
    assert!(g.has_model("prop_cs_burger_01"));
    assert!(g.has_model("Adder"));
    assert!(!g.has_model("prop_does_not_exist_xyz"));
    let d = g.dict("cellphone@self").unwrap();
    assert!(d.clip("selfie").is_some_and(|s| s > 2.0 && s < 3.0));
    assert!(d.clip("nope").is_none());
    assert!(g.dict("no@such@dict").is_none());
    assert!(g.dicts().count() > 20_000);
}

/// A clip dictionary in one system page: `buckets` bucket pointers at 0x100,
/// each to the entry at 0x200; the entry's clip at 0x300 (a list of `parts`
/// parts at 0x400, or a single clip) named `pack:/a.clip` at 0x80.
fn ycd_page(buckets: u16, parts: u16, entry_next: u64) -> Resource {
    let mut s = vec![0u8; 0x2000];
    let mut put = |at: usize, b: &[u8]| s[at..at + b.len()].copy_from_slice(b);
    let p = |off: u64| (SYSTEM_BASE + off).to_le_bytes();
    put(0x28, &p(0x100));
    put(0x30, &buckets.to_le_bytes());
    for b in 0..usize::from(buckets) {
        put(0x100 + b * 8, &p(0x200));
    }
    put(0x200, &7u32.to_le_bytes());
    put(0x208, &p(0x300));
    put(0x210, &entry_next.to_le_bytes());
    put(0x80, b"pack:/a.clip");
    put(0x318, &p(0x80));
    put(0x320, &12u16.to_le_bytes());
    if parts == 0 {
        put(0x310, &1u32.to_le_bytes());
        put(0x35c, &2.0f32.to_le_bytes());
        put(0x360, &1.0f32.to_le_bytes());
    } else {
        put(0x310, &2u32.to_le_bytes());
        put(0x350, &p(0x400));
        put(0x358, &parts.to_le_bytes());
    }
    Resource { header: Header { version: 46, system_flags: flags(1), graphics_flags: 0 }, system: s, graphics: Vec::new() }
}

#[test]
fn ycd_clips_read_and_damage_is_bounded() {
    let clips = ycd::clips(&ycd_page(1, 0, 0)).unwrap();
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].hash, 7);
    assert_eq!(clips[0].name().as_deref(), Some("a"));
    assert_eq!(clips[0].seconds(), Some(2.0));
    // An entry whose next pointer is itself.
    assert!(ycd::clips(&ycd_page(1, 0, SYSTEM_BASE + 0x200)).is_none());
    // Every bucket pointing at the same entry.
    assert!(ycd::clips(&ycd_page(8, 0, 0)).is_none());
    // One list of 256 parts is fine; the page cannot hold it twice over.
    let list = ycd::clips(&ycd_page(1, 256, 0)).unwrap();
    assert!(matches!(&list[0].kind, ycd::ClipKind::List { parts, .. } if parts.len() == 256));
}

#[test]
fn open_system_leaves_graphics_out() {
    // Graphics that do not compress, so cutting the file cuts them.
    let mut x = 1u32;
    let graphics: Vec<u8> = (0..pages(2, 0).len())
        .map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (x >> 16) as u8
        })
        .collect();
    let file = build(13, &pages(1, 3), &graphics, flags(1), flags(2));
    let r = open_system(&file, AssetType::Ytd).unwrap();
    assert_eq!(r.system, pages(1, 3));
    assert!(r.graphics.is_empty());
    // A file cut inside its graphics pages still has all of its system pages.
    assert!(open_system(&file[..file.len() / 2], AssetType::Ytd).is_ok());
    assert!(open(&file[..file.len() / 2], AssetType::Ytd).is_err());
}

/// Gives at most 7 bytes per read, to cross every piece boundary.
struct Trickle<'a>(&'a [u8]);
impl std::io::Read for Trickle<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = buf.len().min(7).min(self.0.len());
        buf[..n].copy_from_slice(&self.0[..n]);
        self.0 = &self.0[n..];
        Ok(n)
    }
}

#[test]
fn read_system_matches_open_system() {
    let mut x = 7u32;
    let mut noise = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (x >> 16) as u8
            })
            .collect()
    };
    let file = build(13, &noise(pages(2, 0).len()), &noise(pages(1, 0).len()), flags(2), flags(1));
    let whole = open_system(&file, AssetType::Ytd).unwrap();
    for reader in [&mut Trickle(&file) as &mut dyn std::io::Read, &mut std::io::Cursor::new(&file)] {
        let r = read_system(reader, AssetType::Ytd).unwrap().unwrap();
        assert_eq!(r.system, whole.system);
    }
    // Cut inside the system pages, broken deflate, and every skip reason.
    let cut = &file[..file.len() / 3];
    assert!(matches!(read_system(Trickle(cut), AssetType::Ytd).unwrap(), Err(Skip::Truncated { .. })));
    let mut bad = file.clone();
    bad[Header::LEN] = 0xff;
    assert!(read_system(Trickle(&bad), AssetType::Ytd).unwrap().is_err());
    assert_eq!(read_system(Trickle(b""), AssetType::Ytd).unwrap().err(), Some(Skip::Empty));
    assert_eq!(read_system(Trickle(b"FXAP\x01\x02"), AssetType::Ytd).unwrap().err(), Some(Skip::Escrow));
    assert_eq!(read_system(Trickle(&file), AssetType::Ydr).unwrap().err(), Some(Skip::Version { found: 13, expected: 165 }));
}

#[test]
fn ydd_entries_share_one_budget() {
    // 4096 entries all pointing at the same drawable at 0x100, whose high LOD
    // list at 0x200 holds one model with one geometry: alone it reads, but the
    // page cannot pay for it 4096 times.
    let mut s = vec![0u8; 0x2000 + 4096 * 8];
    let mut put = |at: usize, b: &[u8]| s[at..at + b.len()].copy_from_slice(b);
    let p = |off: u64| (SYSTEM_BASE + off).to_le_bytes();
    put(0x20, &p(0x1000));
    put(0x28, &4096u16.to_le_bytes());
    put(0x30, &p(0x2000));
    put(0x38, &4096u16.to_le_bytes());
    for i in 0..4096 {
        put(0x2000 + i * 8, &p(0x100));
    }
    put(0x150, &p(0x200));
    put(0x200, &p(0x210));
    put(0x208, &1u16.to_le_bytes());
    put(0x210, &p(0x300));
    put(0x308, &p(0x320));
    put(0x310, &1u16.to_le_bytes());
    put(0x320, &p(0x400));
    let r = Resource { header: Header { version: 165, system_flags: 0, graphics_flags: 0 }, system: s, graphics: Vec::new() };
    let one = drawable::drawable_at(&r, SYSTEM_BASE + 0x100).unwrap();
    assert_eq!(one.lods[0].as_ref().map(|l| l.geometries), Some(1));
    assert!(drawable::ydd(&r).is_none());
}

/// A clip dictionary with one animation of two frames and two tracks: the
/// root's translation (a static vector) and the pelvis's rotation (x, y
/// quantized, z from a table, w rebuilt).
fn anim_page() -> Resource {
    let mut s = vec![0u8; 0x2000];
    let mut put = |at: usize, b: &[u8]| s[at..at + b.len()].copy_from_slice(b);
    let p = |off: u64| (SYSTEM_BASE + off).to_le_bytes();
    put(0x18, &p(0x100));
    put(0x118, &p(0x140));
    put(0x120, &1u16.to_le_bytes());
    put(0x140, &p(0x180));
    put(0x180, &5u32.to_le_bytes());
    put(0x188, &p(0x200));
    // Animation: 2 frames, 127 per sequence, 1/30 s, one sequence, 2 tracks.
    put(0x214, &2u16.to_le_bytes());
    put(0x216, &127u16.to_le_bytes());
    put(0x218, &(1.0f32 / 30.0).to_le_bytes());
    put(0x240, &p(0x280));
    put(0x248, &1u16.to_le_bytes());
    put(0x250, &p(0x2a0));
    put(0x258, &2u16.to_le_bytes());
    put(0x280, &p(0x300));
    put(0x2a0, &0u32.to_le_bytes());
    put(0x2a4, &(11816u32 | 1 << 16 | 1 << 24).to_le_bytes());
    // Sequence block at 0x300.
    let mut b = vec![0u8; 0x20];
    for v in [1.0f32, 2.0, 3.0] {
        b.extend(v.to_le_bytes());
    }
    for _ in 0..2 {
        b.extend(8u32.to_le_bytes());
        b.extend(0.01f32.to_le_bytes());
        b.extend((-1.0f32).to_le_bytes());
    }
    for w in [1u32, 8, 1] {
        b.extend(w.to_le_bytes());
    }
    b.extend(0.01f32.to_le_bytes());
    b.extend(0.0f32.to_le_bytes());
    b.extend((10u32 | 20 << 8).to_le_bytes());
    let statics = b.len() - 0x20;
    for frame in [100u32 | 100 << 8, 150 | 100 << 8 | 1 << 16] {
        b.extend(frame.to_le_bytes());
    }
    for c in [0u16, 1, 0, 0, 2, 1, 0, 1, 0] {
        b.extend(c.to_le_bytes());
    }
    // Slot lists, each padded to four entries: vector at 0, x y at 4 5, z at 6, w rebuilt (4 | 3).
    for list in [[0u16, 8, 8, 8], [4, 5, 8, 8], [6, 8, 8, 8], [7, 8, 8, 8]] {
        for v in list {
            b.extend(v.to_le_bytes());
        }
    }
    let len = b.len() as u32;
    b[0x0C..0x10].copy_from_slice(&(statics as u32).to_le_bytes());
    b[0x10..0x14].copy_from_slice(&len.to_le_bytes());
    b[0x16..0x18].copy_from_slice(&2u16.to_le_bytes());
    b[0x18..0x1A].copy_from_slice(&4u16.to_le_bytes());
    b[0x1C..0x1E].copy_from_slice(&16u16.to_le_bytes());
    put(0x300, &b);
    Resource {
        header: Header { version: 46, system_flags: flags(1), graphics_flags: 0 },
        system: s,
        graphics: Vec::new(),
    }
}

#[test]
fn anim_values_and_pose() {
    let r = anim_page();
    let list = anim::animations(&r).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].0, 5);
    let a = anim::animation_at(&r, list[0].1).unwrap();
    assert_eq!((a.frames, a.skipped, a.tracks.len()), (2, 0, 2));
    let close = |got: &[f32], want: &[f32]| got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-5);
    let v0 = a.values(0).unwrap();
    assert!(close(&v0[..3], &[1.0, 2.0, 3.0]));
    assert!(v0[3].is_nan());
    assert!(close(&v0[4..], &[0.0, 0.0, 0.1, 0.99f32.sqrt()]));
    let v1 = a.values(1).unwrap();
    assert!(close(&v1[4..], &[0.5, 0.0, 0.2, 0.71f32.sqrt()]));
    // Past the end stays on the last frame.
    assert_eq!(a.values(usize::MAX).map(|v| v[4]), Some(v1[4]));

    let skeleton = anim::freemode(false);
    assert_eq!(skeleton.bones.len(), 128);
    assert_eq!(anim::freemode(true).bones.len(), 128);
    assert_eq!(anim::matched(skeleton, &a), (2, 2));
    let rest = anim::pose(skeleton, &a, &[]);
    let posed = anim::pose(skeleton, &a, &v1);
    assert!(close(&posed[0], &[1.0, 2.0, 3.0]));
    // The pelvis turned: a thigh moved relative to the root.
    let thigh = skeleton.bones.iter().position(|b| b.name == "SKEL_L_Thigh").unwrap();
    let rel = |p: &[[f32; 3]]| [p[thigh][0] - p[0][0], p[thigh][1] - p[0][1], p[thigh][2] - p[0][2]];
    assert!(!close(&rel(&posed), &rel(&rest)));
}

#[test]
fn anim_damage_is_bounded() {
    let r = anim_page();
    for at in 0x100..0x400 {
        for flip in [0x01u8, 0x80, 0xff] {
            let mut copy = r.system.clone();
            copy[at] ^= flip;
            let d = Resource {
                header: Header { version: 46, system_flags: flags(1), graphics_flags: 0 },
                system: copy,
                graphics: Vec::new(),
            };
            readers(&d, AssetType::Ycd);
        }
    }
}
