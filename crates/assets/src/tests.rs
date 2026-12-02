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
    assert_eq!(r.c_str(SYSTEM_BASE + 0x20, 64), Some("hello"));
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
