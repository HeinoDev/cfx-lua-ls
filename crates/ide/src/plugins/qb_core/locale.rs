//! qb-core translations: `Locale:new({ phrases = ... })`, `Lang:extend(...)`,
//! nested keys joined with `.` as `Locale:extend` does.

use crate::workspace::locale::{Keys, Nesting, assignment, field_value, first_arg, is_name, method, table_keys};
use crate::workspace::Workspace;
use cfx_lua_syntax::{SyntaxKind::*, SyntaxNode};
use std::collections::{HashMap, HashSet};

/// What one file adds to its resource's qb-core phrases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    /// `Locale:new` / `Lang:extend` phrase keys, and whether it makes a locale.
    qb: Keys,
    qb_new: bool,
}

static DEFAULT: Facts = Facts { qb: Some(Vec::new()), qb_new: false };

impl Facts {
    /// `None` when the file adds nothing (the default).
    pub(super) fn read(text: &str, root: &SyntaxNode) -> Option<Facts> {
        let mut f = DEFAULT.clone();
        if text.contains("Locale") || text.contains("Lang") {
            f.qb = qb_keys(text, root, &mut f.qb_new);
        }
        (f != DEFAULT).then_some(f)
    }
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

/// Every qb-core phrase key of the resource, when it loads
/// `@qb-core/shared/locale.lua` and makes a locale.
pub(super) fn locale_keys(ws: &Workspace, id: usize) -> Option<HashSet<String>> {
    if !ws.loads(id, "@qb-core/shared/locale.lua") || ws.defines(id, "Locale") {
        return None;
    }
    let (mut keys, mut found) = (HashSet::new(), false);
    for (_, _, f) in ws.resource_facts::<Facts>(id) {
        let f = f.unwrap_or(&DEFAULT);
        keys.extend(f.qb.clone()?);
        found |= f.qb_new;
    }
    found.then_some(keys)
}
