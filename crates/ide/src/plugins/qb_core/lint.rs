//! QBCore / Qbox rules from the file alone. Facts checked against the qb-core
//! and qbx_core copies in the test servers (player getters).

use crate::lint::Linter;
use crate::names::Target;
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxNode;

pub(super) fn node(l: &mut Linter, n: &SyntaxNode) {
    if n.kind() == LOCAL_STAT {
        unchecked_player(l, n);
    }
}

/// A QBCore / Qbox player getter: `X.Functions.GetPlayer(...)`,
/// `exports.qbx_core:GetPlayer(...)` and the `ByCitizenId` variants. Both
/// frameworks return `nil` for a player that is not loaded or has left.
fn is_player_getter(l: &Linter, e: &SyntaxNode) -> bool {
    let getter = |n: &str| matches!(n, "GetPlayer" | "GetPlayerByCitizenId");
    match e.kind() {
        CALL_EXPR => {
            let Some(callee) = e.first_child().filter(|c| c.kind() == INDEX_EXPR) else { return false };
            let Some(name) = crate::lint::field_name(&callee) else { return false };
            let functions = callee.first_child().filter(|o| o.kind() == INDEX_EXPR).and_then(|o| crate::lint::field_name(&o));
            getter(name.text()) && functions.is_some_and(|f| f.text() == "Functions")
        }
        METHOD_CALL_EXPR => {
            let (Some(object), Some(m)) = (e.first_child(), crate::api::method_name(e)) else { return false };
            getter(m.text())
                && crate::api::exports_resource(l.text, l.names, &object).is_some_and(|r| matches!(r.as_str(), "qbx_core" | "qb-core"))
        }
        _ => false,
    }
}

/// `local Player = QBCore.Functions.GetPlayer(src)` whose first use indexes it.
fn unchecked_player(l: &mut Linter, stat: &SyntaxNode) {
    let mut locals = stat.children().filter(|c| c.kind() == LOCAL_NAME);
    let (Some(local), None) = (locals.next(), locals.next()) else { return };
    let Some(values) = stat.children().find(|c| c.kind() == EXPR_LIST) else { return };
    let mut vals = values.children();
    let (Some(value), None) = (vals.next(), vals.next()) else { return };
    if !is_player_getter(l, &value) {
        return;
    }
    let Some(tok) = local.first_token() else { return };
    let Some(d) = l.names.decls.iter().position(|d| d.range == tok.text_range()) else { return };
    let Some(first) = l.names.refs.iter().find(|r| r.target == Target::Decl(d) && r.range.start() > stat.text_range().start()) else {
        return;
    };
    let range = first.range;
    let root = l.root.clone();
    let Some(name_expr) = crate::selection::token_at(&root, range.start()).right_biased().and_then(|t| t.parent()) else { return };
    let indexed = name_expr.parent().is_some_and(|p| {
        matches!(p.kind(), INDEX_EXPR | METHOD_CALL_EXPR) && p.first_child().is_some_and(|c| c == name_expr)
    });
    if indexed {
        l.push(
            "qb/unchecked-player",
            range,
            format!(
                "`{}` is `nil` when the player is not loaded or has left; check it first (`if not {} then return end`).",
                tok.text(),
                tok.text()
            ),
        );
    }
}
