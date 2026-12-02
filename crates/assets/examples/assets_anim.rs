//! Checks the clip decoder. With `--bone <name> <frame>` it prints that bone's
//! position on the male freemode skeleton for every animation of one file;
//! otherwise it prints, per animation of every file in a list, its slot values
//! at the first, middle and last frame (one JSON line each) to compare with
//! another tool.
//!
//! cargo run --release -p cfx-lua-assets --example assets_anim -- <list.txt>
//! cargo run --release -p cfx-lua-assets --example assets_anim -- <file.ycd> --bone PH_R_Hand 10

use cfx_lua_assets::{AssetType, anim, open};

fn num(v: f32) -> String {
    if v.is_finite() { format!("{v}") } else { "null".into() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.get(1).map(String::as_str) == Some("--bone") {
        let bytes = std::fs::read(&args[0]).expect("file");
        let r = open(&bytes, AssetType::Ycd).expect("ycd");
        let skeleton = anim::freemode(false);
        let index = skeleton.bones.iter().position(|b| b.name == args[2]).expect("bone");
        let frame: usize = args[3].parse().expect("frame");
        for (hash, at) in anim::animations(&r).unwrap_or_default() {
            let Some(a) = anim::animation_at(&r, at) else { continue };
            let Some(v) = a.values(frame) else { continue };
            let p = anim::pose(skeleton, &a, &v)[index];
            println!(
                "{hash:08x} frames {} seconds {} skipped {}: {} at {:?}",
                a.frames, a.seconds, a.skipped, args[2], p
            );
        }
        return;
    }
    let list = std::fs::read_to_string(&args[0]).expect("list");
    for path in list.lines().filter(|l| !l.is_empty()) {
        let Ok(bytes) = std::fs::read(path) else { continue };
        let Ok(r) = open(&bytes, AssetType::Ycd) else { continue };
        for (hash, at) in anim::animations(&r).unwrap_or_default() {
            let Some(a) = anim::animation_at(&r, at) else {
                println!("{{\"path\":{:?},\"hash\":{hash},\"error\":true}}", path);
                continue;
            };
            let frames = [0, a.frames / 2, a.frames.saturating_sub(1)];
            let samples: Vec<String> = frames
                .iter()
                .map(|&f| {
                    let v = a.values(f).unwrap_or_default();
                    format!("\"{f}\":[{}]", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(","))
                })
                .collect();
            println!(
                "{{\"path\":{:?},\"hash\":{hash},\"frames\":{},\"skipped\":{},\"samples\":{{{}}}}}",
                path,
                a.frames,
                a.skipped,
                samples.join(",")
            );
        }
    }
}
