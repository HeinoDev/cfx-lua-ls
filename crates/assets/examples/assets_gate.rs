//! Reads every stream file under the given folders with every reader, then
//! damaged copies, and counts panics.
//!
//! cargo run --release -p cfx-lua-assets --example assets_gate -- <folder>... [--every N]
//!
//! Damage on every Nth resource (default 10): the compressed file cut at three
//! points and with single bits flipped (the container), and the inflated pages
//! with bits flipped and pointers overwritten (the readers behind it).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use cfx_lua_assets::{AssetType, Resource, open, read_system, readers};
use rayon::prelude::*;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&p, out),
            Ok(t) if t.is_file() && AssetType::from_path(&p).is_some() => out.push(p),
            _ => {}
        }
    }
}

/// xorshift, seeded per file so a run is repeatable.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut every = 10usize;
    if let Some(i) = args.iter().position(|a| a == "--every") {
        every = args.get(i + 1).and_then(|n| n.parse().ok()).unwrap_or(10).max(1);
        args.drain(i..(i + 2).min(args.len()));
    }
    let mut files = Vec::new();
    for a in &args {
        walk(Path::new(a), &mut files);
    }
    std::panic::set_hook(Box::new(|_| {}));
    let start = Instant::now();
    let reasons: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
    let panics: Mutex<Vec<(PathBuf, &'static str)>> = Mutex::new(Vec::new());
    let (read, damaged, differ) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    files.par_iter().enumerate().for_each(|(n, path)| {
        let Ok(bytes) = std::fs::read(path) else { return };
        let ty = AssetType::from_path(path).unwrap();
        let guard = |what: &'static str, f: &mut dyn FnMut()| {
            if catch_unwind(AssertUnwindSafe(f)).is_err() {
                panics.lock().unwrap().push((path.clone(), what));
            }
        };
        let mut opened: Option<Resource> = None;
        guard("open", &mut || match open(&bytes, ty) {
            Ok(r) => opened = Some(r),
            Err(skip) => {
                let key = format!("{ty:?}: {skip}").split(|c: char| c.is_ascii_digit()).next().unwrap_or_default().to_string();
                *reasons.lock().unwrap().entry(key).or_default() += 1;
            }
        });
        let Some(r) = opened else { return };
        read.fetch_add(1, Ordering::Relaxed);
        guard("readers", &mut || readers(&r, ty));
        // The piece-at-a-time reader sees the same system pages.
        guard("read_system", &mut || {
            if !matches!(read_system(std::io::Cursor::new(&bytes), ty), Ok(Ok(s)) if s.system == r.system) {
                differ.fetch_add(1, Ordering::Relaxed);
            }
        });
        if n % every != 0 {
            return;
        }
        let mut rng = Rng(0x9e37_79b9 ^ n as u32);
        for cut in [bytes.len() / 4, bytes.len() / 2, bytes.len() - 1] {
            guard("open cut", &mut || {
                if let Ok(r) = open(&bytes[..cut], ty) {
                    readers(&r, ty);
                }
                if let Ok(Ok(r)) = read_system(&bytes[..cut], ty) {
                    readers(&r, ty);
                }
            });
            damaged.fetch_add(1, Ordering::Relaxed);
        }
        for _ in 0..2 {
            let mut copy = bytes.clone();
            let at = rng.next() as usize % copy.len();
            copy[at] ^= 1 << (rng.next() % 8);
            guard("open flipped", &mut || {
                if let Ok(r) = open(&copy, ty) {
                    readers(&r, ty);
                }
                if let Ok(Ok(r)) = read_system(&copy[..], ty) {
                    readers(&r, ty);
                }
            });
            damaged.fetch_add(1, Ordering::Relaxed);
        }
        // The pages themselves: flipped bits near the start (where the
        // structures are), anywhere, and pointers aimed at random places.
        for round in 0..8 {
            let mut system = r.system.clone();
            if system.is_empty() {
                break;
            }
            let span = if round < 4 { system.len().min(0x400) } else { system.len() };
            for _ in 0..4 {
                let at = rng.next() as usize % span;
                system[at] ^= 1 << (rng.next() % 8);
            }
            if round >= 6 {
                let at = (rng.next() as usize % span) & !7;
                if at + 8 <= system.len() {
                    let target = 0x5000_0000u64 + u64::from(rng.next()) % (system.len() as u64 + 64);
                    system[at..at + 8].copy_from_slice(&target.to_le_bytes());
                }
            }
            // Graphics pages too (vertex, index and pixel data the viewer reads).
            let mut graphics = r.graphics.clone();
            if !graphics.is_empty() {
                for _ in 0..4 {
                    let at = rng.next() as usize % graphics.len();
                    graphics[at] ^= 1 << (rng.next() % 8);
                }
            }
            let copy = Resource { header: r.header, system, graphics };
            guard("readers on damaged pages", &mut || readers(&copy, ty));
            damaged.fetch_add(1, Ordering::Relaxed);
        }
    });
    let panics = panics.into_inner().unwrap();
    println!(
        "files {}, read {}, read_system differs {}, damaged copies {}, panics {}, {:.1?}",
        files.len(),
        read.load(Ordering::Relaxed),
        differ.load(Ordering::Relaxed),
        damaged.load(Ordering::Relaxed),
        panics.len(),
        start.elapsed()
    );
    for (k, v) in reasons.into_inner().unwrap() {
        println!("  skipped {v:>6}  {k}");
    }
    for (p, what) in panics.iter().take(20) {
        println!("  PANIC in {what}: {}", p.display());
    }
    if !panics.is_empty() || differ.load(Ordering::Relaxed) > 0 {
        std::process::exit(1);
    }
}
