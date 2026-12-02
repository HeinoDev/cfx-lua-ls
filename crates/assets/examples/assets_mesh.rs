//! Checks the mesh reader on every model file under the given folders: the
//! vertices it decodes against the counts the file declares, the geometries
//! it leaves out, and the decoded box against the box the file stores.
//!
//! cargo run --release -p cfx-lua-assets --example assets_mesh -- <folder>...

use cfx_lua_assets::{AssetType, SYSTEM_BASE, drawable, open};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&p, out),
            Ok(t) if t.is_file() && matches!(AssetType::from_path(&p), Some(AssetType::Ydr | AssetType::Yft | AssetType::Ydd)) => out.push(p),
            _ => {}
        }
    }
}

fn main() {
    let mut files = Vec::new();
    for a in std::env::args().skip(1) {
        walk(Path::new(&a), &mut files);
    }
    let counts: Mutex<BTreeMap<&'static str, u64>> = Mutex::new(BTreeMap::new());
    let examples: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let add = |k: &'static str, n: u64| *counts.lock().unwrap().entry(k).or_default() += n;
    files.par_iter().for_each(|path| {
        let ty = AssetType::from_path(path).unwrap();
        let Ok(bytes) = std::fs::read(path) else { return };
        let Ok(r) = open(&bytes, ty) else { return };
        let mut ats = Vec::new();
        match ty {
            AssetType::Ydr => ats.push(SYSTEM_BASE),
            AssetType::Yft => ats.extend(r.u64(SYSTEM_BASE + 0x30)),
            _ => {
                if let (Some(list), Some(n)) = (r.u64(SYSTEM_BASE + 0x30), r.u16(SYSTEM_BASE + 0x38)) {
                    ats.extend((0..u64::from(n)).filter_map(|i| r.u64(list + i * 8)));
                }
            }
        }
        add("files", 1);
        for at in ats {
            let Some(d) = drawable::drawable_at(&r, at) else { continue };
            add("drawables", 1);
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for (lod, info) in d.lods.iter().enumerate() {
                let Some(info) = info else { continue };
                let Some(m) = drawable::mesh_at(&r, at, lod) else {
                    add("lod lists unreadable", 1);
                    continue;
                };
                add("lods", 1);
                add("geometries", u64::from(info.geometries));
                add("geometries skipped", u64::from(m.skipped));
                add("triangles", m.indices.len() as u64 / 3);
                if m.skipped == 0 && (m.positions.len() / 3) as u64 != info.vertices {
                    add("lods with other vertex count", 1);
                }
                if m.skipped > 0 && examples.lock().unwrap().len() < 10 {
                    examples.lock().unwrap().push(format!("{} lod {lod}: {} of {} skipped", path.display(), m.skipped, info.geometries));
                }
                for v in m.positions.as_chunks::<3>().0 {
                    for k in 0..3 {
                        lo[k] = lo[k].min(v[k]);
                        hi[k] = hi[k].max(v[k]);
                    }
                }
            }
            if let Some((min, max)) = drawable::bounds_at(&r, at)
                && lo[0] <= hi[0]
            {
                let near = |a: f32, b: f32| (a - b).abs() <= 1e-3 + 1e-4 * b.abs();
                let same = (0..3).all(|k| near(lo[k], min[k]) && near(hi[k], max[k]));
                let inside = (0..3).all(|k| lo[k] >= min[k] - 1e-2 - 1e-3 * min[k].abs() && hi[k] <= max[k] + 1e-2 + 1e-3 * max[k].abs());
                add(if same { "box equal" } else if inside { "box inside stored" } else { "box outside stored" }, 1);
                if !same && !inside {
                    add(match ty { AssetType::Ydr => "  outside: ydr", AssetType::Yft => "  outside: yft", _ => "  outside: ydd" }, 1);
                    if ty == AssetType::Ydr && examples.lock().unwrap().len() < 6 {
                        examples.lock().unwrap().push(format!("{} decoded {lo:?} {hi:?} stored {min:?} {max:?}", path.display()));
                    }
                }
            }
        }
    });
    for (k, v) in counts.into_inner().unwrap() {
        println!("{v:>10}  {k}");
    }
    for e in examples.into_inner().unwrap() {
        println!("  {e}");
    }
}
