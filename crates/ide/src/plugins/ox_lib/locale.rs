//! ox_lib's translations: `locale('key')` reads the resource's `locales/*.json`.

use crate::workspace::Workspace;
use crate::workspace::query::Cx;
use std::collections::HashSet;

/// Every key of the resource's ox_lib locale files (`locales/*.json`,
/// nested objects flattened with `.` as ox_lib does), or `None` when the
/// resource does not load ox_lib, defines its own `locale`, adds keys at
/// run time (`lib.getLocale`), moves the folder (`locales_path`), or has no
/// readable locale file. Only for a file the manifest lists and no other
/// resource imports (`@res/file.lua`): elsewhere `locale` reads the loading
/// resource's files.
pub(super) fn locale_keys(ws: &Workspace, cx: &Cx) -> Option<HashSet<String>> {
    let id = ws.locale_resource(cx)?;
    if !ws.loads(id, "@ox_lib/init.lua") {
        return None;
    }
    let root = ws.resource_root(id);
    let manifest = ["fxmanifest.lua", "__resource.lua"].iter().find_map(|m| std::fs::read_to_string(root.join(m)).ok())?;
    if manifest.contains("locales_path") {
        return None;
    }
    if ws.defines(id, "locale") || ws.resource_paths(id).any(|p| std::fs::read_to_string(p).is_ok_and(|t| t.contains("getLocale("))) {
        return None;
    }
    fn flatten(v: &serde_json::Value, prefix: Option<&str>, out: &mut HashSet<String>) {
        let key = |k: &str| prefix.map_or_else(|| k.to_string(), |p| format!("{p}.{k}"));
        match v {
            serde_json::Value::Object(m) => m.iter().for_each(|(k, v)| flatten(v, Some(&key(k)), out)),
            serde_json::Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| flatten(v, Some(&key(&(i + 1).to_string())), out)),
            _ => {
                if let Some(p) = prefix {
                    out.insert(p.to_string());
                }
            }
        }
    }
    let mut keys = HashSet::new();
    let mut read = 0;
    for entry in std::fs::read_dir(root.join("locales")).ok()?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).ok()?;
        let value: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        flatten(&value, None, &mut keys);
        read += 1;
    }
    (read > 0).then_some(keys)
}

#[cfg(test)]
mod tests {
    use crate::plugin::test_util::write;
    use crate::workspace::Workspace;

    #[test]
    fn locale_keys_of_the_resource() {
        let root = std::env::temp_dir().join(format!("cfx-locale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(&root, "ox_lib/fxmanifest.lua", "shared_script 'init.lua'\n");
        write(&root, "ox_lib/init.lua", "function locale(k) return k end\n");
        write(&root, "app/fxmanifest.lua", "shared_script '@ox_lib/init.lua'\nclient_scripts { 'c.lua', 'lib.lua' }\n");
        write(&root, "app/locales/en.json", "{\"hello\": \"Hi\", \"menu\": {\"open\": \"Open\"}}");
        write(&root, "app/locales/tr.json", "{\"only_tr\": \"Merhaba\"}");
        let text = "print(locale('hello'), locale('menu.open'), locale('only_tr'), locale('nope'), locale('menu'), locale(k))\n";
        write(&root, "app/c.lua", text);
        // Loaded by hand, or imported by another resource: its `locale` reads that
        // resource's files.
        write(&root, "app/lib.lua", "print(locale('nope'))\n");
        write(&root, "app/module.lua", "print(locale('nope'))\n");
        write(&root, "other/fxmanifest.lua", "client_script '@app/lib.lua'\n");
        let ws = Workspace::scan(std::slice::from_ref(&root));
        let hits = |file: &str| {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let p = crate::parse(&text);
            let n = crate::names(&p, &text);
            crate::workspace::lint_file(&ws, &root.join(file), &p, &text, &n, &crate::lint::LintConfig::default())
                .into_iter()
                .filter(|l| l.code == "ox/missing-locale")
                .map(|l| text[l.range].to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(hits("app/c.lua"), ["'nope'", "'menu'"]);
        assert!(hits("app/lib.lua").is_empty());
        assert!(hits("app/module.lua").is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
