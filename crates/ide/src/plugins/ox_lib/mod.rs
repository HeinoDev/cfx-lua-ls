//! The `ox_lib` plugin: the globals of its `init.lua` (its start modules, such as
//! `Class`, are read from ox_lib's own `require.lua`).

mod lint;
mod locale;
mod modules;

use crate::lint::{Context, Linter, Severity};
use crate::manifest::FileSide;
use crate::workspace::{FileInfo, Workspace};
use std::path::Path;
use crate::plugin::{Plugin, Rule};
use crate::workspace::query::{Cx, FileCx, Q};
use std::collections::HashSet;

pub(crate) struct OxLib;

impl Plugin for OxLib {
    fn name(&self) -> &'static str {
        "ox_lib"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn rules(&self) -> &'static [Rule] {
        RULES
    }

    fn lint_node(&self, l: &mut Linter<'_>, n: &cfx_lua_syntax::SyntaxNode) {
        lint::node(l, n);
    }

    fn member_globals(&self) -> &'static [&'static str] {
        &["lib"]
    }

    /// What ox_lib sets on its own `lib` (`resource/**`) is exported, and an
    /// importer's `lib.x` falls back to that export; `lib.<module>` is also its
    /// module's files.
    fn global_files<'a>(&self, q: &Q<'a>, path: &[String], res: Option<usize>, side: FileSide, files: &[&'a str], out: &mut Vec<(&'a str, Cx)>) {
        let Some(ox) = modules::ox_lib(q, files) else { return };
        if Some(ox) != res {
            let module = |f: &&str| q.file_place(f).is_some_and(|(_, rel)| rel.starts_with("imports/"));
            for f in q.state_files(Some(ox), side).iter().copied().filter(|f| !module(f)) {
                out.push((f, Cx { file: f.to_string(), res: Some(ox), side }));
            }
        }
        if let Some(module) = path.first() {
            for f in modules::module_files(q, ox, module, side) {
                out.push((f, Cx { file: f.to_string(), res, side }));
            }
        }
    }

    /// ox_lib's lazily loaded modules.
    fn lazy_fields<'a>(&self, q: &Q<'a>, side: FileSide, files: &[&'a str]) -> Vec<(&'a str, &'a str)> {
        modules::ox_lib(q, files).map(|ox| modules::modules(q, ox, side)).unwrap_or_default()
    }

    /// ox_lib's start modules (`Class`) in every state that loads it.
    fn state_files<'a>(&self, q: &Q<'a>, files: &mut Vec<&'a str>) {
        if let Some(ox) = modules::ox_lib(q, files) {
            files.extend(modules::startup_modules(q, ox));
        }
    }

    fn init_runs(&self, root: &Path) -> Vec<String> {
        modules::startup_paths(root)
    }

    /// `ox/missing-locale`: `locale('key')` with a key none of the
    /// resource's `locales/*.json` has.
    fn file_lints(&self, f: &FileCx<'_>, push: &mut dyn FnMut(&'static str, crate::TextRange, String)) {
        use cfx_lua_syntax::SyntaxKind::*;
        let mut locale_keys: Option<Option<HashSet<String>>> = None;
        for n in f.parse.syntax().descendants().filter(|n| n.kind() == CALL_EXPR) {
            if let Some(callee) = n.first_child().filter(|c| c.kind() == NAME_EXPR)
                && &f.text[callee.text_range()] == "locale"
                && callee.first_token().is_some_and(|t| crate::api::is_global(f.names, t.text_range()))
                && let Some(first) = n.children().find(|c| c.kind() == ARG_LIST).and_then(|a| a.children().next())
                && first.kind() == LITERAL_EXPR
                && let Some(key) = crate::util::unquote(f.text[first.text_range()].trim())
                && let Some(keys) = locale_keys.get_or_insert_with(|| locale::locale_keys(f.ws, f.cx)).as_ref()
                && !keys.contains(key)
            {
                push("ox/missing-locale", first.text_range(), format!("No locale file of the resource has `{key}`: `locale` returns the key itself."));
            }
        }
    }

    /// The manifest loads `@ox_lib/init.lua` for the file's side, or the file is
    /// ox_lib's own.
    fn active(&self, ws: &Workspace, path: &Path, info: &FileInfo) -> bool {
        ws.loads_import(path, "@ox_lib/init.lua") || info.resource.as_deref().is_some_and(|r| r.eq_ignore_ascii_case("ox_lib"))
    }

    fn local_ped(&self, ctx: &Context<'_>) -> Option<&'static str> {
        (ctx.side == FileSide::Client).then_some("cache.ped")
    }

    /// `ox/cache-ped` and `ox/cache-playerid` report these.
    fn covers_native(&self, name: &str) -> bool {
        matches!(name, "PlayerPedId" | "PlayerId")
    }

    /// `lib.load` / `lib.require`.
    fn loads_code(&self, text: &str) -> bool {
        text.contains("lib.load(") || text.contains("lib.require(")
    }

    fn defines_global(&self, name: &str) -> bool {
        matches!(name, "lib" | "cache")
    }

    fn missing_global_hint(&self, name: &str) -> Option<&'static str> {
        matches!(name, "lib" | "cache")
            .then_some(" ox_lib is not loaded for this file: add '@ox_lib/init.lua' to shared_scripts in fxmanifest.lua.")
    }
}

