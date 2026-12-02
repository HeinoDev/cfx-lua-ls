//! `cfx-lua-ls/assetView`: what the editor's asset viewer shows of a stream
//! file. The viewer has no parser of its own: it asks for `info`, then one
//! LOD's `mesh` or one `texture` at a time, so no answer carries a whole file.

use cfx_lua_assets::{AssetType, Resource, drawable, open, ycd, ytd};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

/// The largest mip level sent: the first at most this wide and high.
const MAX_SIDE: u16 = 1024;

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= c.len() { char::from(ABC[(n >> shift) as usize & 63]) } else { '=' });
        }
    }
    out
}

/// The last file opened, so `info`, `mesh` and `texture` of one file inflate
/// it once.
fn opened(path: &Path, ty: AssetType) -> Result<std::sync::Arc<Resource>, String> {
    type Last = Option<(PathBuf, u64, Option<SystemTime>, std::sync::Arc<Resource>)>;
    static LAST: Mutex<Last> = Mutex::new(None);
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let stamp = (meta.len(), meta.modified().ok());
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, len, time, r)) = last.as_ref()
        && p == path
        && (*len, *time) == stamp
    {
        return Ok(r.clone());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let r = std::sync::Arc::new(open(&bytes, ty).map_err(|s| s.to_string())?);
    *last = Some((path.to_path_buf(), stamp.0, stamp.1, r.clone()));
    Ok(r)
}

/// The drawables of a model file with their places in the pages.
fn drawables(r: &Resource, ty: AssetType) -> Vec<(u64, drawable::Drawable)> {
    let base = cfx_lua_assets::SYSTEM_BASE;
    match ty {
        AssetType::Ydr => drawable::ydr(r).map(|d| vec![(base, d)]).unwrap_or_default(),
        AssetType::Yft => r.u64(base + 0x30).and_then(|at| Some(vec![(at, drawable::drawable_at(r, at)?)])).unwrap_or_default(),
        AssetType::Ydd => {
            let (Some(list), Some(n)) = (r.u64(base + 0x30), r.u16(base + 0x38)) else { return Vec::new() };
            let names = drawable::ydd(r).unwrap_or_default();
            (0..u64::from(n)).zip(names).filter_map(|(i, (_, d))| Some((r.u64(list + i * 8)?, d))).collect()
        }
        _ => Vec::new(),
    }
}

fn texture_json(t: &ytd::Texture) -> Value {
    json!({ "name": t.name, "width": t.width, "height": t.height, "format": t.format.name(), "levels": t.levels })
}

fn info(r: &Resource, ty: AssetType) -> Value {
    match ty {
        AssetType::Ytd => json!({ "kind": "textures", "textures": ytd::textures(r).unwrap_or_default().iter().map(texture_json).collect::<Vec<_>>() }),
        AssetType::Ycd => {
            let clips: Vec<Value> = ycd::clips(r)
                .unwrap_or_default()
                .iter()
                .map(|c| json!({ "name": c.name(), "hash": c.hash, "seconds": c.seconds(), "parts": match &c.kind { ycd::ClipKind::List { parts, .. } => parts.len(), _ => 1 } }))
                .collect();
            json!({ "kind": "clips", "clips": clips })
        }
        AssetType::Ydr | AssetType::Yft | AssetType::Ydd => {
            let list: Vec<Value> = drawables(r, ty)
                .iter()
                .map(|(at, d)| {
                    let lods: Vec<Value> = d
                        .lods
                        .iter()
                        .map(|l| l.as_ref().map(|l| json!({ "models": l.models, "geometries": l.geometries, "vertices": l.vertices, "triangles": l.triangles })).unwrap_or(Value::Null))
                        .collect();
                    json!({ "name": d.name, "lods": lods, "bounds": drawable::bounds_at(r, *at), "shaders": d.shaders,
                        "textures": d.textures.iter().map(texture_json).collect::<Vec<_>>() })
                })
                .collect();
            json!({ "kind": "model", "drawables": list })
        }
        _ => json!({ "kind": "other" }),
    }
}

