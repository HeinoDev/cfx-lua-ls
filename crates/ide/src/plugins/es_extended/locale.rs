//! ESX translations: `Locales['en'] = { ... }`, or a `locales/*.lua` file
//! that returns a table (es_extended's `Translate` reads one of the two).

use crate::workspace::locale::{ByLang, Keys, LangKeys, Nesting, add_lang, assignment, index, is_name, merge_langs, rooted_at, table_keys};
use crate::workspace::Workspace;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::HashSet;

/// What one file adds to its resource's ESX translations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    /// `Locales[<lang>] = { ... }` keys.
    esx: Keys,
    esx_by_lang: ByLang,
    /// The table the file returns at its top level (an ESX `locales/*.lua`):
    /// `Some(None)` when it returns something else.
    returned: Option<Keys>,
}

static DEFAULT: Facts = Facts { esx: Some(Vec::new()), esx_by_lang: Some(Vec::new()), returned: None };

impl Facts {
    /// `None` when the file adds nothing (the default).
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        let mut f = DEFAULT.clone();
        if text.contains("Locales") {
            f.esx = esx_keys(text, root, &mut f.esx_by_lang);
        }
        if text.contains("return") {
            f.returned = returned_keys(text, root);
        }
        (f != DEFAULT).then_some(f)
    }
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

/// Every ESX translation key of the resource, when it loads
/// `@es_extended/locale.lua` and does not define the functions itself, and
/// the keys of each language (empty with fewer than two, or when a
/// language's name is computed). A `locales/<lang>.lua` that returns a
/// table is that language.
pub(super) fn locale_keys(ws: &Workspace, id: usize) -> Option<(HashSet<String>, LangKeys)> {
    if !ws.loads(id, "@es_extended/locale.lua")
        || ["_U", "_", "Translate", "TranslateCap"].iter().any(|n| ws.defines(id, n))
    {
        return None;
    }
    let mut keys = HashSet::new();
    for (rel, _, f) in ws.resource_facts::<Facts>(id) {
        let f = f.unwrap_or(&DEFAULT);
        keys.extend(f.esx.clone()?);
        if rel.to_lowercase().starts_with("locales/")
            && let Some(returned) = &f.returned
        {
            keys.extend(returned.clone()?);
        }
    }
    let lists: Vec<ByLang> = ws
        .resource_facts::<Facts>(id)
        .map(|(rel, _, f)| {
            let f = f.unwrap_or(&DEFAULT);
            let mut list = f.esx_by_lang.clone()?;
            if rel.to_lowercase().starts_with("locales/")
                && let Some(Some(returned)) = &f.returned
            {
                let file = rel.rsplit('/').next().unwrap_or_default();
                list.push((file.rsplit_once('.').map_or(file, |(s, _)| s).to_string(), returned.clone()));
            }
            Some(list)
        })
        .collect();
    (!keys.is_empty()).then(|| (keys, merge_langs(lists.iter())))
}
