//! Checks of every resource's `stream/` folder, run on request (the CLI's
//! `stream` command, the editor command, the MCP tool): files the game cannot
//! load, files FiveM warns are oversized, and file names streamed twice.
//!
//! Only the 16-byte header and the system pages are read (a piece at a time,
//! see [`cfx_lua_assets::read_system`]); escrow files are counted, never read
//! past their first bytes. Results per file are kept by size and modification
//! time, so a second run reads only what changed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use cfx_lua_assets::{AssetType, Skip, drawable, read_system, ytd};
use rayon::prelude::*;

use crate::lint::Severity;
use crate::workspace::Workspace;

/// FiveM's server warns when a file needs more than this much memory of
/// either kind ("uses 44.0 MiB of physical memory. Oversized assets can and
/// WILL lead to streaming issues"); the lowest warned sizes in the server logs
/// of corpora A-E are 16.1 and 16.2 MiB.
pub const OVERSIZED: u64 = 16 << 20;

#[derive(Debug, Clone)]
pub struct Finding {
    pub code: &'static str,
    pub severity: Severity,
    pub path: PathBuf,
    pub resource: String,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub files: usize,
    pub encrypted: usize,
    /// Memory the readable files declare (system, graphics pages).
    pub virtual_bytes: u64,
    pub physical_bytes: u64,
    pub findings: Vec<Finding>,
}

pub const RULES: [(&str, Severity, &str); 4] = [
    (
        "stream/unreadable",
        Severity::Error,
        "A stream file the game cannot load: empty, an XML export, not a GTA V resource (extracted pages, binary saved as text), or compressed data that is broken or ends early. A version GTA V (Legacy) does not have is a warning: it may load.",
    ),
    (
        "stream/oversized",
        Severity::Warning,
        "A stream file that needs more than 16 MiB of physical (textures, vertices) or virtual memory: FiveM warns about it at start and it may not load in game. The largest textures are listed.",
    ),
    (
        "stream/duplicate",
        Severity::Warning,
        "The same file name streamed from two places with different content: the game keeps one of them, so the other resource gets a model, collision, map or texture it did not ship. Copies of the same size are reported as information (players download the file twice).",
    ),
    (
        "stream/vehicle-without-model",
        Severity::Warning,
        "A `vehicles.meta` (a `VEHICLE_METADATA_FILE` data file) defines a vehicle whose model is neither a `.yft` in a stream folder of the workspace nor a GTA V model: spawning it gives nothing. Usually a pack whose models were left out or renamed.",
    ),
];

