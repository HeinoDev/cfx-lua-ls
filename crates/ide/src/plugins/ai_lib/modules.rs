//! Where ai-lib is in a state and the side each of its modules runs on.

use crate::api::Owner;
use crate::manifest::FileSide;
use crate::workspace::Workspace;
use crate::workspace::query::Q;
use std::path::Path;

/// ai-lib in a state: the `init.lua` that defines the global `aiLib`, with
/// the `lua/` folder its modules load from beside it (`@ai-lib/init.lua`,
/// or a copy such as ai-core's `bridge/lib/`). (resource, folder prefix).
pub(super) fn ai_lib(q: &Q<'_>, res: Option<usize>, side: FileSide) -> Option<(usize, String)> {
    let owner = Owner::Global("aiLib".into());
    q.state_files(res, side).iter().find_map(|f| {
        let (id, rel) = q.file_place(f)?;
        let prefix = rel.strip_suffix("init.lua").filter(|p| p.is_empty() || p.ends_with('/'))?;
        if q.api(f)?.defs_of(&owner).is_empty() {
            return None;
        }
        let modules = format!("{prefix}lua/");
        q.resource_rels(id).any(|r| r.starts_with(&modules)).then(|| (id, prefix.to_string()))
    })
}

/// The side an ai-lib module runs on: it loads `lua/<side>/<name>.lua`, else
/// `lua/shared/<name>.lua`. `None`: no module file (set in `init.lua`).
pub(super) fn module_side(q: &Q<'_>, (id, prefix): &(usize, String), name: &str) -> Option<FileSide> {
    let file = format!("{name}.lua");
    let (mut client, mut server, mut shared) = (false, false, false);
    for rel in q.resource_rels(*id) {
        let Some(rest) = rel.strip_prefix(prefix.as_str()).and_then(|r| r.strip_prefix("lua/")) else { continue };
        match rest.split_once('/') {
            Some(("client", n)) if n == file => client = true,
            Some(("server", n)) if n == file => server = true,
            Some(("shared", n)) if n == file => shared = true,
            _ => {}
        }
    }
    match (client, server, shared) {
        (_, _, true) | (true, true, _) => Some(FileSide::Shared),
        (true, false, false) => Some(FileSide::Client),
        (false, true, false) => Some(FileSide::Server),
        _ => None,
    }
}

/// Whether `aiLib` is ai-lib's in the file's state, outside ai-lib's own
/// files (its `cache.lua` has to call `PlayerPedId()`).
pub(super) fn uses_ai_lib(ws: &Workspace, file: &Path) -> bool {
    ws.with_query(file, |q, k, cx| {
        ai_lib(q, cx.res, cx.side).is_some_and(|(id, prefix)| {
            q.file_place(k).is_none_or(|(res, rel)| res != id || !(rel.starts_with(&format!("{prefix}lua/")) || rel == format!("{prefix}init.lua")))
        })
    })
}

#[cfg(test)]
mod tests {
    use crate::plugin::test_util::write;
    use crate::workspace::Workspace;

    /// ai-lib: `aiLib.` lists the modules of the file's side (from the
    /// `lua/<side>/<name>.lua` layout), and a module of the other side is an error
    /// in a client or server file, not in a shared one. A part
    /// (`lua/client/Points/point.lua`) is not a module.
    #[test]
    fn ai_lib_sides() {
        let root = std::env::temp_dir().join(format!("cfx-ailib-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(&root, "ai-lib/fxmanifest.lua", "files { 'init.lua', 'lua/client/*.lua' }\n");
        write(
            &root,
            "ai-lib/init.lua",
            "---@class AiLib\n---@field side 'client'|'server'\n---@field cl fun() client\n---@field sv fun() server\n---@field sh fun()\n---@field both fun()\n---@field point fun()\n---@diagnostic disable-next-line: lowercase-global\naiLib = setmetatable({ side = 'client' }, {})\n",
        );
        for f in ["lua/client/cl.lua", "lua/server/sv.lua", "lua/shared/sh.lua", "lua/client/both.lua", "lua/server/both.lua", "lua/client/Points/point.lua"] {
            write(&root, &format!("ai-lib/{f}"), "return function() end\n");
        }
        write(&root, "app/fxmanifest.lua", "shared_scripts { '@ai-lib/init.lua', 'sh.lua' }\nclient_script 'c.lua'\nserver_script 's.lua'\n");
        write(&root, "app/c.lua", "aiLib.cl()\naiLib.sv()\naiLib.both()\naiLib.point()\n");
        write(&root, "app/s.lua", "aiLib.sv()\naiLib.cl()\naiLib.sh()\n");
        write(&root, "app/sh.lua", "if aiLib.side == 'server' then aiLib.sv() else aiLib.cl() end\n");
        let ws = Workspace::scan(std::slice::from_ref(&root));
        let wrong = |rel: &str| {
            let file = root.join(rel);
            let text = std::fs::read_to_string(&file).unwrap();
            let p = crate::parse(&text);
            let n = crate::names(&p, &text);
            crate::workspace::lint_file(&ws, &file, &p, &text, &n, &crate::lint::LintConfig::default())
                .into_iter()
                .filter(|l| l.code == "ai/wrong-side")
                .map(|l| text[l.range].to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(wrong("app/c.lua"), ["aiLib.sv"]);
        assert_eq!(wrong("app/s.lua"), ["aiLib.cl"]);
        assert!(wrong("app/sh.lua").is_empty());
        let members = |rel: &str| {
            let file = root.join(rel);
            let text = std::fs::read_to_string(&file).unwrap();
            let mut v: Vec<String> = ws.members_of_expression(&file, &text, "aiLib").unwrap_or_default().into_iter().map(|i| i.name).collect();
            v.sort();
            v
        };
        assert_eq!(members("app/c.lua"), ["both", "cl", "point", "sh", "side"]);
        assert_eq!(members("app/s.lua"), ["both", "point", "sh", "side", "sv"]);
        assert_eq!(members("app/sh.lua"), ["both", "cl", "point", "sh", "side", "sv"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

}
