//! Helpers for the plugins' translation readers (ESX, qb-core, a resource's
//! own `t`): table keys, languages, the resource's files.
//!
//! Each file's facts are read once, with its summary (`Plugin::file_facts`).
//! A reader that meets a key it cannot know from the text (a computed key, a
//! table built at run time) marks the file, and the rule is then off for the
//! resource: a key is only reported when no file of the resource can hold it.

use super::Workspace;
use super::query::Cx;
use crate::api::Owner;
use crate::manifest::FileSide;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::{HashMap, HashSet};

/// Keys a reader found in one file; `None` when the file sets them in a way
/// the text does not show.
pub(crate) type Keys = Option<Vec<String>>;

/// The same keys by language; `None` when a language name is computed.
pub(crate) type ByLang = Option<Vec<(String, Vec<String>)>>;

/// Each language of a resource with its keys, sorted by language.
pub(crate) type LangKeys = Vec<(String, HashSet<String>)>;

/// The text of a quoted string literal without escapes, else `None`.
pub(crate) fn literal_string(text: &str, n: &SyntaxNode) -> Option<String> {
    let t = n.first_token().filter(|t| n.kind() == LITERAL_EXPR && t.kind() == STRING)?;
    crate::util::unquote(&text[t.text_range()]).filter(|v| !v.contains('\\')).map(str::to_string)
}

pub(crate) fn is_name(text: &str, n: &SyntaxNode, name: &str) -> bool {
    n.kind() == NAME_EXPR && &text[n.text_range()] == name
}

/// `a.b` / `a['b']`: the base and the key (`None` for a computed key).
pub(crate) fn index(text: &str, n: &SyntaxNode) -> Option<(SyntaxNode, Option<String>)> {
    if n.kind() != INDEX_EXPR {
        return None;
    }
    let base = n.first_child()?;
    if let Some(name) = crate::lint::field_name(n) {
        return Some((base, Some(name.text().to_string())));
    }
    let key = n.children().nth(1)?;
    Some((base, literal_string(text, &key)))
}

/// The expression a field gives its key.
pub(crate) fn field_value(field: &SyntaxNode) -> Option<SyntaxNode> {
    match field.kind() {
        FIELD_NAMED | FIELD_SET => field.children().next(),
        FIELD_INDEXED => field.children().nth(1),
        _ => None,
    }
}

/// Which keys of nested tables count.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Nesting {
    /// The table's own keys.
    Top,
    /// `key.sub` in place of a key whose value is a table (qb-core).
    Leaves,
    /// Both `key` and `key.sub` (a `t` may split a key at its dots).
    Both,
}

/// The string keys of a table constructor. Positional and number keys are
/// left out (a string lookup never finds them).
pub(crate) fn table_keys(
    text: &str,
    table: &SyntaxNode,
    nested: Nesting,
    prefix: Option<&str>,
    out: &mut Vec<String>,
) -> Option<()> {
    for field in table.children() {
        let key = match field.kind() {
            FIELD_NAMED | FIELD_SET => {
                field.children_with_tokens().find(|e| e.kind() == NAME)?.as_token()?.text().to_string()
            }
            FIELD_INDEXED => {
                let k = field.children().next()?;
                if k.kind() == LITERAL_EXPR && k.first_token().is_some_and(|t| t.kind() == NUMBER) {
                    continue;
                }
                literal_string(text, &k)?
            }
            _ => continue,
        };
        let full = prefix.map_or_else(|| key.clone(), |p| format!("{p}.{key}"));
        match field_value(&field) {
            Some(v) if nested != Nesting::Top && v.kind() == TABLE_EXPR => {
                if nested == Nesting::Both {
                    out.push(full.clone());
                }
                table_keys(text, &v, nested, Some(&full), out)?;
            }
            _ => out.push(full),
        }
    }
    Some(())
}

/// Adds a language's keys to `by`; a computed language name turns it to `None`.
pub(crate) fn add_lang(by: &mut ByLang, lang: Option<String>, keys: Vec<String>) {
    match (by.as_mut(), lang) {
        (Some(list), Some(lang)) => list.push((lang, keys)),
        _ => *by = None,
    }
}

