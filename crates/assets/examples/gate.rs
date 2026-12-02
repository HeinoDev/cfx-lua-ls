//! Reads every stream file under the given folders, then damaged copies of each
//! resource (cut at three points, single bits flipped), and counts panics.
//!
//! cargo run --release -p cfx-lua-assets --example gate -- <folder>... [--every N]
//!
//! `--every N` damages only every Nth resource (default 1: all of them).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Instant;

use cfx_lua_assets::{AssetType, open};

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

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut every = 1usize;
    if let Some(i) = args.iter().position(|a| a == "--every") {
        every = args.get(i + 1).and_then(|n| n.parse().ok()).unwrap_or(1).max(1);
        args.drain(i..(i + 2).min(args.len()));
    }
    let mut files = Vec::new();
    for a in &args {
        walk(Path::new(a), &mut files);
    }
    std::panic::set_hook(Box::new(|_| {}));
    let start = Instant::now();
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    let (mut read, mut damaged, mut panics) = (0usize, 0usize, Vec::new());
    let mut seed = 0x2545_f491u32;
    for (n, path) in files.iter().enumerate() {
        let Ok(bytes) = std::fs::read(path) else { continue };
        let ty = AssetType::from_path(path).unwrap();
        let mut run = |b: &[u8]| match catch_unwind(AssertUnwindSafe(|| open(b, ty).map(|_| ()))) {
            Ok(r) => Some(r),
            Err(_) => {
                panics.push(path.clone());
                None
            }
        };
        match run(&bytes) {
            Some(Ok(())) => read += 1,
            Some(Err(skip)) => {
                // Group by reason without the numbers.
                let key = format!("{ty:?}: {skip}").split(|c: char| c.is_ascii_digit()).next().unwrap_or_default().to_string();
                *reasons.entry(key).or_default() += 1;
                continue;
            }
            None => continue,
        }
        if n % every != 0 {
            continue;
        }
        for cut in [bytes.len() / 4, bytes.len() / 2, bytes.len() - 1] {
            run(&bytes[..cut]);
            damaged += 1;
        }
        for _ in 0..4 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let mut copy = bytes.clone();
            let at = seed as usize % copy.len();
            copy[at] ^= 1 << (seed >> 29);
            run(&copy);
            damaged += 1;
        }
    }
    println!("files {}, read {read}, damaged copies {damaged}, panics {}, {:.1?}", files.len(), panics.len(), start.elapsed());
    for (k, v) in &reasons {
        println!("  skipped {v:>6}  {k}");
    }
    for p in panics.iter().take(20) {
        println!("  PANIC {}", p.display());
    }
    if !panics.is_empty() {
        std::process::exit(1);
    }
}
