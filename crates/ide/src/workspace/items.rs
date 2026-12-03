//! Inventory items: the item lists of tgiann-inventory (`data/items.json` and
//! `data/weapons.json`, or the older `itemsData` table), ox_inventory
//! (`data/items.lua`, `data/weapons.lua`) and qb-core (`QBShared.Items`), plus
//! the items ESX resources insert with SQL and the ones code registers at run
//! time. `fivem/unknown-item` checks the names item calls give against them.

use super::locale::{assignment, field_value, index, is_name, literal_string};
use super::{Workspace, key};
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// An item a list defines.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub label: Option<String>,
    pub weight: Option<f64>,
}

/// Which table of a Lua file lists items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum List {
    /// `QBShared.Items = { ... }`.
    Qb,
    /// `itemsData = { ... }` (older tgiann-inventory).
    Data,
    /// The table the file returns (ox_inventory `data/items.lua`; for
    /// `data/weapons.lua` the `Weapons`, `Components` and `Ammo` tables in it).
    Returned,
}

/// What one Lua file says about items.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Facts {
    lists: Vec<(List, Vec<Item>)>,
    /// A list has a key the text does not show.
    computed: bool,
    /// Names registered at run time: `QBCore.Functions.AddItem('x', ...)`,
    /// `QBCore.Functions.AddItems({ x = ... })`, `exports['qb-core']:AddItem`,
    /// `QBShared.Items['x'] = ...`.
    registered: Vec<String>,
    /// Player item methods the file defines itself (`self.Functions.AddItem =
    /// function`, `function self.addInventoryItem(...)`): in its resource such
    /// calls are the resource's own.
    defines: Vec<String>,
}

/// The methods `defines` looks for.
const METHODS: &[&str] = &[
    "AddItem",
    "RemoveItem",
    "GetItemByName",
    "HasItem",
    "addInventoryItem",
    "removeInventoryItem",
    "getInventoryItem",
    "canCarryItem",
    "hasItem",
];

/// `name` may be defined in the text: `name = function` or `function ...name(`.
fn defined_here(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(i, _)| {
        let after = text[i + name.len()..].trim_start();
        let line = text[..i].rsplit('\n').next().unwrap_or_default();
        after.strip_prefix('=').is_some_and(|a| a.trim_start().starts_with("function"))
            || (after.starts_with('(') && line.trim_start().starts_with("function"))
    })
}

/// ox_inventory's weapon file groups its items in these tables.
const SECTIONS: [&str; 3] = ["Weapons", "Components", "Ammo"];

/// `QBShared.Items` or `QBCore.Shared.Items`.
fn is_qb_items(text: &str, n: &SyntaxNode) -> bool {
    let Some((base, Some(field))) = index(text, n) else { return false };
    field == "Items"
        && (is_name(text, &base, "QBShared")
            || index(text, &base).is_some_and(|(b, f)| f.as_deref() == Some("Shared") && is_name(text, &b, "QBCore")))
}

/// A field's string key: a name, or a quoted string (`None` when computed,
/// `Some(None)` for a positional or number key).
fn field_key(text: &str, field: &SyntaxNode) -> Option<Option<String>> {
    match field.kind() {
        FIELD_NAMED | FIELD_SET => Some(field.children_with_tokens().find(|e| e.kind() == NAME).map(|e| e.to_string())),
        FIELD_INDEXED => {
            let k = field.children().next()?;
            if k.kind() == LITERAL_EXPR && k.first_token().is_some_and(|t| t.kind() == NUMBER) {
                return Some(None);
            }
            literal_string(text, &k).map(Some)
        }
        _ => Some(None),
    }
}

/// The label and weight of an item's table.
fn details(text: &str, table: &SyntaxNode) -> (Option<String>, Option<f64>) {
    let (mut label, mut weight) = (None, None);
    for field in table.children() {
        let (Some(Some(k)), Some(v)) = (field_key(text, &field), field_value(&field)) else { continue };
        match k.as_str() {
            "label" => label = literal_string(text, &v),
            "weight" => weight = text[v.text_range()].trim().parse().ok(),
            _ => {}
        }
    }
    (label, weight)
}

/// The entries of an item table whose values are tables; `None` when a key is
/// computed.
fn entries(text: &str, table: &SyntaxNode, out: &mut Vec<Item>) -> Option<()> {
    for field in table.children() {
        let Some(value) = field_value(&field).filter(|v| v.kind() == TABLE_EXPR) else { continue };
        let Some(name) = field_key(text, &field)? else { continue };
        let (label, weight) = details(text, &value);
        out.push(Item { name, label, weight });
    }
    Some(())
}

