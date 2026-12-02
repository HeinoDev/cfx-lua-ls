//! Prints what the readers see in each file of a list, one JSON line per file,
//! to compare with another tool's export.
//!
//! cargo run --release -p cfx-lua-assets --example assets_dump -- <list.txt>

use cfx_lua_assets::{AssetType, drawable, open, ycd, ytd};
use std::path::Path;

fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn ycd_json(r: &cfx_lua_assets::Resource) -> String {
    let Some(clips) = ycd::clips(r) else { return "\"error\":\"clip map\"".into() };
    let items: Vec<String> = clips
        .iter()
        .map(|c| {
            let (kind, extra) = match &c.kind {
                ycd::ClipKind::Single(p) => ("single", format!(",\"start\":{},\"end\":{},\"rate\":{}", p.start, p.end, p.rate)),
                ycd::ClipKind::List { seconds, parts } => {
                    let parts: Vec<String> = parts.iter().map(|p| p.seconds().to_string()).collect();
                    ("list", format!(",\"duration\":{seconds},\"parts\":[{}]", parts.join(",")))
                }
                ycd::ClipKind::Other(k) => ("other", format!(",\"code\":{k}")),
            };
            format!("{{\"hash\":{},\"name\":\"{}\",\"kind\":\"{kind}\"{extra}}}", c.hash, esc(c.full_name.as_deref().unwrap_or_default()))
        })
        .collect();
    format!("\"clips\":[{}]", items.join(","))
}

fn ytd_json(r: &cfx_lua_assets::Resource) -> String {
    let Some(list) = ytd::textures(r) else { return "\"error\":\"textures\"".into() };
    let items: Vec<String> = list
        .iter()
        .map(|t| {
            format!(
                "{{\"name\":\"{}\",\"w\":{},\"h\":{},\"fmt\":\"{}\",\"levels\":{},\"bytes\":{},\"sum\":{}}}",
                esc(t.name.as_deref().unwrap_or_default()),
                t.width,
                t.height,
                t.format.name(),
                t.levels,
                t.bytes().unwrap_or(0),
                t.bytes()
                    .and_then(|n| r.bytes(t.data, usize::try_from(n).ok()?))
                    .map_or(-1, |b| b.iter().map(|&x| i64::from(x)).sum::<i64>())
            )
        })
        .collect();
    format!("\"textures\":[{}]", items.join(","))
}

fn drawable_json(d: &drawable::Drawable) -> String {
    let mut parts = Vec::new();
    for (i, l) in d.lods.iter().enumerate() {
        if let Some(l) = l {
            parts.push(format!("\"{}\":[{},{},{},{}]", ["High", "Med", "Low", "VLow"][i], l.models, l.geometries, l.vertices, l.indices));
        }
    }
    let tex: Vec<String> = d.textures.iter().map(|t| format!("\"{}\"", esc(t.name.as_deref().unwrap_or_default()))).collect();
    parts.push(format!("\"tex\":[{}]", tex.join(",")));
    parts.push(format!("\"shaders\":{}", d.shaders));
    format!("{{{}}}", parts.join(","))
}

fn main() {
    let list = std::env::args().nth(1).expect("list file");
    for path in std::fs::read_to_string(list).unwrap().lines().filter(|l| !l.is_empty()) {
        let p = Path::new(path);
        let Some(ty) = AssetType::from_path(p) else { continue };
        let bytes = std::fs::read(p).unwrap_or_default();
        let body = match open(&bytes, ty) {
            Err(e) => format!("\"skip\":\"{}\"", esc(&e.to_string())),
            Ok(r) => match ty {
                AssetType::Ycd => ycd_json(&r),
                AssetType::Ytd => ytd_json(&r),
                AssetType::Yft => drawable::yft(&r).map_or("\"error\":\"drawable\"".into(), |d| format!("\"d\":[{}]", drawable_json(&d))),
                AssetType::Ydr => drawable::ydr(&r).map_or("\"error\":\"drawable\"".into(), |d| format!("\"d\":[{}]", drawable_json(&d))),
                AssetType::Ydd => drawable::ydd(&r).map_or("\"error\":\"drawable\"".into(), |l| {
                    let d: Vec<String> = l.iter().map(|(_, d)| drawable_json(d)).collect();
                    let h: Vec<String> = l.iter().map(|(h, _)| h.to_string()).collect();
                    format!("\"d\":[{}],\"hashes\":[{}]", d.join(","), h.join(","))
                }),
                _ => "\"read\":true".into(),
            },
        };
        let sizes = match cfx_lua_assets::classify(&bytes) {
            cfx_lua_assets::Kind::Resource(h) => format!("\"virtual\":{},\"physical\":{},", h.system_size(), h.graphics_size()),
            _ => String::new(),
        };
        println!("{{\"path\":\"{}\",{sizes}{body}}}", esc(path));
    }
}