/// The targets and values of an assignment, side by side.
pub(crate) fn assignment(n: &SyntaxNode) -> Option<(Vec<SyntaxNode>, Vec<SyntaxNode>)> {
    let targets = n.children().find(|c| c.kind() == VAR_LIST)?.children().collect();
    let values = n.children().find(|c| c.kind() == EXPR_LIST).map(|l| l.children().collect()).unwrap_or_default();
    Some((targets, values))
}

/// Whether `n` is `name` or an index chain starting at it.
pub(crate) fn rooted_at(text: &str, n: &SyntaxNode, name: &str) -> bool {
    let mut cur = n.clone();
    while cur.kind() == INDEX_EXPR {
        let Some(base) = cur.first_child() else { return false };
        cur = base;
    }
    is_name(text, &cur, name)
}

/// The method name and receiver of `recv:name(...)`.
pub(crate) fn method(n: &SyntaxNode) -> Option<(SyntaxNode, String)> {
    if n.kind() != METHOD_CALL_EXPR {
        return None;
    }
    let mut tokens = n.children_with_tokens().filter_map(|e| e.into_token());
    tokens.find(|t| t.kind() == COLON)?;
    Some((n.first_child()?, tokens.find(|t| t.kind() == NAME)?.text().to_string()))
}

pub(crate) fn first_arg(call: &SyntaxNode) -> Option<SyntaxNode> {
    call.children().find(|c| c.kind() == ARG_LIST)?.children().next()
}

/// Merges the languages of a resource's files; empty with fewer than two
/// languages or when a file computes a language's name.
pub(crate) fn merge_langs<'a>(lists: impl Iterator<Item = &'a ByLang>) -> LangKeys {
    let mut by: HashMap<String, HashSet<String>> = HashMap::new();
    for list in lists {
        let Some(list) = list else { return Vec::new() };
        for (lang, keys) in list {
            by.entry(lang.clone()).or_default().extend(keys.iter().cloned());
        }
    }
    let mut out: LangKeys = by.into_iter().collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    if out.len() < 2 { Vec::new() } else { out }
}

/// The languages of `by_lang` that lack `key` (a key some language has).
pub(crate) fn lacking<'a>(by_lang: &'a [(String, HashSet<String>)], key: &str) -> Vec<&'a str> {
    by_lang.iter().filter(|(_, keys)| !keys.contains(key)).map(|(l, _)| l.as_str()).collect()
}

/// A key some languages have and others lack: the `code` lint's message, with
/// `shows` (`<lang>` filled in) as what a player of the first lacking language sees.
pub(crate) fn lacking_message(by_lang: &[(String, HashSet<String>)], key: &str, code: &'static str, shows: &str) -> Option<(&'static str, String)> {
    let langs = lacking(by_lang, key);
    (!langs.is_empty()).then(|| {
        let named = langs.iter().take(4).map(|l| format!("`{l}`")).collect::<Vec<_>>().join(", ");
        let more = if langs.len() > 4 { format!(" and {} more", langs.len() - 4) } else { String::new() };
        let first = langs[0];
        let shows = shows.replace("<lang>", first);
        (code, format!("`{key}` is missing from {named}{more}; other languages of the resource have it. With `{first}` chosen it shows as {shows}."))
    })
}

impl Workspace {
    /// Whether the resource's manifest loads `entry` (`@es_extended/locale.lua`).
    pub(crate) fn loads(&self, id: usize, entry: &str) -> bool {
        self.resources[id].manifest.entries.iter().any(|e| e.value.eq_ignore_ascii_case(entry))
    }

    /// Whether a file of the resource defines the global `name`.
    pub(crate) fn defines(&self, id: usize, name: &str) -> bool {
        self.entries(id)
            .any(|e| e.api.defs.iter().any(|d| d.path.is_empty() && matches!(&d.owner, Owner::Global(n) if n == name)))
    }

