//! ai-lib suggestions, only where `aiLib` comes from ai-lib (`@ai-lib/init.lua`
//! or a copy such as ai-core's `bridge/lib/`). Facts from ai-lib's
//! `lua/client/cache.lua`: `aiLib.cache.ped`, `playerId`, `serverId`,
//! `vehicle`, `seat` and `weapon` exist on the client, kept current by ai-core's
//! watcher; `vehicle` / `weapon` are `false` (not `0` or the unarmed hash) when
//! there is none. Rewrites are offered only where the value is the same.

use crate::lint::{Fix, Linter};
use crate::manifest::FileSide;
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxNode;

/// `PlayerPedId()`, `aiLib.cache.ped` or `GetPlayerPed(-1)`: the local player's ped.
fn is_self_ped(l: &Linter, expr: &SyntaxNode) -> bool {
    match expr.kind() {
        CALL_EXPR => match l.callee(expr).as_deref() {
            Some("PlayerPedId") => true,
            Some("GetPlayerPed") => Linter::args(expr).first().is_some_and(|a| l.src(a.text_range()).trim() == "-1"),
            _ => false,
        },
        INDEX_EXPR => l.global_path(expr).as_deref() == Some("aiLib.cache.ped"),
        _ => false,
    }
}

pub(super) fn node(l: &mut Linter, n: &SyntaxNode) {
    if !l.ctx.active.has("ai-lib") || l.ctx.side != FileSide::Client || n.kind() != CALL_EXPR {
        return;
    }
    let r = n.text_range();
    let args = Linter::args(n);
    let replace = |with: &str| Fix { title: format!("Use {with}"), edits: vec![(r, with.to_string())] };
    let Some(native) = l.callee(n) else { return };
    match native.as_str() {
        "PlayerPedId" => {
            l.push_fix("ai/cache-ped", r, "ai-lib keeps the player's ped in `aiLib.cache.ped`.", replace("aiLib.cache.ped"));
        }
        "PlayerId" => {
            let in_server_id = n.parent().and_then(|a| a.parent()).is_some_and(|c| l.callee(&c).as_deref() == Some("GetPlayerServerId"));
            if !in_server_id {
                l.push_fix("ai/cache-playerid", r, "ai-lib keeps the player id in `aiLib.cache.playerId`.", replace("aiLib.cache.playerId"));
            }
        }
        "GetPlayerServerId" => {
            let own = args.first().is_some_and(|a| {
                l.callee(a).as_deref() == Some("PlayerId") || l.global_path(a).as_deref() == Some("aiLib.cache.playerId")
            });
            if own && args.len() == 1 {
                l.push_fix(
                    "ai/cache-serverid",
                    r,
                    "ai-lib keeps the player's server id in `aiLib.cache.serverId`.",
                    replace("aiLib.cache.serverId"),
                );
            }
        }
        "GetVehiclePedIsIn" if args.len() == 2 && is_self_ped(l, &args[0]) && l.src(args[1].text_range()).trim() == "false" => {
            l.push("ai/cache-vehicle", r, "ai-lib keeps the player's vehicle in `aiLib.cache.vehicle`; it is `false`, not `0`, on foot.");
        }
        "GetSelectedPedWeapon" if args.len() == 1 && is_self_ped(l, &args[0]) => {
            l.push(
                "ai/cache-weapon",
                r,
                "ai-lib keeps the current weapon in `aiLib.cache.weapon`; it is `false` when unarmed, where this native returns the unarmed hash.",
            );
        }
        _ => {}
    }
}
