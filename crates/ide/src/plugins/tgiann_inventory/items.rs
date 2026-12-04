//! tgiann-inventory's items: `data/items.json` and `data/weapons.json`, or
//! the older `itemsData = { ... }` table.

use crate::workspace::Workspace;
use crate::workspace::items::{Item, ItemLists, entries};
use crate::workspace::locale::{assignment, is_name};
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};

/// The `itemsData` tables of one file.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Facts {
    lists: Vec<Vec<Item>>,
    /// A list has a key the text does not show.
    computed: bool,
}

impl Facts {
    /// `None` when the file sets no `itemsData`.
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        if !text.contains("itemsData") {
            return None;
        }
        let mut f = Facts::default();
        for n in root.descendants().filter(|n| n.kind() == ASSIGN_STAT) {
            let Some((targets, values)) = assignment(&n) else { continue };
            for (i, t) in targets.iter().enumerate() {
                if !is_name(text, t, "itemsData") {
                    continue;
                }
                let Some(value) = values.get(i).filter(|v| v.kind() == TABLE_EXPR) else { continue };
                let mut items = Vec::new();
                f.computed |= entries(text, value, &mut items).is_none();
                f.lists.push(items);
            }
        }
        (f != Facts::default()).then_some(f)
    }
}

/// An `itemsData` table counts in tgiann-inventory itself.
pub(super) fn item_lists<'a>(ws: &'a Workspace, out: &mut ItemLists<'a>) {
    for (path, res, rel, f) in ws.resource_file_facts::<Facts>() {
        if !res.eq_ignore_ascii_case("tgiann-inventory") || f.lists.is_empty() {
            continue;
        }
        out.computed |= f.computed;
        for items in &f.lists {
            out.lists.push((path, format!("{res}/{rel}"), items));
        }
    }
}

pub(super) const FILES: &[&str] = &["data/items.json", "data/weapons.json"];

/// tgiann-inventory's `{ "records": { "<name>": { "label": ..., "weight": ... } } }`;
/// a label may be one string or one per language.
pub(super) fn json_items(text: &str) -> Option<Vec<Item>> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let records = v.get("records")?.as_object()?;
    Some(
        records
            .iter()
            .map(|(name, r)| {
                let label = r.get("label").and_then(|l| {
                    l.as_str()
                        .or_else(|| l.get("en").and_then(|e| e.as_str()))
                        .or_else(|| l.as_object()?.values().find_map(|e| e.as_str()))
                        .map(str::to_string)
                });
                Item { name: name.clone(), label, weight: r.get("weight").and_then(|w| w.as_f64()) }
            })
            .collect(),
    )
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_data_and_json() {
        let text = "itemsData = {\n bread = { label = 'Bread', weight = 200 },\n}\n";
        let f = Facts::read(text, &crate::parse(text).syntax()).unwrap();
        let names: Vec<_> = f.lists[0].iter().map(|i| (i.name.as_str(), i.label.as_deref())).collect();
        assert_eq!(names, [("bread", Some("Bread"))]);
        assert!(!f.computed);
        let items = json_items(r#"{ "records": { "water": { "label": { "en": "Water" }, "weight": 500 } } }"#).unwrap();
        assert_eq!(items[0].name, "water");
        assert_eq!(items[0].weight, Some(500.0));
    }
}