/// The first argument of a call, a quoted string.
fn first_string(text: &str, call: &SyntaxNode) -> Option<String> {
    let args = call.children().find(|c| c.kind() == ARG_LIST)?;
    literal_string(text, &args.children().next()?)
}

impl Facts {
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Facts {
        let mut f = Facts::default();
        if text.contains("QBShared") || text.contains("Shared.Items") || text.contains("itemsData") {
            for n in root.descendants().filter(|n| n.kind() == ASSIGN_STAT) {
                let Some((targets, values)) = assignment(&n) else { continue };
                for (i, t) in targets.iter().enumerate() {
                    let list = if is_name(text, t, "itemsData") {
                        List::Data
                    } else if is_qb_items(text, t) {
                        List::Qb
                    } else {
                        if let Some((base, Some(name))) = index(text, t)
                            && is_qb_items(text, &base)
                        {
                            f.registered.push(name);
                        }
                        continue;
                    };
                    let Some(value) = values.get(i).filter(|v| v.kind() == TABLE_EXPR) else { continue };
                    let mut items = Vec::new();
                    f.computed |= entries(text, value, &mut items).is_none();
                    f.lists.push((list, items));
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
        if METHODS.iter().any(|m| defined_here(text, m)) {
            for n in root.descendants() {
                let name = match n.kind() {
                    FUNCTION_STAT => n
                        .children()
                        .find(|c| c.kind() == FUNC_NAME)
                        .and_then(|c| c.last_token())
                        .filter(|t| t.kind() == NAME)
                        .map(|t| t.text().to_string()),
                    ASSIGN_STAT => {
                        let Some((targets, values)) = assignment(&n) else { continue };
                        targets
                            .iter()
                            .zip(&values)
                            .find(|(_, v)| v.kind() == FUNCTION_EXPR)
                            .and_then(|(t, _)| index(text, t)?.1)
                    }
                    _ => continue,
                };
                if let Some(name) = name.filter(|m| METHODS.contains(&m.as_str()) && !f.defines.contains(m)) {
                    f.defines.push(name);
                }
            }
        }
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
            f.computed |= ok.is_none();
            if !items.is_empty() || ok.is_none() {
                f.lists.push((List::Returned, items));
            }
        }
        f
    }
}

/// Items a JSON or SQL file defines.
#[derive(Debug, Clone)]
pub(super) struct ItemFile {
    resource: usize,
    rel: String,
    /// An inventory's own list (tgiann-inventory's JSON), not SQL.
    list: bool,
    items: Vec<Item>,
}

/// tgiann-inventory's `{ "records": { "<name>": { "label": ..., "weight": ... } } }`;
/// a label may be one string or one per language.
fn json_items(text: &str) -> Option<Vec<Item>> {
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

/// The values of an SQL tuple `('a', 'B', 1)`, from just after its `(`; the
/// values and the length read.
fn sql_tuple(s: &str) -> (Vec<String>, usize) {
    let b = s.as_bytes();
    let (mut out, mut cur, mut i) = (Vec::new(), String::new(), 0);
    while i < b.len() {
        match b[i] {
            q @ (b'\'' | b'"') => {
                i += 1;
                let start = i;
                while i < b.len() && b[i] != q {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                cur.push_str(&s[start..i.min(b.len())]);
            }
            b',' => out.push(std::mem::take(&mut cur).trim().to_string()),
            b')' => {
                out.push(cur.trim().to_string());
                return (out, i + 1);
            }
            _ => cur.push(b[i] as char),
        }
        i += 1;
    }
    (out, i)
}

/// The rows of `INSERT INTO items (...) VALUES (...), (...)` statements.
fn sql_items(text: &str) -> Vec<Item> {
    static INSERT: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = INSERT.get_or_init(|| {
        regex::Regex::new(r"(?i-u:insert)\s+(?:(?i-u:ignore)\s+)?(?i-u:into)\s+`?(?i-u:items)`?\s*(?:\(([^)]*)\))?\s*(?i-u:values)\s*").unwrap()
    });
    let mut out = Vec::new();
    for m in re.captures_iter(text) {
        let cols: Vec<String> = m
            .get(1)
            .map(|c| c.as_str().split(',').map(|c| c.trim().trim_matches('`').to_ascii_lowercase()).collect())
            .unwrap_or_default();
        let col = |name: &str, default: Option<usize>| cols.iter().position(|c| c == name).or(default);
        let (name_at, label_at, weight_at) = (col("name", Some(0)), col("label", None), col("weight", None));
        let mut rest = &text[m.get(0).map_or(0, |m| m.end())..];
        loop {
            rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
            let Some(tuple) = rest.strip_prefix('(') else { break };
            let (values, read) = sql_tuple(tuple);
            rest = &tuple[read.min(tuple.len())..];
            let Some(name) = name_at.and_then(|i| values.get(i)).filter(|n| !n.is_empty()) else { continue };
            out.push(Item {
                name: name.clone(),
                label: label_at.and_then(|i| values.get(i)).cloned(),
                weight: weight_at.and_then(|i| values.get(i)).and_then(|w| w.parse().ok()),
            });
        }
    }
    out
}

fn read_item_file(root: &Path, rel: &str, list: bool) -> Option<Vec<Item>> {
    let text = std::fs::read_to_string(root.join(rel)).ok()?;
    if list { json_items(&text) } else { Some(sql_items(&text)) }
}

/// Every item name of the workspace (lower case), with where it is defined.
#[derive(Debug, Default)]
pub struct ItemIndex {
    pub items: HashMap<String, (Item, String)>,
    /// The inventory lists read, as `resource/file`.
    pub lists: Vec<String>,
}

impl Workspace {
    /// Reads the item files of resources `ids` (at scan): tgiann-inventory's
    /// JSON lists and the `.sql` files the scan found.
    pub(super) fn read_item_files(&mut self, ids: &[usize], sql: &[PathBuf]) {
        let mut wanted: Vec<(usize, String, bool)> = Vec::new();
        for &id in ids {
            let r = &self.resources[id];
            if r.name.eq_ignore_ascii_case("tgiann-inventory") {
                for f in ["data/items.json", "data/weapons.json"] {
                    if r.root.join(f).is_file() {
                        wanted.push((id, f.to_string(), true));
                    }
                }
            }
        }
        for p in sql {
            if let Some((id, rel)) = self.resource_of(p).filter(|(id, _)| ids.contains(id)) {
                wanted.push((id, rel, false));
            }
        }
        let read: Vec<(usize, String, bool, Vec<Item>)> = {
            use rayon::prelude::*;
            wanted
                .into_par_iter()
                .filter_map(|(id, rel, list)| {
                    let items = read_item_file(&self.resources[id].root, &rel, list)?;
                    (list || !items.is_empty()).then_some((id, rel, list, items))
                })
                .collect()
        };
        for (resource, rel, list, items) in read {
            let path = self.resources[resource].root.join(&rel);
            self.item_files.insert(key(&path), ItemFile { resource, rel, list, items });
        }
        self.item_index = Default::default();
    }

    /// A JSON or SQL file created, changed (`exists`) or deleted; `true` when the
    /// items changed.
    pub fn update_item_file(&mut self, path: &Path, exists: bool) -> bool {
        let Some((resource, rel)) = self.resource_of(path) else { return false };
        let r = &self.resources[resource];
        let lower = rel.to_ascii_lowercase();
        let list = r.name.eq_ignore_ascii_case("tgiann-inventory")
            && matches!(lower.as_str(), "data/items.json" | "data/weapons.json");
        if !list && !lower.ends_with(".sql") {
            return false;
        }
        let items = if exists { read_item_file(&r.root, &rel, list) } else { None };
        let k = key(path);
        let changed = match items.filter(|i| list || !i.is_empty()) {
            Some(items) => {
                let new = ItemFile { resource, rel, list, items };
                let same = self.item_files.get(&k).is_some_and(|old| old.items == new.items);
                self.item_files.insert(k, new);
                !same
            }
            None => self.item_files.remove(&k).is_some(),
        };
        if changed {
            self.item_index = Default::default();
        }
        changed
    }

    /// The workspace's items; `None` when it has no inventory item list, or a
    /// list has a key the text does not show.
    pub fn item_index(&self) -> Option<Arc<ItemIndex>> {
        self.item_index.get_or_init(|| self.build_item_index().map(Arc::new)).clone()
    }

    fn build_item_index(&self) -> Option<ItemIndex> {
        let mut index = ItemIndex::default();
        let add = |index: &mut ItemIndex, items: &[Item], from: &str| {
            for it in items {
                index.items.entry(it.name.to_lowercase()).or_insert_with(|| (it.clone(), from.to_string()));
            }
        };
        let mut files: Vec<_> = self.files.values().collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        for e in &files {
            let Some(id) = e.resource else { continue };
            let r = &self.resources[id];
            for (list, items) in &e.items.lists {
                let counts = match list {
                    List::Qb => true,
                    List::Data => r.name.eq_ignore_ascii_case("tgiann-inventory"),
                    List::Returned => {
                        r.name.eq_ignore_ascii_case("ox_inventory")
                            && matches!(e.rel.to_ascii_lowercase().as_str(), "data/items.lua" | "data/weapons.lua")
                    }
                };
                if !counts {
                    continue;
                }
                if e.items.computed {
                    return None;
                }
                let from = format!("{}/{}", r.name, e.rel);
                add(&mut index, items, &from);
                index.lists.push(from);
            }
        }
        let mut item_files: Vec<_> = self.item_files.values().collect();
        item_files.sort_by_key(|f| (!f.list, f.resource, f.rel.clone()));
        for f in item_files {
            let from = format!("{}/{}", self.resources[f.resource].name, f.rel);
            add(&mut index, &f.items, &from);
            if f.list {
                index.lists.push(from);
            }
        }
        if index.lists.is_empty() {
            return None;
        }
        for e in &files {
            let Some(id) = e.resource else { continue };
            let from = format!("{}/{} (registered at run time)", self.resources[id].name, e.rel);
            for name in &e.items.registered {
                index
                    .items
                    .entry(name.to_lowercase())
                    .or_insert_with(|| (Item { name: name.clone(), label: None, weight: None }, from.clone()));
            }
        }
        Some(index)
    }

    /// A file of the resource `file` is in defines the player item method
    /// `method` itself.
    pub fn defines_item_method(&self, file: &Path, method: &str) -> bool {
        let Some(id) = self.files.get(&key(file)).and_then(|e| e.resource) else { return false };
        self.resources[id]
            .files
            .iter()
            .any(|k| self.files.get(k).is_some_and(|e| e.items.defines.iter().any(|d| d == method)))
    }

    /// A resource named `name` (any case), or one that provides it, is in the
    /// workspace.
    pub fn has_resource(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.to_lowercase())
            || self.resources.iter().any(|r| r.manifest.provides.iter().any(|p| p.eq_ignore_ascii_case(name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sql_rows() {
        let items = sql_items(
            "INSERT INTO `items` (`name`, `label`, `weight`) VALUES\n ('bread', 'Bread', 1),\n ('water', \"Water, cold\", 2)\nON DUPLICATE KEY UPDATE x = 1;\ninsert ignore into items (label, name) values ('Fish', 'fish');\nINSERT INTO jobs (name) VALUES ('cop');",
        );
        let got: Vec<_> = items.iter().map(|i| (i.name.as_str(), i.label.as_deref(), i.weight)).collect();
        assert_eq!(
            got,
            [
                ("bread", Some("Bread"), Some(1.0)),
                ("water", Some("Water, cold"), Some(2.0)),
                ("fish", Some("Fish"), None)
            ]
        );
    }

    #[test]
    fn lua_lists() {
        let read = |text: &str| {
            let p = crate::parse(text);
            Facts::read(text, &p.syntax())
        };
        let f = read(
            "QBShared.Items = {\n ['bread'] = { ['name'] = 'bread', ['label'] = 'Bread', ['weight'] = 200 },\n water = { label = 'Water' },\n}\nQBShared.Items['extra'] = {}\n",
        );
        assert_eq!(f.lists.len(), 1);
        assert_eq!(f.lists[0].0, List::Qb);
        let names: Vec<_> = f.lists[0].1.iter().map(|i| (i.name.as_str(), i.label.as_deref(), i.weight)).collect();
        assert_eq!(names, [("bread", Some("Bread"), Some(200.0)), ("water", Some("Water"), None)]);
        assert_eq!(f.registered, ["extra"]);
        assert!(!f.computed);
        let f = read(
            "return {\n Weapons = { ['WEAPON_KNIFE'] = { label = 'Knife' } },\n Ammo = { ['ammo-9'] = { label = '9mm' } },\n}\n",
        );
        let names: Vec<_> = f.lists[0].1.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["WEAPON_KNIFE", "ammo-9"]);
        let f = read("local k = 'x'\nreturn { [k] = { label = 'X' } }\n");
        assert!(f.computed);
        let f = read(
            "QBCore.Functions.AddItem('pizza', { label = 'Pizza' })\nexports['qb-core']:AddItem('soda', {})\nQBCore.Functions.AddItems({ cake = {}, ['pie'] = {} })\n",
        );
        assert_eq!(f.registered, ["pizza", "soda", "cake", "pie"]);
        let f = read(
            "local Shop = {}\nShop.Functions.RemoveItem = function(n) return n end\nfunction self.addInventoryItem(n) end\nfunction Other.Thing() end\n",
        );
        assert_eq!(f.defines, ["RemoveItem", "addInventoryItem"]);
    }
}
