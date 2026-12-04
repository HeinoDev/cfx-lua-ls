//! ox_lib's modules: `lib.<name>` loads `imports/<name>/<side>.lua` on first
//! use, and `init.lua` runs the module v2 files its `require.lua` requires.

use crate::manifest::FileSide;
use crate::workspace::query::{Q, side_sees};
use std::path::Path;

/// The files ox_lib's `require.lua` loads at start in every resource that loads `init.lua` (`require 'Ox.Class'`
/// -> `modules/Class.lua`), read from the resource's own `require.lua`; empty when it has none.
pub(super) fn startup_paths(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join("require.lua")) else { return Vec::new() };
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.starts_with("--")) {
        let Some(rest) = line.strip_prefix("require") else { continue };
        let rest = rest.trim_start().trim_start_matches('(').trim_start();
        let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') else { continue };
        let Some(name) = rest[1..].split(quote).next().and_then(|n| n.strip_prefix("Ox.")) else { continue };
        out.push(format!("modules/{}.lua", name.replace('.', "/")));
    }
    out
}

/// ox_lib among a state's files: its `init.lua`, with the `imports/` folder
/// its modules load from beside it.
pub(super) fn ox_lib(q: &Q<'_>, files: &[&str]) -> Option<usize> {
    files.iter().find_map(|f| {
        let (id, rel) = q.file_place(f)?;
        (rel.eq_ignore_ascii_case("init.lua") && q.resource_rels(id).any(|r| r.starts_with("imports/"))).then_some(id)
    })
}

/// The module v2 files ox_lib's `init.lua` runs in every resource that loads it: its `require.lua` does
/// `require 'Ox.Class'`, which defines the global `Class` (ox_lib 3.43). Read from `require.lua` itself, so a
/// module ox_lib adds there later comes with it.
pub(super) fn startup_modules<'a>(q: &Q<'a>, ox: usize) -> Vec<&'a str> {
    let names = startup_paths(q.resource_root(ox));
    q.resource_files(ox).filter(|(_, rel)| names.iter().any(|n| rel.eq_ignore_ascii_case(n))).map(|(f, _)| f).collect()
}

/// The files of `lib.<name>` on a side.
pub(super) fn module_files<'a>(q: &Q<'a>, ox: usize, name: &str, side: FileSide) -> Vec<&'a str> {
    let prefix = format!("imports/{name}/");
    q.resource_files(ox)
        .filter(|(_, rel)| {
            rel.strip_prefix(&prefix).is_some_and(|file| match file {
                "client.lua" => side_sees(side, FileSide::Client),
                "server.lua" => side_sees(side, FileSide::Server),
                _ => !file.contains('/'),
            })
        })
        .map(|(f, _)| f)
        .collect()
}

/// Each module ox_lib has for a side, with one of its files (the first by
/// name), sorted.
pub(super) fn modules<'a>(q: &Q<'a>, ox: usize, side: FileSide) -> Vec<(&'a str, &'a str)> {
    let mut names: Vec<(&str, &str)> = q
        .resource_files(ox)
        .filter_map(|(f, rel)| {
            let rest = rel.strip_prefix("imports/")?;
            let (module, file) = rest.split_once('/')?;
            let fits = match file {
                "client.lua" => side_sees(side, FileSide::Client),
                "server.lua" => side_sees(side, FileSide::Server),
                _ => true,
            };
            fits.then_some((module, f))
        })
        .collect();
    names.sort();
    names.dedup_by_key(|(m, _)| *m);
    names
}