const RULES: &[Rule] = &[
    Rule { code: "ox/missing-locale", severity: Some(Severity::Warning), doc: "`locale('key')` with a key none of the resource's `locales/*.json` files has: ox_lib returns the key itself." },
    Rule { code: "ox/cache-ped", severity: Some(Severity::Information), doc: "ox_lib keeps the local ped in `cache.ped`." },
    Rule { code: "ox/cache-playerid", severity: Some(Severity::Information), doc: "ox_lib keeps the local player id in `cache.playerId`." },
    Rule { code: "ox/cache-serverid", severity: Some(Severity::Information), doc: "ox_lib keeps the local player's server id in `cache.serverId`." },
    Rule { code: "ox/cache-vehicle", severity: Some(Severity::Information), doc: "ox_lib keeps the local player's vehicle in `cache.vehicle` (`false` on foot, not `0`)." },
    Rule { code: "ox/cache-weapon", severity: Some(Severity::Hint), doc: "ox_lib keeps the current weapon in `cache.weapon` (`false` when unarmed)." },
    Rule { code: "ox/cache-resource", severity: Some(Severity::Information), doc: "ox_lib keeps the resource name in `cache.resource`." },
    Rule { code: "ox/request-asset", severity: Some(Severity::Information), doc: "A request-and-wait loop for a model / dict / asset: `lib.requestModel` and friends do it with a timeout." },
    Rule { code: "ox/callback", severity: Some(Severity::Hint), doc: "Framework callbacks (ESX / QBCore): `lib.callback` / `lib.callback.register`." },
    Rule { code: "ox/notify", severity: Some(Severity::Hint), doc: "Native or framework notifications: `lib.notify`." },
    Rule { code: "ox/text-ui", severity: Some(Severity::Hint), doc: "Per-frame help text: `lib.showTextUI` / `lib.hideTextUI`." },
    Rule { code: "ox/progress", severity: Some(Severity::Hint), doc: "Framework progress bars: `lib.progressBar` / `lib.progressCircle`." },
    Rule { code: "ox/closest", severity: Some(Severity::Hint), doc: "Entity pool scans and framework closest-entity helpers: `lib.getClosest*` / `lib.getNearby*`." },
    Rule { code: "ox/keybind", severity: Some(Severity::Hint), doc: "Key polling in a loop or `RegisterKeyMapping`: `lib.addKeybind`." },
    Rule { code: "ox/add-command", severity: Some(Severity::Hint), doc: "Manual `chat:addSuggestion` in a server file that does not use `lib.addCommand` (server only), which registers the command with its suggestion and permissions." },
    Rule { code: "ox/raycast", severity: Some(Severity::Hint), doc: "Hand-rolled shape tests: `lib.raycast.fromCoords` / `lib.raycast.cam`." },
];
