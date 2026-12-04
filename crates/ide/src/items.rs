//! Item names in inventory calls (`tgiCore.addItem(xPlayer, 'bread', 1)`,
//! `exports.ox_inventory:AddItem(src, 'bread', 1)`, `xPlayer.addInventoryItem('bread', 1)`,
//! ...): where they are, for `fivem/unknown-item`, hover and completion. The
//! lists the names are checked against are read by the workspace.

use crate::api::{exports_resource, method_name, name_target};
use crate::manifest::FileSide;
use crate::names::{Names, Target};
use crate::selection::token_at;
use crate::workspace::Workspace;
use crate::{Parse, TextRange, TextSize};
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxNode;
use std::path::Path;

/// An item name in an item call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemAt {
    pub name: String,
    /// Between the quotes.
    pub content: TextRange,
    /// The string is closed.
    pub closed: bool,
}

/// A local variable (the player objects come from `local xPlayer = ...`).
fn is_local(names: &Names, n: &SyntaxNode) -> bool {
    n.kind() == NAME_EXPR && matches!(name_target(names, n.text_range()), Some(Target::Decl(_)))
}

/// Where a call takes an item name, and whether it also takes a table of them.
fn item_position(
    ws: &Workspace,
    file: &Path,
    text: &str,
    names: &Names,
    call: &SyntaxNode,
    side: FileSide,
) -> Option<(usize, bool)> {
    match call.kind() {
        CALL_EXPR => {
            let callee = call.first_child().filter(|c| matches!(c.kind(), NAME_EXPR | INDEX_EXPR))?;
            let full = &text[callee.text_range()];
            // Item calls and inventory exports come from the plugins (`crate::plugin`).
            if let Some(&found) = ws.plugins().data.item_calls.get(full) {
                return Some(found);
            }
            let field = crate::lint::field_name(&callee)?;
            let base = callee.first_child()?;
            let method = field.text();
            // The plugins' `itemMethods`: the object is a local (`local xPlayer =
            // ...`) or a field of one (`Player.Functions`); a resource that defines
            // such a method itself (the framework, a market's
            // `self.Functions.RemoveItem`) means its own.
            let spec = ws.plugins().data.item_methods.get(method)?.iter().find(|m| match &m.field {
                None => is_local(names, &base),
                Some(f) => {
                    crate::lint::field_name(&base).is_some_and(|t| t.text() == f) && base.first_child().is_some_and(|p| is_local(names, &p))
                }
            })?;
            (!ws.defines_item_method(file, method)).then_some((spec.arg, spec.list))
        }
        METHOD_CALL_EXPR => {
            let receiver = call.first_child()?;
            let res = exports_resource(text, names, &receiver)?;
            let exports = ws.plugins().data.inventories.get(&res.to_lowercase())?;
            if !ws.has_resource(&res) {
                return None;
            }
            let method = method_name(call)?;
            let e = exports.get(method.text())?;
            let at = match side {
                FileSide::Server => e.server,
                FileSide::Client => e.client,
                _ => None,
            }?;
            Some((at, e.list))
        }
        _ => None,
    }
}

/// A string literal's content.
fn string_at(text: &str, n: &SyntaxNode) -> Option<ItemAt> {
    let t = n.first_token().filter(|t| n.kind() == LITERAL_EXPR && t.kind() == STRING)?;
    let s = t.text();
    let quote = s.chars().next().filter(|q| matches!(q, '\'' | '"'))?;
    let r = t.text_range();
    let closed = s.len() >= 2 && s.ends_with(quote);
    let end = if closed { r.end() - TextSize::from(1) } else { r.end() };
    let content = TextRange::new(r.start() + TextSize::from(1), end);
    let name = &text[content];
    (!name.contains('\\')).then(|| ItemAt { name: name.to_string(), content, closed })
}

/// The item names a call gives: a string, or with `list` the strings and
/// string keys of a table.
fn names_in(text: &str, arg: &SyntaxNode, list: bool, out: &mut Vec<ItemAt>) {
    if let Some(at) = string_at(text, arg) {
        out.push(at);
    } else if list && arg.kind() == TABLE_EXPR {
        for field in arg.children() {
            match field.kind() {
                FIELD_POS | FIELD_INDEXED => {
                    if let Some(at) = field.children().next().and_then(|k| string_at(text, &k)) {
                        out.push(at);
                    }
                }
                FIELD_NAMED => {
                    if let Some(name) =
                        field.children_with_tokens().find(|e| e.kind() == NAME).and_then(|e| e.into_token())
                    {
                        out.push(ItemAt { name: name.text().to_string(), content: name.text_range(), closed: true });
                    }
                }
                _ => {}
            }
        }
    }
}

/// The item names of a call node (empty for any other node).
pub fn call_items(
    ws: &Workspace,
    file: &Path,
    text: &str,
    names: &Names,
    call: &SyntaxNode,
    side: FileSide,
) -> Vec<ItemAt> {
    let mut out = Vec::new();
    if let Some((at, list)) = item_position(ws, file, text, names, call, side)
        && let Some(arg) = call.children().find(|c| c.kind() == ARG_LIST).and_then(|a| a.children().nth(at))
    {
        names_in(text, &arg, list, &mut out);
    }
    out
}

/// The item name being typed or pointed at.
pub fn item_at(
    ws: &Workspace,
    file: &Path,
    parse: &Parse,
    names: &Names,
    text: &str,
    side: FileSide,
    offset: TextSize,
) -> Option<ItemAt> {
    let root = parse.syntax();
    let at = token_at(&root, offset);
    let t = [at.clone().left_biased(), at.right_biased()]
        .into_iter()
        .flatten()
        .find(|t| t.kind() == STRING && t.text_range().start() < offset && offset <= t.text_range().end())?;
    let call = t.parent_ancestors().find(|n| matches!(n.kind(), CALL_EXPR | METHOD_CALL_EXPR))?;
    call_items(ws, file, text, names, &call, side)
        .into_iter()
        .find(|a| a.content.start() <= offset && offset <= a.content.end())
}

/// The message for an item no list has, or `None` when the workspace has no
/// item list or the name is in one.
pub fn unknown_item(ws: &Workspace, name: &str) -> Option<String> {
    let index = ws.item_index()?;
    if index.items.contains_key(&name.to_lowercase()) {
        return None;
    }
    let lists = index.lists.iter().take(3).map(|l| format!("`{l}`")).collect::<Vec<_>>().join(", ");
    let more = if index.lists.len() > 3 { format!(" and {} more", index.lists.len() - 3) } else { String::new() };
    let hint = crate::assets::closest(name, index.items.keys().map(String::as_str))
        .and_then(|k| index.items.get(k))
        .map_or_else(String::new, |(it, _)| format!(" Did you mean `{}`?", it.name));
    Some(format!("No item list of the workspace ({lists}{more}) has `{name}`.{hint}"))
}
