//! A resource's own `t` function over `<config>.langs.<lang> = { ... }`
//! tables (the tgiann layout), and the global functions that pass it a key.

use crate::workspace::locale::{ByLang, Keys, LangKeys, Nesting, add_lang, assignment, field_value, first_arg, index, is_name, merge_langs, table_keys};
use crate::manifest::FileSide;
use crate::workspace::Workspace;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::HashSet;

/// What one file adds to its resource's own translations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    /// `<x>.langs.<lang>` keys, and whether it writes such a table.
    langs: Keys,
    langs_found: bool,
    langs_by_lang: ByLang,
    /// Global functions: name, the side of an `if IsDuplicityVersion()` branch
    /// around it (`None`: the file's), and whether it passes its first
    /// parameter to `t` as the key.
    functions: Vec<(String, Option<FileSide>, bool)>,
}

static DEFAULT: Facts = Facts { langs: Some(Vec::new()), langs_found: false, langs_by_lang: Some(Vec::new()), functions: Vec::new() };

impl Facts {
    /// `None` when the file adds nothing (the default).
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        let mut f = DEFAULT.clone();
        if text.contains("langs") {
            f.langs = lang_keys(text, root, &mut f.langs_found, &mut f.langs_by_lang);
        }
        if text.contains("function") {
            t_wrappers(text, root, &mut f.functions);
        }
        (f != DEFAULT).then_some(f)
    }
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
    pub(super) keys: HashSet<String>,
    /// The keys of each language, when there are two or more and every
    /// language's name is written out; else empty.
    pub(super) by_lang: LangKeys,
    /// Global functions passing their first parameter to `t`, by the side they
    /// run on.
    wrappers: Vec<(String, FileSide)>,
}

impl OwnLang {
    /// Whether a call to the global `name` in a file of `side` gets a key
    /// first: `t`, or a wrapper that runs wherever the file does.
    pub(super) fn takes_key(&self, name: &str, side: FileSide) -> bool {
        name == "t"
            || self.wrappers.iter().any(|(n, s)| {
                n == name
                    && (matches!(s, FileSide::Shared | FileSide::Unknown) || (side != FileSide::Shared && *s == side))
            })
    }
}

/// The keys of the resource's own `t` (a global function a file of the
/// resource defines, or a file it imports from another resource defines:
/// tgiann-lib's `@tgiann-lib/lib/lang.lua`) and the functions passing a key
/// to it.
pub(super) fn own_lang(ws: &Workspace, id: usize) -> Option<OwnLang> {
    if !ws.defines_or_imports(id, "t") {
        return None;
    }
    let facts = ws.resource_facts_with_imports::<Facts>(id);
    let (mut keys, mut found) = (HashSet::new(), false);
    let mut defs = Vec::new();
    for (_, side, f) in &facts {
        let side = *side;
        let f = f.unwrap_or(&DEFAULT);
        keys.extend(f.langs.clone()?);
        found |= f.langs_found;
        defs.extend(f.functions.iter().map(|(n, s, p)| (n.as_str(), s.unwrap_or(side), *p)));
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
    let by_lang = merge_langs(facts.iter().map(|(_, _, f)| &f.unwrap_or(&DEFAULT).langs_by_lang));
    Some(OwnLang { keys, by_lang, wrappers })
}
