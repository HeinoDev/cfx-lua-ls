//! ox_inventory's items: the tables `data/items.lua` and `data/weapons.lua`
//! return.

use crate::workspace::Workspace;
use crate::workspace::items::{Item, ItemLists, entries, field_key};
use crate::workspace::locale::field_value;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};

/// The table a file returns, read as an item list.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Facts {
    items: Vec<Item>,
    /// The table has a key the text does not show.
    computed: bool,
}

/// ox_inventory's weapon file groups its items in these tables.
const SECTIONS: [&str; 3] = ["Weapons", "Components", "Ammo"];

impl Facts {
    /// `None` when the file returns no table of items.
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        if text.contains("label")
            && let Some(block) = root.children().find(|c| c.kind() == BLOCK)
            && let Some(ret) = block.children().filter(|c| c.kind() == RETURN_STAT).last()
            && let Some(table) = ret
                .children()
                .find(|c| c.kind() == EXPR_LIST)
                .and_then(|l| l.first_child())
                .filter(|v| v.kind() == TABLE_EXPR)
        {
            let mut items = Vec::new();
            let sections: Vec<SyntaxNode> = table
                .children()
                .filter(|field| field_key(text, field).flatten().is_some_and(|k| SECTIONS.contains(&k.as_str())))
                .filter_map(|field| field_value(&field).filter(|v| v.kind() == TABLE_EXPR))
                .collect();
            let ok = if sections.is_empty() {
                entries(text, &table, &mut items)
            } else {
                sections.iter().try_for_each(|s| entries(text, s, &mut items))
            };
            if !items.is_empty() || ok.is_none() {
                return Some(Facts { items, computed: ok.is_none() });
            }
        }
        None
    }
}

/// The list counts in ox_inventory's own `data/items.lua` and `data/weapons.lua`.
pub(super) fn item_lists<'a>(ws: &'a Workspace, out: &mut ItemLists<'a>) {
    for (path, res, rel, f) in ws.resource_file_facts::<Facts>() {
        if res.eq_ignore_ascii_case("ox_inventory") && matches!(rel.to_ascii_lowercase().as_str(), "data/items.lua" | "data/weapons.lua") {
            out.computed |= f.computed;
            out.lists.push((path, format!("{res}/{rel}"), &f.items));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returned_tables() {
        let read = |text: &str| Facts::read(text, &crate::parse(text).syntax());
        let f = read("return {\n Weapons = { ['WEAPON_KNIFE'] = { label = 'Knife' } },\n Ammo = { ['ammo-9'] = { label = '9mm' } },\n}\n").unwrap();
        let names: Vec<_> = f.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["WEAPON_KNIFE", "ammo-9"]);
        assert!(read("local k = 'x'\nreturn { [k] = { label = 'X' } }\n").unwrap().computed);
    }
}