/// Pixels a WebGL page can upload: compressed formats as they are (the page
/// checks the GPU), the others turned into RGBA8.
fn pixels(format: &str, w: u16, h: u16, data: &[u8]) -> Option<(&'static str, Vec<u8>)> {
    let n = usize::from(w) * usize::from(h);
    let rgba = |f: &dyn Fn(&[u8]) -> [u8; 4], size: usize| -> Option<Vec<u8>> {
        (data.len() >= n * size).then(|| data.chunks_exact(size).take(n).flat_map(f).collect())
    };
    Some(match format {
        "DXT1" => ("DXT1", data.to_vec()),
        "DXT3" => ("DXT3", data.to_vec()),
        "DXT5" => ("DXT5", data.to_vec()),
        "ATI1" => ("BC4", data.to_vec()),
        "ATI2" => ("BC5", data.to_vec()),
        "BC7" => ("BC7", data.to_vec()),
        "A8R8G8B8" => ("RGBA8", rgba(&|p| [p[2], p[1], p[0], p[3]], 4)?),
        "X8R8G8B8" => ("RGBA8", rgba(&|p| [p[2], p[1], p[0], 255], 4)?),
        "A8B8G8R8" => ("RGBA8", rgba(&|p| [p[0], p[1], p[2], p[3]], 4)?),
        "A8" => ("RGBA8", rgba(&|p| [p[0], p[0], p[0], 255], 1)?),
        "L8" => ("RGBA8", rgba(&|p| [p[0], p[0], p[0], 255], 1)?),
        "A8L8" => ("RGBA8", rgba(&|p| [p[0], p[0], p[0], p[1]], 2)?),
        _ => return None,
    })
}

fn texture(r: &Resource, ty: AssetType, drawable_index: Option<usize>, index: usize) -> Result<Value, String> {
    let list = match drawable_index {
        None if ty == AssetType::Ytd => ytd::textures(r).unwrap_or_default(),
        Some(i) => drawables(r, ty).into_iter().nth(i).map(|(_, d)| d.textures).unwrap_or_default(),
        None => Vec::new(),
    };
    let t = list.get(index).ok_or("no such texture")?;
    let level = (0..t.levels.max(1)).find(|&l| (t.width >> l) <= MAX_SIDE && (t.height >> l) <= MAX_SIDE).ok_or("no small enough mip level")?;
    let (w, h, data) = t.mip(r, level).ok_or("the pixels are not in the file")?;
    let (format, bytes) = pixels(&t.format.name(), w, h, data).ok_or_else(|| format!("no preview for {}", t.format.name()))?;
    Ok(json!({ "width": w, "height": h, "level": level, "format": format, "data": base64(&bytes) }))
}

fn mesh(r: &Resource, ty: AssetType, drawable_index: usize, lod: usize) -> Result<Value, String> {
    let (at, _) = drawables(r, ty).into_iter().nth(drawable_index).ok_or("no such drawable")?;
    let m = drawable::mesh_at(r, at, lod).ok_or("the model lists are not readable")?;
    let positions: Vec<u8> = m.positions.iter().flat_map(|f| f.to_le_bytes()).collect();
    let indices: Vec<u8> = m.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
    Ok(json!({ "positions": base64(&positions), "indices": base64(&indices), "skipped": m.skipped }))
}

/// Answers one viewer request: `{ path, part: "info" | "mesh" | "texture",
/// drawable?, lod?, texture? }`.
pub(super) fn asset_view(params: &Value) -> Result<Value, String> {
    let path = PathBuf::from(params["path"].as_str().ok_or("`path` is required")?);
    let ty = AssetType::from_path(&path).ok_or("not a stream file this viewer reads")?;
    // An escrow file is answered from its first bytes and never read further.
    if cfx_lua_ide::assets::is_encrypted(&path) {
        return Ok(json!({ "kind": "encrypted" }));
    }
    let r = match opened(&path, ty) {
        Ok(r) => r,
        Err(why) => return Ok(json!({ "kind": "unreadable", "reason": why })),
    };
    let index = |k: &str| params[k].as_u64().map(|n| n as usize);
    match params["part"].as_str().unwrap_or("info") {
        "info" => Ok(info(&r, ty)),
        "mesh" => mesh(&r, ty, index("drawable").unwrap_or(0), index("lod").unwrap_or(0)),
        "texture" => texture(&r, ty, index("drawable"), index("texture").unwrap_or(0)),
        p => Err(format!("unknown part `{p}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn uncompressed_formats_become_rgba() {
        assert_eq!(pixels("A8R8G8B8", 1, 1, &[1, 2, 3, 4]), Some(("RGBA8", vec![3, 2, 1, 4])));
        assert_eq!(pixels("L8", 2, 1, &[9, 7]), Some(("RGBA8", vec![9, 9, 9, 255, 7, 7, 7, 255])));
        assert_eq!(pixels("A8R8G8B8", 2, 2, &[0; 4]), None);
        assert_eq!(pixels("R5G6B5", 1, 1, &[0, 0]), None);
    }
}
