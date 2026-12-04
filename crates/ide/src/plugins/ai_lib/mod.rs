//! The `ai-lib` plugin: ai-lib's init.lua global.

mod lint;
mod modules;

use crate::lint::{Linter, Severity};
use crate::workspace::{FileInfo, Workspace};
use std::path::Path;
use crate::plugin::{EventCall, Plugin, Rule};
use crate::manifest::FileSide;
use crate::workspace::query::{FileCx, Member, Q, side_sees};

pub(crate) struct AiLib;

impl Plugin for AiLib {
    fn name(&self) -> &'static str {
        "ai-lib"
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

    /// `ai/wrong-side`: `aiLib.<name>` where ai-lib has the module only for
    /// the other side.
    fn file_lints(&self, f: &FileCx<'_>, push: &mut dyn FnMut(&'static str, crate::TextRange, String)) {
        use cfx_lua_syntax::SyntaxKind::*;
        let side = f.cx.side;
        if !matches!(side, FileSide::Client | FileSide::Server) {
            return;
        }
        let mut ai_lib: Option<Option<(usize, String)>> = None;
        for n in f.parse.syntax().descendants().filter(|n| n.kind() == INDEX_EXPR) {
            if let Some(root) = n.first_child().filter(|c| c.kind() == NAME_EXPR && &f.text[c.text_range()] == "aiLib")
                && root.first_token().is_some_and(|t| crate::api::is_global(f.names, t.text_range()))
                && let Some(field) = crate::lint::field_name(&n)
                && let Some(lib) = ai_lib.get_or_insert_with(|| modules::ai_lib(f.q, f.cx.res, side))
                && let Some(module_side) = modules::module_side(f.q, lib, field.text())
                && !side_sees(side, module_side)
            {
                let (here, there) = if side == FileSide::Client { ("client", "server") } else { ("server", "client") };
                let name = field.text();
                push(
                    "ai/wrong-side",
                    n.text_range(),
                    format!("`aiLib.{name}` is {there}-only: ai-lib has no `lua/{here}/{name}.lua` or `lua/shared/{name}.lua`, so reading it on the {here} raises an error."),
                );
            }
        }
    }

    /// `aiLib` is ai-lib's in the file's state (`@ai-lib/init.lua` or a copy).
    fn active(&self, ws: &Workspace, path: &Path, info: &FileInfo) -> bool {
        !info.manifest && modules::uses_ai_lib(ws, path)
    }

    fn member_globals(&self) -> &'static [&'static str] {
        &["aiLib"]
    }

    /// ai-lib's modules of the other side raise an error there.
    fn filter_members(&self, q: &Q<'_>, res: Option<usize>, side: FileSide, out: &mut Vec<Member>) {
        if matches!(side, FileSide::Client | FileSide::Server)
            && let Some(lib) = modules::ai_lib(q, res, side)
        {
            out.retain(|m| modules::module_side(q, &lib, &m.name).is_none_or(|s| side_sees(side, s)));
        }
    }

    /// ai-lib's events and callbacks; a callback travels as the net event
    /// `aicore:cb:<name>` (ai-lib's wire format, the TypeScript lib's too).
    fn event_call(&self, callee: &str) -> Option<EventCall> {
        let call = |handler, callback, sender_first, server_bound| Some(EventCall { handler, callback, sender_first, server_bound });
        match callee.strip_prefix("aiLib.")? {
            "onClientEvent" => call(true, false, true, false),
            "onServerEvent" => call(true, false, false, false),
            "onClientCallback" | "onServerCallback" => call(true, true, false, false),
            "triggerServerCallback" | "callAction" => call(false, true, false, true),
            "triggerClientCallback" => call(false, true, false, false),
            _ => None,
        }
    }

    fn callback_prefix(&self) -> Option<&'static str> {
        Some("aicore:cb:")
    }
}

const RULES: &[Rule] = &[
    Rule { code: "ai/wrong-side", severity: Some(Severity::Error), doc: "`aiLib.<name>` in a client file where ai-lib has the module only for the server (`lua/server/<name>.lua`, no `lua/client/` or `lua/shared/` file), or the reverse: ai-lib raises an error on first use." },
    Rule { code: "ai/cache-ped", severity: Some(Severity::Information), doc: "`PlayerPedId()` where ai-lib keeps the ped in `aiLib.cache.ped`." },
    Rule { code: "ai/cache-playerid", severity: Some(Severity::Information), doc: "`PlayerId()` where ai-lib keeps it in `aiLib.cache.playerId`." },
    Rule { code: "ai/cache-serverid", severity: Some(Severity::Information), doc: "`GetPlayerServerId(PlayerId())` where ai-lib keeps it in `aiLib.cache.serverId`." },
    Rule { code: "ai/cache-vehicle", severity: Some(Severity::Information), doc: "`GetVehiclePedIsIn(<own ped>, false)` where ai-lib keeps it in `aiLib.cache.vehicle` (`false` on foot, not `0`)." },
    Rule { code: "ai/cache-weapon", severity: Some(Severity::Hint), doc: "`GetSelectedPedWeapon(<own ped>)` where ai-lib keeps it in `aiLib.cache.weapon` (`false` when unarmed)." },
];