    /// Whether a file of the resource, or a file it imports from another
    /// resource of the workspace (`@res/file.lua`), defines the global `name`.
    pub(crate) fn defines_or_imports(&self, id: usize, name: &str) -> bool {
        let defines = |e: &super::FileEntry| {
            e.api.defs.iter().any(|d| d.path.is_empty() && matches!(&d.owner, Owner::Global(n) if n == name))
        };
        self.entries(id).any(defines) || self.imported_files(id).into_iter().any(|(e, _)| defines(e))
    }

    /// The files the resource's manifest imports from other resources of the
    /// workspace (`@res/file.lua`, a glob too), each with the side of the list
    /// that names it; escrow files are left out.
    fn imported_files(&self, id: usize) -> Vec<(&super::FileEntry, FileSide)> {
        let m = &self.resources[id].manifest;
        let mut out = Vec::new();
        for (list, side) in [(&m.shared, FileSide::Shared), (&m.client, FileSide::Client), (&m.server, FileSide::Server)] {
            for entry in list.iter().filter(|p| p.starts_with('@')) {
                let Some((res, file)) = entry[1..].split_once('/') else { continue };
                let Some(&other) = self.by_name.get(&res.to_lowercase()).filter(|&&o| o != id) else { continue };
                if file.contains('*') {
                    out.extend(
                        self.entries(other)
                            .filter(|e| !e.escrow && crate::manifest::glob(file, &e.rel))
                            .map(|e| (e, side)),
                    );
                } else if let Some(e) =
                    self.files.get(&super::key(&self.resources[other].root.join(file))).filter(|e| !e.escrow)
                {
                    out.push((e, side));
                }
            }
        }
        out
    }

    /// [`Self::resource_facts`], then the files the resource imports from
    /// other resources (`@res/file.lua`), with the side of the manifest list
    /// that loads them; their path keeps the `@res/` prefix.
    pub(crate) fn resource_facts_with_imports<T: 'static>(&self, id: usize) -> Vec<(String, FileSide, Option<&T>)> {
        let mut out: Vec<_> = self.resource_facts::<T>(id).map(|(rel, side, f)| (rel.to_string(), side, f)).collect();
        for (e, side) in self.imported_files(id) {
            let res = e.resource.map(|r| self.resources[r].name.as_str()).unwrap_or_default();
            out.push((format!("@{res}/{}", e.rel), side, e.facts.get::<T>()));
        }
        out
    }

    /// The resource of a file the missing-locale rules look at: listed by its
    /// manifest, not escrow, and not imported by another resource
    /// (`@res/file.lua`), where the loading resource's files would count.
    pub(crate) fn locale_resource(&self, cx: &Cx) -> Option<usize> {
        let id = cx.res?;
        let r = &self.resources[id];
        if r.escrow || r.manifest.dynamic || matches!(cx.side, FileSide::Unknown) {
            return None;
        }
        let rel = &self.files.get(cx.file.as_str())?.rel;
        let import = format!("@{}/{}", r.name, rel).to_lowercase();
        if self.resources.iter().any(|o| o.manifest.entries.iter().any(|e| e.value.to_lowercase() == import)) {
            return None;
        }
        Some(id)
    }

    /// The resource's folder.
    pub(crate) fn resource_root(&self, id: usize) -> &std::path::Path {
        &self.resources[id].root
    }

    /// The paths of the resource's Lua files.
    pub(crate) fn resource_paths(&self, id: usize) -> impl Iterator<Item = &std::path::Path> {
        self.entries(id).map(|e| e.path.as_path())
    }

    fn entries(&self, id: usize) -> impl Iterator<Item = &super::FileEntry> {
        self.resources[id].files.iter().filter_map(|f| self.files.get(f))
    }

    /// The resource's files with a plugin's facts of each (`None`: the
    /// plugin read nothing there, its default): path relative to the
    /// resource, side, facts.
    pub(crate) fn resource_facts<T: 'static>(&self, id: usize) -> impl Iterator<Item = (&str, FileSide, Option<&T>)> {
        self.entries(id).map(|e| (e.rel.as_str(), e.side, e.facts.get::<T>()))
    }
}
