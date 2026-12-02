//! Prints what the readers see in each file of a list, one JSON line per file,
//! to compare with another tool's export.
//!
//! cargo run --release -p cfx-lua-assets --example assets_dump -- <list.txt>

use cfx_lua_assets::{AssetType, open, ycd};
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
                _ => "\"read\":true".into(),
            },
        };
        println!("{{\"path\":\"{}\",{body}}}", esc(path));
    }
}
