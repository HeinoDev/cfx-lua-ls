//! The core knows FiveM and Lua; what a library, framework or inventory adds
//! lives in its plugin (`crates/ide/src/plugins/<name>/`). This test counts the
//! names of those systems in the code of the other files (comments and test
//! modules left out) and holds each file to its allowance. An allowance only
//! goes down: when a file drops below it, lower it here.

use std::collections::BTreeMap;
use std::path::Path;

const NAMES: &[&str] = &[
    "ox_lib", "ox_inventory", "oxmysql", "es_extended", "ESX", "qb-core", "qbx_core", "QBCore", "qb-inventory",
    "qb_inventory", "aiLib", "ai-lib", "ai_lib", "tgiann",
    // ox_lib's layout: the `lib` global, `imports/<module>/`, `require 'Ox.x'`, locales.
    "\"lib\"", "imports/", "Ox.", "getLocale", "locales_path",
    // Framework objects, item lists and translation calls.
    "QBShared", "QBX", "qbx", "xPlayer", "itemsData", "addInventoryItem", "MySQL", "Lang:t", "_U(",
];

/// Uses left in a file, and why they stay.
const ALLOWED: &[(&str, usize)] = &[
    // Examples in the tool descriptions (`QBCore.Functions`, `lib`), and the
    // `ox_lib` / `ai_lib` flags and `oxLib` field kept beside `plugins`.
    ("cfx-lua-ls/src/mcp.rs", 23),
    // Examples in the docs of core rules (`tgiCore.addItem`, `aiLib.onClientEvent`).
    ("ide/src/lint/docs.rs", 19),
];

fn count(code: &str) -> usize {
    // The test module at the end of the file (`#[cfg(test)]` also marks single
    // items higher up, which count).
    let code = code.replace("\r\n", "\n");
    let code = code.split("\n#[cfg(test)]\nmod tests").next().unwrap_or(&code);
    code.lines()
        .map(|l| match l.find("//") {
            // `//` inside a string (`https://`) is rare in the scanned files; a
            // line that starts a comment is cut there.
            Some(i) if !l[..i].contains('"') => &l[..i],
            _ => l,
        })
        .map(|l| NAMES.iter().map(|n| l.matches(n).count()).sum::<usize>())
        .sum()
}

fn scan(dir: &Path, base: &Path, out: &mut BTreeMap<String, usize>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
        if path.is_dir() {
            if !rel.ends_with("/plugins") {
                scan(&path, base, out);
            }
        } else if rel.ends_with(".rs") && !rel.ends_with("/tests.rs") {
            let n = count(&std::fs::read_to_string(&path).unwrap());
            if n > 0 {
                out.insert(rel, n);
            }
        }
    }
}

#[test]
fn the_core_names_no_library() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = BTreeMap::new();
    for krate in ["ide/src", "cfx-lua-ls/src"] {
        scan(&crates.join(krate), crates, &mut found);
    }
    let allowed: BTreeMap<String, usize> = ALLOWED.iter().map(|(f, n)| (f.to_string(), *n)).collect();
    let mut problems = Vec::new();
    for (file, n) in &found {
        match allowed.get(file) {
            Some(a) if n > a => problems.push(format!("{file}: {n} library names, allowed {a}: move the new code into the plugin")),
            Some(a) if n < a => problems.push(format!("{file}: {n} library names, allowed {a}: lower its allowance to {n}")),
            Some(_) => {}
            None => problems.push(format!("{file}: {n} library names, allowed none: move them into the plugin")),
        }
    }
    for file in allowed.keys().filter(|f| !found.contains_key(*f)) {
        problems.push(format!("{file}: no library names left: remove its allowance"));
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}
