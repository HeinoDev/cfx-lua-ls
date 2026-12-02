//! Lua 5.5 (FiveM for GTA V Enhanced moved to it on 3 December 2026; Legacy and
//! RedM stay on 5.4): code that runs on 5.4 but does not compile, or behaves
//! differently, on 5.5. The manual's "Incompatibilities in the Language" and
//! Cfx's announcement; the fourth item there, a chain of more than 15 `__call`
//! metamethods, cannot be seen in the source.

use super::{Fix, Linter};
use crate::library::Game;
use crate::names::{Access, DeclKind, Target};
use crate::{LuaVersion, TextRange};
use super::Severity;
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxToken;

pub(super) fn run(l: &mut Linter) {
    if l.ctx.game == Game::Rdr3 {
        return;
    }
    if l.enabled("fivem/lua55-global-name") && l.text.contains("global") {
        global_names(l);
    }
    if l.enabled("fivem/lua55-for-variable") {
        for_variables(l);
    }
    if l.enabled("fivem/lua55-nil-error") && l.text.contains("error") {
        nil_errors(l);
    }
}

/// `global` is a reserved word on FiveM's 5.5 (built without
/// `LUA_COMPAT_GLOBAL`): no local, parameter, field, method, table key or label
/// may be called `global`. A string key (`t["global"]`) still works.
fn global_names(l: &mut Linter) {
    let tokens: Vec<SyntaxToken> = l
        .root
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| t.kind() == NAME && t.text() == "global")
        .collect();
    for t in tokens {
        let r = t.text_range();
        let prev = t.prev_token().into_iter().flat_map(|p| std::iter::successors(Some(p), |p| p.prev_token())).find(|p| !p.kind().is_trivia());
        let parent = t.parent().map(|p| p.kind());
        // `t.global` -> `t["global"]`, `{ global = 1 }` -> `{ ["global"] = 1 }`.
        let fix = match (parent, prev.as_ref().map(SyntaxToken::kind)) {
            (Some(INDEX_EXPR), Some(DOT)) => {
                let dot = prev.as_ref().expect("dot").text_range();
                Some(Fix { title: "Use [\"global\"]".into(), edits: vec![(TextRange::new(dot.start(), r.end()), "[\"global\"]".into())] })
            }
            (Some(FIELD_NAMED), _) => Some(Fix { title: "Use [\"global\"]".into(), edits: vec![(r, "[\"global\"]".into())] }),
            _ => None,
        };
        let msg = "`global` is a reserved word in Lua 5.5: this stops compiling on FiveM for GTA V Enhanced. Rename it, or use a string key (`[\"global\"]`).";
        push(l, "fivem/lua55-global-name", r, msg.into(), fix);
    }
}

/// The control variable of a `for` (a numeric loop's variable, a generic
/// loop's first name) is read only in 5.5, also from a closure inside the loop.
fn for_variables(l: &mut Linter) {
    let names = l.names;
    let mut control = vec![false; names.decls.len()];
    let mut last_owner = None;
    for (i, d) in names.decls.iter().enumerate() {
        if d.kind == DeclKind::ForVar && last_owner != Some(d.owner) {
            control[i] = true;
            last_owner = Some(d.owner);
        }
    }
    let writes: Vec<(TextRange, String)> = names
        .refs
        .iter()
        .filter(|r| matches!(r.access, Access::Write | Access::ReadWrite))
        .filter_map(|r| match r.target {
            Target::Decl(i) if control[i] => Some((r.range, names.decls[i].name.clone())),
            _ => None,
        })
        .collect();
    for (range, name) in writes {
        let msg = format!("Lua 5.5 makes the loop variable `{name}` read only: this stops compiling on FiveM for GTA V Enhanced. Copy it first (`local {name} = {name}` at the top of the loop body) and change the copy.");
        push(l, "fivem/lua55-for-variable", range, msg, None);
    }
}

/// Read as Lua 5.5 (`runtime.version`), the file does not compile: an error
/// unless the rule's level is configured.
fn push(l: &mut Linter, code: &'static str, range: TextRange, message: String, fix: Option<Fix>) {
    if l.ctx.config.lua_version == LuaVersion::Lua55 {
        let before = l.out.len();
        l.push_level(code, range, message, Severity::Error, None);
        if let (Some(fix), Some(found)) = (fix, l.out.get_mut(before)) {
            found.fix = Some(fix);
        }
        return;
    }
    match fix {
        Some(fix) => l.push_fix(code, range, message, fix),
        None => l.push(code, range, message),
    }
}

/// `error()` / `error(nil)`: 5.5 raises a string message in place of the nil,
/// so a `pcall` caller that checks for a nil error sees a string.
fn nil_errors(l: &mut Linter) {
    let calls: Vec<TextRange> = l
        .root
        .descendants()
        .filter(|n| n.kind() == CALL_EXPR)
        .filter(|call| call.first_child().is_some_and(|c| l.is_global_name(&c) && l.src(c.text_range()).trim() == "error"))
        .filter(|call| {
            let Some(args) = call.children().find(|c| c.kind() == ARG_LIST) else { return false };
            let mut values = args.children();
            match (values.next(), values.next()) {
                (None, _) => true,
                (Some(v), None) => l.src(v.text_range()).trim() == "nil",
                _ => false,
            }
        })
        .map(|call| call.text_range())
        .collect();
    for r in calls {
        l.push("fivem/lua55-nil-error", r, "Lua 5.5 replaces a nil error value with a string message (FiveM for GTA V Enhanced): a `pcall` caller sees `false, \"<message>\"`, not `false, nil`.");
    }
}
