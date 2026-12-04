//! qb-core's items: `QBShared.Items = { ... }` (or `QBCore.Shared.Items`),
//! and the names code registers at run time.

use crate::workspace::Workspace;
use crate::workspace::items::{Item, ItemLists, entries, field_key, first_string};
use crate::workspace::locale::{assignment, index, is_name};
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};

/// What one file says about qb-core's items.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Facts {
    lists: Vec<Vec<Item>>,
    /// A list has a key the text does not show.
    computed: bool,
    /// Names registered at run time: `QBCore.Functions.AddItem('x', ...)`,
    /// `QBCore.Functions.AddItems({ x = ... })`, `exports['qb-core']:AddItem`,
    /// `QBShared.Items['x'] = ...`.
    registered: Vec<String>,
}

/// `QBShared.Items` or `QBCore.Shared.Items`.
fn is_qb_items(text: &str, n: &SyntaxNode) -> bool {
    let Some((base, Some(field))) = index(text, n) else { return false };
    field == "Items"
        && (is_name(text, &base, "QBShared")
            || index(text, &base).is_some_and(|(b, f)| f.as_deref() == Some("Shared") && is_name(text, &b, "QBCore")))
}

impl Facts {
    /// `None` when the file says nothing about items.
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        let mut f = Facts::default();
        if text.contains("QBShared") || text.contains("Shared.Items") {
            for n in root.descendants().filter(|n| n.kind() == ASSIGN_STAT) {
                let Some((targets, values)) = assignment(&n) else { continue };
                for (i, t) in targets.iter().enumerate() {
                    if !is_qb_items(text, t) {
                        if let Some((base, Some(name))) = index(text, t)
                            && is_qb_items(text, &base)
                        {
                            f.registered.push(name);
                        }
                        continue;
                    }
                    let Some(value) = values.get(i).filter(|v| v.kind() == TABLE_EXPR) else { continue };
                    let mut items = Vec::new();
                    f.computed |= entries(text, value, &mut items).is_none();
                    f.lists.push(items);
                }
            }
        }
        if text.contains("Functions.AddItem") || text.contains("qb-core") {
            for n in root.descendants() {
                match n.kind() {
                    CALL_EXPR => {
                        let Some(callee) = n.first_child() else { continue };
                        match &text[callee.text_range()] {
                            "QBCore.Functions.AddItem" => f.registered.extend(first_string(text, &n)),
                            "QBCore.Functions.AddItems" => {
                                let args = n.children().find(|c| c.kind() == ARG_LIST);
                                if let Some(table) =
                                    args.and_then(|a| a.children().next()).filter(|t| t.kind() == TABLE_EXPR)
                                {
                                    for field in table.children() {
                                        f.registered.extend(field_key(text, &field).flatten());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    METHOD_CALL_EXPR => {
                        let method = n.children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == NAME);
                        if method.is_some_and(|m| m.text() == "AddItem")
                            && n.first_child().and_then(|r| index(text, &r)).is_some_and(|(b, res)| {
                                is_name(text, &b, "exports") && res.as_deref() == Some("qb-core")
                            })
                        {
                            f.registered.extend(first_string(text, &n));
                        }
                    }
                    _ => {}
                }
            }
        }
        (f != Facts::default()).then_some(f)
    }
}

/// `QBShared.Items` tables count wherever they are.
pub(super) fn item_lists<'a>(ws: &'a Workspace, out: &mut ItemLists<'a>) {
    for (path, res, rel, f) in ws.resource_file_facts::<Facts>() {
        out.computed |= f.computed && !f.lists.is_empty();
        for items in &f.lists {
            out.lists.push((path, format!("{res}/{rel}"), items));
        }
        if !f.registered.is_empty() {
            out.registered.push((path, format!("{res}/{rel}"), &f.registered));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_registered_names() {
        let read = |text: &str| Facts::read(text, &crate::parse(text).syntax()).unwrap_or_default();
        let f = read(
            "QBShared.Items = {\n ['bread'] = { ['name'] = 'bread', ['label'] = 'Bread', ['weight'] = 200 },\n water = { label = 'Water' },\n}\nQBShared.Items['extra'] = {}\n",
        );
        assert_eq!(f.lists.len(), 1);
        let names: Vec<_> = f.lists[0].iter().map(|i| (i.name.as_str(), i.label.as_deref(), i.weight)).collect();
        assert_eq!(names, [("bread", Some("Bread"), Some(200.0)), ("water", Some("Water"), None)]);
        assert_eq!(f.registered, ["extra"]);
        assert!(!f.computed);
        let f = read(
            "QBCore.Functions.AddItem('pizza', { label = 'Pizza' })\nexports['qb-core']:AddItem('soda', {})\nQBCore.Functions.AddItems({ cake = {}, ['pie'] = {} })\n",
        );
        assert_eq!(f.registered, ["pizza", "soda", "cake", "pie"]);
    }
}
