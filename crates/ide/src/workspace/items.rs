//! Inventory items: the lists the plugins read (`Plugin::item_lists`,
//! `Plugin::item_files`, a JSON plugin's `itemLists`), the items ESX
//! resources insert with SQL, and the
//! player item methods a resource defines itself. `fivem/unknown-item`
//! checks the names item calls give against them.

use super::locale::{assignment, field_value, index, literal_string};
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

/// What one Lua file says about items the core reads itself.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Facts {
    /// Player item methods the file defines itself (`self.Functions.AddItem =
    /// function`, `function self.addInventoryItem(...)`): in its resource such
    /// calls are the resource's own.
    defines: Vec<String>,
}

/// The methods `defines` looks for (`Plugin::item_methods`).
fn methods() -> impl Iterator<Item = &'static str> {
    crate::plugins::ALL.iter().flat_map(|p| p.item_methods().iter().copied())
}

/// `name` may be defined in the text: `name = function` or `function ...name(`.
fn defined_here(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(i, _)| {
        let after = text[i + name.len()..].trim_start();
        let line = text[..i].rsplit('\n').next().unwrap_or_default();
        after.strip_prefix('=').is_some_and(|a| a.trim_start().starts_with("function"))
            || (after.starts_with('(') && line.trim_start().starts_with("function"))
    })
}

/// A field's string key: a name, or a quoted string (`None` when computed,
/// `Some(None)` for a positional or number key).
pub(crate) fn field_key(text: &str, field: &SyntaxNode) -> Option<Option<String>> {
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
pub(crate) fn entries(text: &str, table: &SyntaxNode, out: &mut Vec<Item>) -> Option<()> {
    for field in table.children() {
        let Some(value) = field_value(&field).filter(|v| v.kind() == TABLE_EXPR) else { continue };
        let Some(name) = field_key(text, &field)? else { continue };
        let (label, weight) = details(text, &value);
        out.push(Item { name, label, weight });
    }
    Some(())
}

/// The first argument of a call, a quoted string.
pub(crate) fn first_string(text: &str, call: &SyntaxNode) -> Option<String> {
    let args = call.children().find(|c| c.kind() == ARG_LIST)?;
    literal_string(text, &args.children().next()?)
}

impl Facts {
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Facts {
        let mut f = Facts::default();
        if methods().any(|m| defined_here(text, m)) {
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
                if let Some(name) = name.filter(|m| methods().any(|x| x == m) && !f.defines.contains(m)) {
                    f.defines.push(name);
                }
            }
        }
        f
    }
}

/// Who reads an item file.
#[derive(Debug, Clone, PartialEq)]
enum Reader {
    /// A built-in plugin's own list (its place in `plugins::ALL`).
    Plugin(usize),
    /// A list a JSON plugin names (`itemLists`).
    User(crate::plugin::ListSource),
    /// An SQL file that inserts items.
    Sql,
}