/// What one file says, without its place among the others.
#[derive(Clone)]
struct FileFacts {
    encrypted: bool,
    sizes: Option<(u64, u64)>,
    problem: Option<(&'static str, Severity, String)>,
}

fn mib(n: u64) -> String {
    format!("{:.1} MiB", n as f64 / f64::from(1 << 20))
}

/// The largest textures of a file that has them, for the oversized message.
fn largest(textures: &[ytd::Texture]) -> String {
    let mut sized: Vec<(u64, &ytd::Texture)> = textures.iter().filter_map(|t| Some((t.bytes()?, t))).collect();
    sized.sort_by_key(|s| std::cmp::Reverse(s.0));
    if sized.is_empty() {
        return String::new();
    }
    let total: u64 = sized.iter().map(|(n, _)| n).sum();
    let list: Vec<String> = sized
        .iter()
        .take(3)
        .map(|(n, t)| format!("`{}` {}x{} {} ({})", t.name.as_deref().unwrap_or("?"), t.width, t.height, t.format.name(), mib(*n)))
        .collect();
    format!(" {} textures, {} of pixels; largest: {}.", sized.len(), mib(total), list.join(", "))
}

/// What a file that is not a game resource is, when its first bytes say.
fn not_resource(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut head = [0u8; 64];
    let n = std::fs::File::open(path).ok()?.read(&mut head).ok()?;
    let head = &head[..n];
    if head.windows(3).filter(|w| *w == b"\xEF\xBF\xBD").count() >= 2 {
        return Some("binary data that was saved as text (bytes replaced by U+FFFD), download it again".into());
    }
    // A pointer into the system pages near the start: the pages without the
    // `RSC7` header, as tools extract them.
    let pointer = (8..n.saturating_sub(7)).step_by(8).any(|i| {
        let v = u64::from_le_bytes(head[i..i + 8].try_into().unwrap_or_default());
        v >> 28 == 5 && v < 0x6000_0000
    });
    pointer.then(|| "inflated pages without the `RSC7` header (an extracted copy, not the file the game reads)".into())
}

fn facts(path: &Path, ty: AssetType) -> FileFacts {
    let mut out = FileFacts { encrypted: false, sizes: None, problem: None };
    let unreadable = |why: String| Some(("stream/unreadable", Severity::Error, format!("The game cannot load this file: {why}.")));
    let Ok(file) = std::fs::File::open(path) else {
        out.problem = unreadable("it cannot be opened".into());
        return out;
    };
    let r = match read_system(file, ty) {
        Err(e) => {
            out.problem = unreadable(format!("reading it failed ({e})"));
            return out;
        }
        Ok(Err(Skip::Escrow)) => {
            out.encrypted = true;
            return out;
        }
        Ok(Err(Skip::Version { found, expected })) => {
            out.problem = Some((
                "stream/unreadable",
                Severity::Warning,
                format!("Resource version {found}, where GTA V (Legacy) files of this type have {expected}: made for another build of the game (Enhanced?), so it may not load; try it in game."),
            ));
            return out;
        }
        Ok(Err(skip @ Skip::NotResource(_))) => {
            out.problem = unreadable(not_resource(path).unwrap_or_else(|| skip.to_string()));
            return out;
        }
        Ok(Err(skip)) => {
            out.problem = unreadable(skip.to_string());
            return out;
        }
        Ok(Ok(r)) => r,
    };
    let (virt, phys) = (r.header.system_size(), r.header.graphics_size());
    out.sizes = Some((virt, phys));
    if virt > OVERSIZED || phys > OVERSIZED {
        let textures = match ty {
            AssetType::Ytd => ytd::textures(&r).unwrap_or_default(),
            AssetType::Ydr => drawable::ydr(&r).map(|d| d.textures).unwrap_or_default(),
            AssetType::Yft => drawable::yft(&r).map(|d| d.textures).unwrap_or_default(),
            AssetType::Ydd => drawable::ydd(&r).map(|l| l.into_iter().flat_map(|(_, d)| d.textures).collect()).unwrap_or_default(),
            _ => Vec::new(),
        };
        let what = if phys > OVERSIZED { format!("{} of physical memory", mib(phys)) } else { format!("{} of virtual memory", mib(virt)) };
        out.problem = Some((
            "stream/oversized",
            Severity::Warning,
            format!("Uses {what}: FiveM warns above 16 MiB and the asset may not load in game.{}", largest(&textures)),
        ));
    }
    out
}

/// Results by path, kept while the file's size and time stay the same.
fn cached(path: &Path, ty: AssetType) -> FileFacts {
    type Cache = Mutex<HashMap<PathBuf, (u64, Option<SystemTime>, FileFacts)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let meta = std::fs::metadata(path).ok();
    let stamp = (meta.as_ref().map_or(0, std::fs::Metadata::len), meta.and_then(|m| m.modified().ok()));
    let cache = CACHE.get_or_init(Default::default);
    if let Some((len, time, f)) = cache.lock().unwrap().get(path)
        && (*len, *time) == stamp
    {
        return f.clone();
    }
    let f = facts(path, ty);
    cache.lock().unwrap().insert(path.to_path_buf(), (stamp.0, stamp.1, f.clone()));
    f
}

fn walk(dir: &Path, out: &mut Vec<(PathBuf, AssetType)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&p, out),
            Ok(t) if t.is_file() => {
                if let Some(ty) = AssetType::from_path(&p) {
                    out.push((p, ty));
                }
            }
            _ => {}
        }
    }
}

/// Audits the `stream/` folder of every resource of the workspace.
pub fn audit(ws: &Workspace) -> Report {
    let mut files: Vec<(PathBuf, AssetType, &str)> = Vec::new();
    for (name, root) in ws.resource_roots() {
        let mut found = Vec::new();
        walk(&root.join("stream"), &mut found);
        files.extend(found.into_iter().map(|(p, ty)| (p, ty, name)));
    }
    let facts: Vec<FileFacts> = files.par_iter().map(|(p, ty, _)| cached(p, *ty)).collect();
    let mut report = Report { files: files.len(), ..Report::default() };
    for ((path, _, resource), f) in files.iter().zip(&facts) {
        report.encrypted += usize::from(f.encrypted);
        if let Some((v, p)) = f.sizes {
            report.virtual_bytes += v;
            report.physical_bytes += p;
        }
        if let Some((code, severity, message)) = &f.problem {
            report.findings.push(Finding { code, severity: *severity, path: path.clone(), resource: resource.to_string(), message: message.clone() });
        }
    }
    // The same file name (with its extension, any case) in two places: one
    // finding per name, on its first file.
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, (path, ..)) in files.iter().enumerate() {
        if let Some(n) = path.file_name() {
            by_name.entry(n.to_string_lossy().to_ascii_lowercase()).or_default().push(i);
        }
    }
    for list in by_name.values_mut().filter(|l| l.len() > 1) {
        list.sort_by(|&a, &b| files[a].0.cmp(&files[b].0));
        let size = |i: usize| std::fs::metadata(&files[i].0).map(|m| m.len()).ok();
        let same = list.iter().all(|&i| size(i).is_some() && size(i) == size(list[0]));
        let (path, _, resource) = &files[list[0]];
        let others: Vec<String> = list[1..]
            .iter()
            .map(|&j| {
                let (p, _, r) = &files[j];
                if r == resource { format!("`{}` (same resource)", p.display()) } else { format!("`{r}`") }
            })
            .collect();
        let (severity, message) = if same {
            (Severity::Information, format!("The same file (same size) is also streamed by {}: one copy is enough, players download each.", others.join(", ")))
        } else {
            (Severity::Warning, format!("Also streamed by {} with different content: the game keeps only one of them.", others.join(", ")))
        };
        report.findings.push(Finding { code: "stream/duplicate", severity, path: path.clone(), resource: resource.to_string(), message });
    }
    vehicles_without_model(ws, &files, &mut report);
    report.findings.sort_by(|a, b| (a.severity, &a.path).cmp(&(b.severity, &b.path)));
    report
}

