//! Rules about how scripts reach other resources and the NUI, from the file
//! alone. Facts checked against FiveM's `scheduler.lua`.

use super::{Fix, Linter};
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxNode;

pub(super) fn node(l: &mut Linter, n: &SyntaxNode) {
    if n.kind() == CALL_EXPR {
        export_dot_call(l, n);
        nui_message(l, n);
    }
}

/// `exports.res.Name(a)`: an export is a function taking `self` first
/// (`return function(self, ...)` in scheduler.lua), so `a` is dropped.
fn export_dot_call(l: &mut Linter, call: &SyntaxNode) {
    let Some(callee) = call.first_child().filter(|c| c.kind() == INDEX_EXPR) else { return };
    let Some(object) = callee.first_child() else { return };
    let Some(resource) = crate::api::exports_resource(l.text, l.names, &object) else { return };
    let args = Linter::args(call);
    let Some(first) = args.first() else { return };
    let first_text = l.src(first.text_range()).trim();
    if first_text == "nil" || first_text == l.src(object.text_range()).trim() {
        return;
    }
    let dot = callee.children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == DOT);
    let name = crate::lint::field_name(&callee).map(|t| t.text().to_string()).unwrap_or_else(|| "export".into());
    let message = format!(
        "`exports.{resource}.{name}(...)` passes its first argument as `self`, so the export never gets it: call it with `:`."
    );
    match dot {
        Some(dot) => {
            let fix = Fix { title: "Call the export with `:`".into(), edits: vec![(dot.text_range(), ":".into())] };
            l.push_fix("fivem/export-dot-call", callee.text_range(), message, fix);
        }
        None => l.push("fivem/export-dot-call", callee.text_range(), message),
    }
}

/// `SendNUIMessage(json.encode(t))`: `SendNUIMessage` encodes its argument
/// itself, so the page receives a JSON string instead of an object.
fn nui_message(l: &mut Linter, call: &SyntaxNode) {
    if l.callee(call).as_deref() != Some("SendNUIMessage") {
        return;
    }
    let args = Linter::args(call);
    if args.first().is_some_and(|a| l.callee(a).as_deref() == Some("json.encode")) {
        l.push(
            "fivem/nui-message-encoded",
            args[0].text_range(),
            "`SendNUIMessage` already JSON-encodes its argument: with `json.encode` the page's `event.data` is a string, not the table. Pass the table (and drop any `JSON.parse` on the page).",
        );
    }
}