/// Items a JSON, SQL or Lua file defines, read from the file itself.
#[derive(Debug, Clone)]
pub(super) struct ItemFile {
    resource: usize,
    rel: String,
    reader: Reader,
    items: Vec<Item>,
    /// The list has a key the text does not show, or is not where its plugin
    /// says: no index.
    computed: bool,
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

/// The items of a file's text, and whether its list has a key the text does
/// not show.
fn read_items(text: &str, reader: &Reader) -> Option<(Vec<Item>, bool)> {
    match reader {
        Reader::Plugin(p) => crate::plugins::ALL[*p].read_item_file(text).map(|i| (i, false)),
        // A list the plugin names but the text does not show (or shows empty,
        // filled later by code) turns the rule off rather than report every name.
        Reader::User(source) => Some(user_list(text, source).filter(|(items, _)| !items.is_empty()).unwrap_or((Vec::new(), true))),
        Reader::Sql => Some((sql_items(text), false)),
    }
}

/// A JSON label: a string, or one per language (`en` first).
fn json_label(r: &serde_json::Value) -> Option<String> {
    let l = r.get("label")?;
    l.as_str()
        .or_else(|| l.get("en").and_then(|e| e.as_str()))
        .or_else(|| l.as_object()?.values().find_map(|e| e.as_str()))
        .map(str::to_string)
}

/// The list a JSON plugin names in a file (`itemLists`).
fn user_list(text: &str, source: &crate::plugin::ListSource) -> Option<(Vec<Item>, bool)> {
    use crate::plugin::ListSource;
    match source {
        ListSource::Json(path) => {
            let whole: serde_json::Value = serde_json::from_str(text).ok()?;
            let mut v = &whole;
            for k in path.split('.').filter(|k| !k.is_empty()) {
                v = v.get(k)?;
            }
            let item = |name: &str, r: &serde_json::Value| Item {
                name: name.to_string(),
                label: json_label(r),
                weight: r.get("weight").and_then(|w| w.as_f64()),
            };
            let items = match v {
                serde_json::Value::Object(m) => m.iter().map(|(n, r)| item(n, r)).collect(),
                serde_json::Value::Array(a) => a.iter().map(|r| Some(item(r.get("name")?.as_str()?, r))).collect::<Option<Vec<_>>>()?,
                _ => return None,
            };
            Some((items, false))
        }
        ListSource::Lua(table) => {
            let parse = crate::parse(text);
            let root = parse.syntax();
            let value = match table {
                None => root
                    .children()
                    .find(|c| c.kind() == BLOCK)?
                    .children()
                    .filter(|c| c.kind() == RETURN_STAT)
                    .last()?
                    .children()
                    .find(|c| c.kind() == EXPR_LIST)?
                    .first_child()?,
                Some(name) => root.descendants().filter(|n| n.kind() == ASSIGN_STAT).find_map(|n| {
                    let (targets, values) = assignment(&n)?;
                    let at = targets.iter().position(|t| text[t.text_range()].split_whitespace().collect::<String>() == *name)?;
                    values.get(at).cloned()
                })?,
            };
            if value.kind() != TABLE_EXPR {
                return None;
            }
            let mut items = Vec::new();
            let ok = entries(text, &value, &mut items);
            Some((items, ok.is_none()))
        }
    }
}

/// Every item name of the workspace (lower case), with where it is defined.
#[derive(Debug, Default)]
pub struct ItemIndex {
    pub items: HashMap<String, (Item, String)>,
    /// The inventory lists read, as `resource/file`.
    pub lists: Vec<String>,
}

/// The item lists the plugins read from the workspace's files
/// (`Plugin::item_lists`).
#[derive(Default)]
pub(crate) struct ItemLists<'a> {
    /// (file, `resource/file`, items) of each list.
    pub(crate) lists: Vec<(&'a Path, String, &'a [Item])>,
    /// (file, `resource/file`, names) registered at run time.
    pub(crate) registered: Vec<(&'a Path, String, &'a [String])>,
    /// A list has a key the text does not show: no index.
    pub(crate) computed: bool,
}

impl Workspace {
    /// Reads the item files of resources `ids` (at scan): the inventories' own
    /// lists (`Plugin::item_files`) and the `.sql` files the scan found.
    pub(super) fn read_item_files(&mut self, ids: &[usize], sql: &[PathBuf]) {
        let mut wanted: Vec<(usize, String, Reader)> = Vec::new();
        for &id in ids {
            let r = &self.resources[id];
            for (p, plugin) in crate::plugins::ALL.iter().enumerate() {
                for f in plugin.item_files(&r.name) {
                    if r.root.join(f).is_file() {
                        wanted.push((id, f.to_string(), Reader::Plugin(p)));
                    }
                }
            }
            for l in self.plugins.data.item_lists.get(&r.name.to_lowercase()).into_iter().flatten() {
                if r.root.join(&l.file).is_file() {
                    wanted.push((id, l.file.clone(), Reader::User(l.source.clone())));
                }
            }
        }
        for p in sql {
            if let Some((id, rel)) = self.resource_of(p).filter(|(id, _)| ids.contains(id)) {
                wanted.push((id, rel, Reader::Sql));
            }
        }
        let read: Vec<ItemFile> = {
            use rayon::prelude::*;
            wanted
                .into_par_iter()
                .filter_map(|(resource, rel, reader)| {
                    let text = std::fs::read_to_string(self.resources[resource].root.join(&rel)).ok()?;
                    let (items, computed) = read_items(&text, &reader)?;
                    (reader != Reader::Sql || !items.is_empty()).then_some(ItemFile { resource, rel, reader, items, computed })
                })
                .collect()
        };
        for f in read {
            let path = self.resources[f.resource].root.join(&f.rel);
            self.item_files.insert(key(&path), f);
        }
        self.item_index = Default::default();
    }