/// The `<modelName>`s of a `vehicles.meta` (its `InitDatas` items).
fn meta_models(text: &str) -> Vec<&str> {
    if !text.contains("CVehicleModelInfo__InitDataList") {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<modelName>") {
        rest = &rest[i + "<modelName>".len()..];
        let Some(end) = rest.find('<') else { break };
        let name = rest[..end].trim();
        if !name.is_empty() {
            out.push(name);
        }
        rest = &rest[end..];
    }
    out
}

/// Vehicles a `vehicles.meta` defines with no model to spawn.
fn vehicles_without_model(ws: &Workspace, files: &[(PathBuf, AssetType, &str)], report: &mut Report) {
    let models: std::collections::HashSet<String> = files
        .iter()
        .filter(|(_, ty, _)| *ty == AssetType::Yft)
        .filter_map(|(p, ..)| Some(p.file_stem()?.to_string_lossy().to_ascii_lowercase()))
        .collect();
    let game = cfx_lua_assets::game::game();
    for (resource, root, data_files) in ws.resource_data_files() {
        let metas: Vec<&str> = data_files
            .iter()
            .filter(|(ty, _)| ty == "VEHICLE_METADATA_FILE")
            .map(|(_, p)| p.trim_start_matches("./"))
            .collect();
        if metas.is_empty() {
            continue;
        }
        let listed = crate::workspace::resource_files(root);
        let mut read: Vec<&String> =
            listed.iter().filter(|f| metas.iter().any(|m| crate::manifest::glob(m, f))).collect();
        read.dedup();
        for rel in read {
            let path = root.join(rel);
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let mut missing: Vec<&str> = meta_models(&text)
                .into_iter()
                .filter(|m| {
                    let lower = m.to_ascii_lowercase();
                    !models.contains(&lower) && !game.has_model(&lower)
                })
                .collect();
            missing.dedup();
            if missing.is_empty() {
                continue;
            }
            let named = missing.iter().take(5).map(|m| format!("`{m}`")).collect::<Vec<_>>().join(", ");
            let more = if missing.len() > 5 { format!(" and {} more", missing.len() - 5) } else { String::new() };
            report.findings.push(Finding {
                code: "stream/vehicle-without-model",
                severity: Severity::Warning,
                path,
                resource: resource.to_string(),
                message: format!(
                    "Defines {named}{more} with nothing to spawn: no stream folder of the workspace has a `.yft` of that name and GTA V has no such model."
                ),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_need_a_model() {
        let root = std::env::temp_dir().join(format!("cfx-stream-vehicles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let write = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        write("cars/fxmanifest.lua", "data_file 'VEHICLE_METADATA_FILE' 'data/**/vehicles.meta'");
        let item = |m: &str| format!("<Item><modelName>{m}</modelName></Item>");
        let meta = format!(
            "<CVehicleModelInfo__InitDataList><InitDatas>{}{}{}</InitDatas></CVehicleModelInfo__InitDataList>",
            item("mycar"),
            item("adder"),
            item("ghostcar")
        );
        write("cars/data/a/vehicles.meta", &meta);
        write("cars/stream/mycar.yft", "RSC7");
        // A meta no data file names is not read.
        write("other/fxmanifest.lua", "");
        write("other/vehicles.meta", &meta);
        let ws = Workspace::scan(std::slice::from_ref(&root));
        let report = audit(&ws);
        let found: Vec<&Finding> =
            report.findings.iter().filter(|f| f.code == "stream/vehicle-without-model").collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].message.contains("`ghostcar`") && !found[0].message.contains("adder"), "{}", found[0].message);
        assert!(found[0].path.ends_with("data/a/vehicles.meta"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
