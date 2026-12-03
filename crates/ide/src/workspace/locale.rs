//! Translation keys a resource defines in Lua, for the missing-locale rules:
//! ESX (`Locales['en'] = { ... }`, or a `locales/*.lua` file that returns a
//! table: es_extended's `Translate` reads one of the two), qb-core
//! (`Locale:new({ phrases = ... })`, `Lang:extend(...)`, nested keys joined
//! with `.` as `Locale:extend` does) and a resource's own `t` function over
//! `<config>.langs.<lang> = { ... }` tables (the tgiann layout).
//!
//! Each file's facts are read once, with its summary. A reader that meets a
//! key it cannot know from the text (a computed key, a table built at run
//! time) marks the file, and the rule is then off for the resource: a key is
//! only reported when no file of the resource can hold it.

use super::Workspace;
use crate::api::Owner;
use crate::manifest::FileSide;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::{HashMap, HashSet};

/// Keys a reader found in one file; `None` when the file sets them in a way
/// the text does not show.
type Keys = Option<Vec<String>>;

/// The same keys by language; `None` when a language name is computed.
type ByLang = Option<Vec<(String, Vec<String>)>>;

/// Each language of a resource with its keys, sorted by language.
pub(super) type LangKeys = Vec<(String, HashSet<String>)>;

/// What one file adds to its resource's translations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    /// `Locales[<lang>] = { ... }` keys.
    esx: Keys,
    esx_by_lang: ByLang,
    /// The table the file returns at its top level (an ESX `locales/*.lua`):
    /// `Some(None)` when it returns something else.
    returned: Option<Keys>,
    /// `Locale:new` / `Lang:extend` phrase keys, and whether it makes a locale.
    qb: Keys,
    qb_new: bool,
    /// `<x>.langs.<lang>` keys, and whether it writes such a table.
    langs: Keys,
    langs_found: bool,
    langs_by_lang: ByLang,
    /// Global functions: name, the side of an `if IsDuplicityVersion()` branch
    /// around it (`None`: the file's), and whether it passes its first
    /// parameter to `t` as the key.
    functions: Vec<(String, Option<FileSide>, bool)>,
}

impl Default for Facts {
    fn default() -> Facts {
        Facts {
            esx: Some(Vec::new()),
            esx_by_lang: Some(Vec::new()),
            returned: None,
            qb: Some(Vec::new()),
            qb_new: false,
            langs: Some(Vec::new()),
            langs_found: false,
            langs_by_lang: Some(Vec::new()),
            functions: Vec::new(),
        }
    }
}

impl Facts {
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Facts {
        let mut f = Facts::default();
        if text.contains("Locales") {
            f.esx = esx_keys(text, root, &mut f.esx_by_lang);
        }
        if text.contains("return") {
            f.returned = returned_keys(text, root);
        }
        if text.contains("Locale") || text.contains("Lang") {
            f.qb = qb_keys(text, root, &mut f.qb_new);
        }
        if text.contains("langs") {
            f.langs = lang_keys(text, root, &mut f.langs_found, &mut f.langs_by_lang);
        }
        if text.contains("function") {
            t_wrappers(text, root, &mut f.functions);
        }
        f
    }
}

/// The text of a quoted string literal without escapes, else `None`.
pub(super) fn literal_string(text: &str, n: &SyntaxNode) -> Option<String> {
    let t = n.first_token().filter(|t| n.kind() == LITERAL_EXPR && t.kind() == STRING)?;
    crate::util::unquote(&text[t.text_range()]).filter(|v| !v.contains('\\')).map(str::to_string)
}

pub(super) fn is_name(text: &str, n: &SyntaxNode, name: &str) -> bool {
    n.kind() == NAME_EXPR && &text[n.text_range()] == name
}

/// `a.b` / `a['b']`: the base and the key (`None` for a computed key).
pub(super) fn index(text: &str, n: &SyntaxNode) -> Option<(SyntaxNode, Option<String>)> {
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
pub(super) fn field_value(field: &SyntaxNode) -> Option<SyntaxNode> {
    match field.kind() {
        FIELD_NAMED | FIELD_SET => field.children().next(),
        FIELD_INDEXED => field.children().nth(1),
        _ => None,
    }
}

/// Which keys of nested tables count.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Nesting {
    /// The table's own keys.
    Top,
    /// `key.sub` in place of a key whose value is a table (qb-core).
    Leaves,
    /// Both `key` and `key.sub` (a `t` may split a key at its dots).
    Both,
}