    /// The JSON plugins changed: their lists read again.
    pub(super) fn reread_user_lists(&mut self) {
        self.item_files.retain(|_, f| !matches!(f.reader, Reader::User(_)));
        let ids: Vec<usize> = (0..self.resources.len()).collect();
        self.read_item_files(&ids, &[]);
    }

    /// Who reads `rel` of resource `resource` as an item file, if anyone.
    fn list_reader(&self, resource: usize, rel: &str) -> Option<Reader> {
        let name = &self.resources[resource].name;
        if let Some(p) = crate::plugins::ALL.iter().position(|p| p.item_files(name).iter().any(|f| f.eq_ignore_ascii_case(rel))) {
            return Some(Reader::Plugin(p));
        }
        let lists = self.plugins.data.item_lists.get(&name.to_lowercase());
        if let Some(l) = lists.into_iter().flatten().find(|l| l.file.eq_ignore_ascii_case(rel)) {
            return Some(Reader::User(l.source.clone()));
        }
        rel.to_ascii_lowercase().ends_with(".sql").then_some(Reader::Sql)
    }

    /// A JSON or SQL file created, changed (`exists`) or deleted; `true` when the
    /// items changed.
    pub fn update_item_file(&mut self, path: &Path, exists: bool) -> bool {
        let text = if exists { std::fs::read_to_string(path).ok() } else { None };
        self.update_item_text(path, text.as_deref())
    }

    /// An item file's text (`None`: deleted), from the disk or the editor;
    /// `true` when the items changed.
    pub(super) fn update_item_text(&mut self, path: &Path, text: Option<&str>) -> bool {
        let Some((resource, rel)) = self.resource_of(path) else { return false };
        let Some(reader) = self.list_reader(resource, &rel) else { return false };
        let read = text.and_then(|t| read_items(t, &reader));
        let k = key(path);
        let changed = match read.filter(|(items, _)| reader != Reader::Sql || !items.is_empty()) {
            Some((items, computed)) => {
                let new = ItemFile { resource, rel, reader, items, computed };
                let same = self.item_files.get(&k).is_some_and(|old| old.items == new.items && old.computed == new.computed);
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
        let mut lists = ItemLists::default();
        for p in crate::plugins::ALL {
            p.item_lists(self, &mut lists);
        }
        if lists.computed || self.item_files.values().any(|f| f.computed) {
            return None;
        }
        // In file order, as the files sort; one file's lists in plugin order.
        lists.lists.sort_by(|a, b| a.0.cmp(b.0));
        for (_, from, items) in &lists.lists {
            add(&mut index, items, from);
            index.lists.push(from.clone());
        }
        let mut item_files: Vec<_> = self.item_files.values().collect();
        item_files.sort_by_key(|f| (f.reader == Reader::Sql, f.resource, f.rel.clone()));
        for f in item_files {
            let from = format!("{}/{}", self.resources[f.resource].name, f.rel);
            add(&mut index, &f.items, &from);
            if f.reader != Reader::Sql {
                index.lists.push(from);
            }
        }
        if index.lists.is_empty() {
            return None;
        }
        lists.registered.sort_by(|a, b| a.0.cmp(b.0));
        for (_, from, names) in &lists.registered {
            let from = format!("{from} (registered at run time)");
            for name in names.iter() {
                index
                    .items
                    .entry(name.to_lowercase())
                    .or_insert_with(|| (Item { name: name.clone(), label: None, weight: None }, from.clone()));
            }
        }
        Some(index)
    }

    /// The files of the workspace's resources with a plugin's facts of each:
    /// path, resource name, path relative to the resource, facts.
    pub(crate) fn resource_file_facts<T: 'static>(&self) -> impl Iterator<Item = (&Path, &str, &str, &T)> {
        self.files.values().filter_map(|e| {
            let id = e.resource?;
            let facts = e.facts.get::<T>()?;
            Some((e.path.as_path(), self.resources[id].name.as_str(), e.rel.as_str(), facts))
        })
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
    fn defined_methods() {
        let text = "local Shop = {}\nShop.Functions.RemoveItem = function(n) return n end\nfunction self.addInventoryItem(n) end\nfunction Other.Thing() end\n";
        let p = crate::parse(text);
        assert_eq!(Facts::read(text, &p.syntax()).defines, ["RemoveItem", "addInventoryItem"]);
    }
}