/// The string keys of a table constructor. Positional and number keys are
/// left out (a string lookup never finds them).
fn table_keys(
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
fn add_lang(by: &mut ByLang, lang: Option<String>, keys: Vec<String>) {
    match (by.as_mut(), lang) {
        (Some(list), Some(lang)) => list.push((lang, keys)),
        _ => *by = None,
    }
}

/// The targets and values of an assignment, side by side.
pub(super) fn assignment(n: &SyntaxNode) -> Option<(Vec<SyntaxNode>, Vec<SyntaxNode>)> {
    let targets = n.children().find(|c| c.kind() == VAR_LIST)?.children().collect();
    let values = n.children().find(|c| c.kind() == EXPR_LIST).map(|l| l.children().collect()).unwrap_or_default();
    Some((targets, values))
}

/// Whether `n` is `name` or an index chain starting at it.
fn rooted_at(text: &str, n: &SyntaxNode, name: &str) -> bool {
    let mut cur = n.clone();
    while cur.kind() == INDEX_EXPR {
        let Some(base) = cur.first_child() else { return false };
        cur = base;
    }
    is_name(text, &cur, name)
}

/// ESX: the keys of `Locales[<lang>] = { ... }`, also by language in `by`.
fn esx_keys(text: &str, root: &SyntaxNode, by: &mut ByLang) -> Keys {
    let mut out = Vec::new();
    for n in root.descendants() {
        match n.kind() {
            COMPOUND_ASSIGN_STAT if n.first_child().is_some_and(|t| rooted_at(text, &t, "Locales")) => return None,
            ASSIGN_STAT => {
                let Some((targets, values)) = assignment(&n) else { continue };
                for (i, t) in targets.iter().enumerate() {
                    if is_name(text, t, "Locales") {
                        return None;
                    }
                    let Some((base, lang)) = index(text, t) else { continue };
                    if is_name(text, &base, "Locales") {
                        let mut keys = Vec::new();
                        table_keys(
                            text,
                            values.get(i).filter(|v| v.kind() == TABLE_EXPR)?,
                            Nesting::Top,
                            None,
                            &mut keys,
                        )?;
                        out.extend(keys.iter().cloned());
                        add_lang(by, lang, keys);
                    } else if rooted_at(text, t, "Locales") {
                        return None;
                    }
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// The keys of a table the file returns at its top level.
fn returned_keys(text: &str, root: &SyntaxNode) -> Option<Keys> {
    let block = root.children().find(|c| c.kind() == BLOCK)?;
    let ret = block.children().find(|c| c.kind() == RETURN_STAT)?;
    let value = ret.children().find(|c| c.kind() == EXPR_LIST).and_then(|l| l.first_child());
    let mut out = Vec::new();
    Some(
        value
            .filter(|v| v.kind() == TABLE_EXPR)
            .and_then(|v| table_keys(text, &v, Nesting::Top, None, &mut out))
            .map(|()| out),
    )
}

/// The method name and receiver of `recv:name(...)`.
fn method(n: &SyntaxNode) -> Option<(SyntaxNode, String)> {
    if n.kind() != METHOD_CALL_EXPR {
        return None;
    }
    let mut tokens = n.children_with_tokens().filter_map(|e| e.into_token());
    tokens.find(|t| t.kind() == COLON)?;
    Some((n.first_child()?, tokens.find(|t| t.kind() == NAME)?.text().to_string()))
}

fn first_arg(call: &SyntaxNode) -> Option<SyntaxNode> {
    call.children().find(|c| c.kind() == ARG_LIST)?.children().next()
}

/// qb-core: the phrases of each `Locale:new { phrases = ... }` and
/// `Lang:extend(...)` / `Lang:replace(...)`; `found` when the file makes a
/// locale.
fn qb_keys(text: &str, root: &SyntaxNode, found: &mut bool) -> Keys {
    // Tables bound to a name in the file, for `phrases = Translations`; `None`
    // marks a name also given something else.
    let mut tables: HashMap<String, Option<Vec<SyntaxNode>>> = HashMap::new();
    let mut bind = |name: String, v: Option<&SyntaxNode>| {
        let e = tables.entry(name).or_insert_with(|| Some(Vec::new()));
        match (e.as_mut(), v.filter(|v| v.kind() == TABLE_EXPR)) {
            (Some(list), Some(v)) => list.push(v.clone()),
            _ => *e = None,
        }
    };
    for n in root.descendants() {
        match n.kind() {
            LOCAL_STAT => {
                let values: Vec<SyntaxNode> =
                    n.children().find(|c| c.kind() == EXPR_LIST).map(|l| l.children().collect()).unwrap_or_default();
                for (i, name) in n.children().filter(|c| c.kind() == LOCAL_NAME).enumerate() {
                    let name = name.children_with_tokens().find(|e| e.kind() == NAME).and_then(|e| e.into_token());
                    bind(name.map(|t| t.text().to_string()).unwrap_or_default(), values.get(i));
                }
            }
            ASSIGN_STAT => {
                let Some((targets, values)) = assignment(&n) else { continue };
                for (i, t) in targets.iter().enumerate().filter(|(_, t)| t.kind() == NAME_EXPR) {
                    bind(text[t.text_range()].to_string(), values.get(i));
                }
            }
            _ => {}
        }
    }
    let phrases = |v: &SyntaxNode, out: &mut Vec<String>| -> Option<()> {
        match v.kind() {
            TABLE_EXPR => table_keys(text, v, Nesting::Leaves, None, out),
            NAME_EXPR => {
                for t in tables.get(&text[v.text_range()])?.as_ref()? {
                    table_keys(text, t, Nesting::Leaves, None, out)?;
                }
                Some(())
            }
            _ => None,
        }
    };
    let mut out = Vec::new();
    for n in root.descendants() {
        let Some((recv, name)) = method(&n) else { continue };
        if is_name(text, &recv, "Locale") && name == "new" {
            *found = true;
            let opts = first_arg(&n).filter(|a| a.kind() == TABLE_EXPR)?;
            for field in opts.children().filter(|f| f.kind() == FIELD_NAMED) {
                let key = field.children_with_tokens().find(|e| e.kind() == NAME).and_then(|e| e.into_token());
                if key.is_some_and(|k| k.text() == "phrases") {
                    phrases(&field_value(&field)?, &mut out)?;
                }
            }
        } else if matches!(name.as_str(), "extend" | "replace") && is_name(text, &recv, "Lang") {
            phrases(&first_arg(&n)?, &mut out)?;
        }
    }
    Some(out)
}

/// `<x>.langs.<lang> = { ... }`, `<x>.langs = { <lang> = { ... } }` and
/// `<x>.langs.<lang>.<key> = v`; `found` when the file writes one.
fn lang_keys(text: &str, root: &SyntaxNode, found: &mut bool, by: &mut ByLang) -> Keys {
    let mut out = Vec::new();
    let is_langs = |n: &SyntaxNode| index(text, n).is_some_and(|(_, k)| k.as_deref() == Some("langs"));
    for n in root.descendants().filter(|n| n.kind() == ASSIGN_STAT) {
        let Some((targets, values)) = assignment(&n) else { continue };
        for (i, t) in targets.iter().enumerate() {
            let Some((base, key)) = index(text, t) else { continue };
            let value = values.get(i).filter(|v| v.kind() == TABLE_EXPR);
            if key.as_deref() == Some("langs") {
                *found = true;
                for field in value?.children() {
                    let mut keys = Vec::new();
                    table_keys(
                        text,
                        &field_value(&field).filter(|v| v.kind() == TABLE_EXPR)?,
                        Nesting::Both,
                        None,
                        &mut keys,
                    )?;
                    out.extend(keys.iter().cloned());
                    let lang = field.children_with_tokens().find(|e| e.kind() == NAME).map(|e| e.to_string());
                    add_lang(by, lang, keys);
                }
            } else if is_langs(&base) {
                *found = true;
                let mut keys = Vec::new();
                table_keys(text, value?, Nesting::Both, None, &mut keys)?;
                out.extend(keys.iter().cloned());
                add_lang(by, key, keys);
            } else if let Some((_, lang)) = index(text, &base).filter(|(b, _)| is_langs(b)) {
                *found = true;
                out.push(key.clone()?);
                add_lang(by, lang, vec![key?]);
            }
        }
    }
    Some(out)
}

/// The side an `if IsDuplicityVersion()` / `if not IsDuplicityVersion()`
/// branch around `n` gives it, if any.
fn branch_side(text: &str, n: &SyntaxNode) -> Option<FileSide> {
    for a in n.ancestors() {
        let Some(parent) = a.parent() else { break };
        let (stat, inverted) = match parent.kind() {
            IF_STAT if a.kind() == BLOCK => (parent, false),
            ELSE_CLAUSE => match parent.parent() {
                Some(stat) if stat.kind() == IF_STAT && !stat.children().any(|c| c.kind() == ELSEIF_CLAUSE) => {
                    (stat, true)
                }
                _ => continue,
            },
            _ => continue,
        };
        let cond: String =
            stat.first_child().map(|c| text[c.text_range()].split_whitespace().collect()).unwrap_or_default();
        let server = match cond.as_str() {
            "IsDuplicityVersion()" => true,
            "notIsDuplicityVersion()" => false,
            _ => continue,
        };
        return Some(if server != inverted { FileSide::Server } else { FileSide::Client });
    }
    None
}

/// Every global `function name(...)` of the file, and whether it passes its
/// first parameter straight to `t` as the key
/// (`function Notify(msg, ...) notif(t(msg, ...)) end`).
fn t_wrappers(text: &str, root: &SyntaxNode, out: &mut Vec<(String, Option<FileSide>, bool)>) {
    for f in root.descendants().filter(|n| n.kind() == FUNCTION_STAT) {
        let Some(name) = f.children().find(|c| c.kind() == FUNC_NAME) else { continue };
        let name = text[name.text_range()].trim();
        if name.contains(['.', ':']) {
            continue;
        }
        let Some(body) = f.children().find(|c| c.kind() == FUNC_BODY) else { continue };
        let first = body
            .children()
            .find(|c| c.kind() == PARAM_LIST)
            .and_then(|l| l.children().next())
            .map(|p| text[p.text_range()].trim().to_string())
            .filter(|p| p != "...");
        let passes = first.is_some_and(|p| {
            body.descendants().any(|c| {
                c.kind() == CALL_EXPR
                    && c.first_child().is_some_and(|callee| is_name(text, &callee, "t"))
                    && first_arg(&c).is_some_and(|a| is_name(text, &a, &p))
            })
        });
        out.push((name.to_string(), branch_side(text, &f), passes));
    }
}

/// Whether code of the two sides can run in the same VM.
fn overlap(a: FileSide, b: FileSide) -> bool {
    matches!(a, FileSide::Shared | FileSide::Unknown) || matches!(b, FileSide::Shared | FileSide::Unknown) || a == b
}

/// The keys of a resource's own `t` and the functions that pass a key to it.
pub(super) struct OwnLang {
    pub keys: HashSet<String>,
    /// The keys of each language, when there are two or more and every
    /// language's name is written out; else empty.
    pub by_lang: LangKeys,
    /// Global functions passing their first parameter to `t`, by the side they
    /// run on.
    wrappers: Vec<(String, FileSide)>,
}

impl OwnLang {
    /// Whether a call to the global `name` in a file of `side` gets a key
    /// first: `t`, or a wrapper that runs wherever the file does.
    pub fn takes_key(&self, name: &str, side: FileSide) -> bool {
        name == "t"
            || self.wrappers.iter().any(|(n, s)| {
                n == name
                    && (matches!(s, FileSide::Shared | FileSide::Unknown) || (side != FileSide::Shared && *s == side))
            })
    }
}

/// Merges the languages of a resource's files; empty with fewer than two
/// languages or when a file computes a language's name.
fn merge_langs<'a>(lists: impl Iterator<Item = &'a ByLang>) -> LangKeys {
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
pub(super) fn lacking<'a>(by_lang: &'a [(String, HashSet<String>)], key: &str) -> Vec<&'a str> {
    by_lang.iter().filter(|(_, keys)| !keys.contains(key)).map(|(l, _)| l.as_str()).collect()
}

impl Workspace {
    fn loads(&self, id: usize, entry: &str) -> bool {
        self.resources[id].manifest.entries.iter().any(|e| e.value.eq_ignore_ascii_case(entry))
    }

    /// Whether a file of the resource defines the global `name`.
    fn defines(&self, id: usize, name: &str) -> bool {
        self.entries(id)
            .any(|e| e.api.defs.iter().any(|d| d.path.is_empty() && matches!(&d.owner, Owner::Global(n) if n == name)))
    }

    fn entries(&self, id: usize) -> impl Iterator<Item = &super::FileEntry> {
        self.resources[id].files.iter().filter_map(|f| self.files.get(f))
    }

    /// Every ESX translation key of the resource, when it loads
    /// `@es_extended/locale.lua` and does not define the functions itself, and
    /// the keys of each language (empty with fewer than two, or when a
    /// language's name is computed). A `locales/<lang>.lua` that returns a
    /// table is that language.
    pub(super) fn esx_locale_keys(&self, id: usize) -> Option<(HashSet<String>, LangKeys)> {
        if !self.loads(id, "@es_extended/locale.lua")
            || ["_U", "_", "Translate", "TranslateCap"].iter().any(|n| self.defines(id, n))
        {
            return None;
        }
        let mut keys = HashSet::new();
        for e in self.entries(id) {
            keys.extend(e.locale.esx.clone()?);
            if e.rel.to_lowercase().starts_with("locales/")
                && let Some(returned) = &e.locale.returned
            {
                keys.extend(returned.clone()?);
            }
        }
        let lists: Vec<ByLang> = self
            .entries(id)
            .map(|e| {
                let mut list = e.locale.esx_by_lang.clone()?;
                if e.rel.to_lowercase().starts_with("locales/")
                    && let Some(Some(returned)) = &e.locale.returned
                {
                    let file = e.rel.rsplit('/').next().unwrap_or_default();
                    list.push((file.rsplit_once('.').map_or(file, |(s, _)| s).to_string(), returned.clone()));
                }
                Some(list)
            })
            .collect();
        (!keys.is_empty()).then(|| (keys, merge_langs(lists.iter())))
    }

    /// Every qb-core phrase key of the resource, when it loads
    /// `@qb-core/shared/locale.lua` and makes a locale.
    pub(super) fn qb_locale_keys(&self, id: usize) -> Option<HashSet<String>> {
        if !self.loads(id, "@qb-core/shared/locale.lua") || self.defines(id, "Locale") {
            return None;
        }
        let (mut keys, mut found) = (HashSet::new(), false);
        for e in self.entries(id) {
            keys.extend(e.locale.qb.clone()?);
            found |= e.locale.qb_new;
        }
        found.then_some(keys)
    }

    /// The keys of the resource's own `t` (a global function a file of the
    /// resource defines) and the functions passing a key to it.
    pub(super) fn own_lang(&self, id: usize) -> Option<OwnLang> {
        if !self.defines(id, "t") {
            return None;
        }
        let (mut keys, mut found) = (HashSet::new(), false);
        let mut defs = Vec::new();
        for e in self.entries(id) {
            keys.extend(e.locale.langs.clone()?);
            found |= e.locale.langs_found;
            defs.extend(e.locale.functions.iter().map(|(n, s, p)| (n.as_str(), s.unwrap_or(e.side), *p)));
        }
        if !found {
            return None;
        }
        // A name counts on a side only when no definition that also runs there skips `t`.
        let wrappers = defs
            .iter()
            .filter(|(name, side, passes)| {
                *passes && !defs.iter().any(|(n, d, p)| n == name && !p && overlap(*d, *side))
            })
            .map(|(n, s, _)| (n.to_string(), *s))
            .collect();
        let by_lang = merge_langs(self.entries(id).map(|e| &e.locale.langs_by_lang));
        Some(OwnLang { keys, by_lang, wrappers })
    }
}
