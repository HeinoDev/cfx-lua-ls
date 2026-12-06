//! FiveM rules (`docs/RULES.md`, "FiveM API").

use super::{Fix, Frame, Linter, Tag, is_yield};
use crate::library::{Game, Origin, Side, library};
use crate::manifest::FileSide;
use crate::names::{Access, Target};
use crate::util::trimmed;
use crate::TextRange;
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::{SyntaxNode, SyntaxToken};

/// The name a call reaches: `x:addMoney()`, `x.addMoney()`, `exports.ox_inventory:AddItem()`.
fn called_name(call: &SyntaxNode) -> Option<String> {
    let tok = match call.kind() {
        METHOD_CALL_EXPR => crate::api::method_name(call)?,
        CALL_EXPR => super::field_name(&call.first_child().filter(|c| c.kind() == INDEX_EXPR)?)?,
        _ => return None,
    };
    Some(tok.text().to_string())
}

/// A server net event handler (`RegisterNetEvent(name, fn)`, or
/// `AddEventHandler(name, fn)` for a name the file registers as a net event, or
/// ai-lib's `aiLib.onClientEvent` / `aiLib.onClientCallback`, whose first
/// parameter is the sender's id) passing one of its parameters, read nowhere
/// before, straight into a money, item, weapon, job or permission call.
fn unchecked_net_arg(l: &mut Linter, func: &SyntaxNode) {
    if l.ctx.side != FileSide::Server {
        return;
    }
    let Some(call) = func.parent().filter(|p| p.kind() == ARG_LIST).and_then(|a| a.parent()) else { return };
    let callee = l.callee(&call);
    // A plugin's handler (`netHandlers`): its gate may check the sender, a rate
    // or an ace, never the arguments.
    let handler = callee.as_deref().and_then(|c| l.ctx.plugins.data.net_handlers.get(c)).copied();
    let net = match callee.as_deref() {
        Some("RegisterNetEvent" | "RegisterServerEvent") => true,
        _ if handler.is_some() => true,
        Some("AddEventHandler") => {
            let name = Linter::args(&call).first().filter(|a| a.kind() == LITERAL_EXPR).map(|a| l.src(a.text_range()).trim().to_string());
            name.is_some_and(|n| {
                let n = crate::util::unquote(&n).unwrap_or_default().to_string();
                l.root.descendants().filter(|c| c.kind() == CALL_EXPR).any(|c| {
                    matches!(l.callee(&c).as_deref(), Some("RegisterNetEvent" | "RegisterServerEvent"))
                        && Linter::args(&c)
                            .first()
                            .and_then(|a| a.first_token())
                            .and_then(|t| crate::util::unquote(t.text()).map(str::to_string))
                            .is_some_and(|x| x == n)
                })
            })
        }
        _ => false,
    };
    if !net {
        return;
    }
    let Some(params) = func.children().find(|c| c.kind() == FUNC_BODY).and_then(|b| b.children().find(|c| c.kind() == PARAM_LIST)) else { return };
    let prange = params.text_range();
    let decls: Vec<usize> = l
        .names
        .decls
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == crate::names::DeclKind::Param && prange.contains_range(d.range))
        .map(|(i, _)| i)
        .skip(usize::from(handler.is_some_and(|h| h.sender_first)))
        .collect();
    if decls.is_empty() {
        return;
    }
    let mut found = Vec::new();
    for c in func.descendants().filter(|c| matches!(c.kind(), CALL_EXPR | METHOD_CALL_EXPR)) {
        let Some(name) = called_name(&c) else { continue };
        // Money, item, weapon, job and permission setters: the plugins' `netArgSinks`.
        if !l.ctx.plugins.data.net_arg_sinks.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        // `setJob(name, grade, onDuty)`: the duty flag is the player's own choice.
        let checked = if name.eq_ignore_ascii_case("setjob") { 2 } else { usize::MAX };
        for arg in Linter::args(&c).into_iter().take(checked).filter(|a| a.kind() == NAME_EXPR) {
            let Some(tok) = arg.first_token() else { continue };
            let Some(r) = l.names.refs.iter().find(|r| r.range == tok.text_range()) else { continue };
            let Target::Decl(d) = r.target else { continue };
            if !decls.contains(&d) {
                continue;
            }
            // Read before (a check, a conversion, a lookup): left alone.
            let earlier = l.names.refs.iter().any(|o| o.target == Target::Decl(d) && o.range.start() < c.text_range().start());
            if !earlier {
                found.push((arg.text_range(), l.names.decls[d].name.clone(), name.clone()));
            }
        }
    }
    for (range, param, call) in found {
        l.push(
            "fivem/unchecked-net-arg",
            range,
            format!("`{param}` comes from the client and goes into `{call}` unchecked: validate it on the server first (type, range, ownership)."),
        );
    }
}

/// A function passed to `RegisterNetEvent` / `AddEventHandler`: the global
/// `source` is the event's sender until the handler first yields.
pub(super) fn is_event_handler(l: &Linter, body: &SyntaxNode) -> bool {
    let Some(func) = body.parent().filter(|p| p.kind() == FUNCTION_EXPR) else { return false };
    let Some(call) = func.parent().filter(|p| p.kind() == ARG_LIST).and_then(|a| a.parent()) else { return false };
    l.callee(&call).is_some_and(|p| matches!(p.as_str(), "RegisterNetEvent" | "AddEventHandler" | "RegisterServerEvent"))
}

pub(super) fn token(l: &mut Linter, t: &SyntaxToken) {
    if t.kind() == HASH_STRING {
        let s = l.src(t.text_range());
        let inner = s.trim_matches('`');
        let fix = Fix { title: format!("Use joaat(\"{inner}\")"), edits: vec![(t.text_range(), format!("joaat(\"{inner}\")"))] };
        l.push_fix("fivem/backtick-hash", t.text_range(), format!("Write hashes with `joaat(\"{inner}\")` instead of a backtick string."), fix);
    }
}

pub(super) fn node(l: &mut Linter, n: &SyntaxNode) {
    match n.kind() {
        CALL_EXPR => {
            call(l, n);
            sql_concatenation(l, n);
        }
        METHOD_CALL_EXPR => sql_concatenation(l, n),
        NAME_EXPR => {
            if l.src(n.text_range()) == "source"
                && l.is_global_name(n)
                && let Some((handler, yielded)) = l.function()
                && *handler
                && *yielded
            {
                l.push(
                    "fivem/source-after-wait",
                    n.text_range(),
                    "`source` is no longer the event's sender after a `Wait` or other yield in a handler: copy it to a local on the handler's first line (`local src = source`).",
                );
            }
        }
        WHILE_STAT | REPEAT_STAT => loop_without_wait(l, n),
        FUNCTION_EXPR => unchecked_net_arg(l, n),
        BINARY_EXPR => {
            let op = n.children_with_tokens().filter_map(|e| e.into_token()).find(|t| matches!(t.kind(), EQ2 | NEQ));
            // `data.weaponType == 2725352035` in a `weaponDamageEvent` handler: the
            // game sends that hash unsigned.
            if op.is_some() && !n.children().any(|c| unsigned_event_field(l, &c)) {
                for operand in n.children() {
                    unsigned_hash(l, &operand);
                }
            }
        }
        FIELD_INDEXED => {
            if let Some(key) = n.children().next() {
                unsigned_hash(l, &key);
            }
        }
        _ => {}
    }
}

fn call(l: &mut Linter, call: &SyntaxNode) {
    let Some(path) = l.callee(call) else { return };
    let Some(callee) = call.first_child() else { return };
    let callee_r = callee.text_range();
    let args = Linter::args(call);
    match path.as_str() {
        "GetHashKey" => {
            let fix = Fix { title: "Use joaat".into(), edits: vec![(callee_r, "joaat".into())] };
            l.push_fix("fivem/gethashkey", callee_r, "`joaat(x)` is the Lua hash function; `GetHashKey` is a native call.", fix);
        }
        "Citizen.Wait" | "Citizen.CreateThread" | "Citizen.SetTimeout" => {
            let short = path.trim_start_matches("Citizen.").to_string();
            let fix = Fix { title: format!("Use {short}"), edits: vec![(callee_r, short.clone())] };
            l.push_fix("fivem/citizen-prefix", callee_r, format!("`{short}` is the same function without the `Citizen.` lookup."), fix);
        }
        "GetDistanceBetweenCoords" | "Vdist" | "Vdist2" => {
            l.push(
                "fivem/native-distance",
                callee_r,
                format!("`{path}` is a native call; vector math is faster: `#(a - b)` (or `#(a.xy - b.xy)` without the height)."),
            );
        }
        "GetPlayerPed" => {
            if args.len() == 1 && l.src(args[0].text_range()).trim() == "-1" {
                let with = l.ctx.active.plugins().find_map(|p| p.local_ped(l.ctx)).unwrap_or("PlayerPedId()");
                let r = call.text_range();
                let fix = Fix { title: format!("Use {with}"), edits: vec![(r, with.into())] };
                l.push_fix("fivem/getplayerped-self", r, format!("`GetPlayerPed(-1)` is the local player's ped: use `{with}`."), fix);
            }
        }
        "PlayerPedId" | "PlayerId" if !l.ctx.active.plugins().any(|p| p.covers_native(&path)) => {
            let finite = l.frames.last().map(|f| match f {
                Frame::Loop { finite } => *finite,
                Frame::Function { .. } => false,
            });
            if finite == Some(true) {
                l.push(
                    "fivem/invariant-native-in-loop",
                    call.text_range(),
                    format!("`{path}()` returns the same value on every iteration: call it once before the loop."),
                );
            }
        }
        _ => {}
    }
    sandbox(l, &path, call, &args);
    wrong_side(l, &path, callee_r, call);
    renamed_native(l, &path, callee_r);
    enhanced_native(l, &path, callee_r, call);
    native_arg_types(l, &path, &args);
}

/// param-type-mismatch on a native: a string or a function given for an
/// integer, number or boolean parameter. FiveM's Lua bridge
/// (citizen-scripting-lua LuaScriptNatives.cpp) passes a string as its address
/// (the typed parsers: `1`, `0.0`, `true`) and stops on a function. Tables pass
/// their `__data`, nil and booleans pass as 0 / 1, so those are left alone; a
/// vector fills several parameters, so the check stops at one.
fn native_arg_types(l: &mut Linter, path: &str, args: &[SyntaxNode]) {
    if path.contains('.') || own_global(l, path) {
        return;
    }
    let lib = library();
    let items: Vec<_> = lib.get(path).iter().filter(|i| i.origin == Origin::Native && i.function && (i.game == Game::Any || i.game == l.ctx.game)).collect();
    let [item] = items[..] else { return };
    let doc = lib.doc(item);
    // The whole type of the `---@param` line (a hash is `integer | string`).
    let full = |name: &str| {
        doc.lines().find_map(|line| {
            let rest = line.trim().strip_prefix("@param")?.trim_start();
            let (n, ty) = rest.split_once(char::is_whitespace)?;
            (n.trim_end_matches('?') == name).then(|| ty.trim().to_string())
        })
    };
    for (arg, (name, _)) in args.iter().zip(lib.params(item)) {
        if arg.kind() == VARARG_EXPR {
            return;
        }
        let ty = full(&name);
        // A value of unknown type on a number parameter may be a vector that
        // fills the coordinates from there; a vector's `.x` is not.
        let Some(kinds) = l.types().value_kinds(arg) else {
            let component = arg.kind() == INDEX_EXPR && matches!(l.src(arg.text_range()).rsplit('.').next().map(str::trim), Some("x" | "y" | "z" | "w"));
            if component || ty.as_deref() != Some("number") {
                continue;
            }
            return;
        };
        if kinds.contains(&"vector") {
            return;
        }
        let Some(want) = ty.as_deref().filter(|t| matches!(*t, "integer" | "number" | "boolean")) else { continue };
        // A name: only a local never written after its declaration (the flow
        // type of one changed in a closure is not sure).
        let fixed = arg.kind() != NAME_EXPR
            || l.names.refs.iter().find(|r| r.range == arg.text_range()).is_some_and(|r| match r.target {
                Target::Decl(d) => !l.names.refs.iter().any(|w| w.target == Target::Decl(d) && w.access == Access::Write),
                Target::Global => false,
            });
        let set: Vec<&str> = kinds.into_iter().filter(|k| *k != "nil").collect();
        if fixed && !set.is_empty() && set.iter().all(|k| matches!(*k, "string" | "function")) {
            let got = set.join("|");
            let name = name.trim_end_matches('?');
            l.push("param-type-mismatch", arg.text_range(), format!("Cannot assign `{got}` to parameter `{want}` (`{name}` of the native `{path}`)."));
        }
    }
}

/// The file defines a global of that name itself (a wrapper or a stub), or
/// another file it sees does.
fn own_global(l: &Linter, path: &str) -> bool {
    (l.ctx.defined_elsewhere)(path) || l.names.refs.iter().any(|r| r.target == Target::Global && r.access == Access::Write && l.src(r.range) == path)
}

/// fivem/renamed-native: a native called by an old name (or its `N_0x` hash
/// name) that docs.fivem.net lists as an alias. FiveM still defines it.
fn renamed_native(l: &mut Linter, path: &str, range: TextRange) {
    if l.ctx.game == Game::Rdr3 || path.contains('.') {
        return;
    }
    let Some(new) = crate::library::native_facts().renamed.get(path) else { return };
    if own_global(l, path) {
        return;
    }
    let message = if path.starts_with("N_0x") {
        format!("`{path}` is a native's hash name; its name is `{new}`.")
    } else {
        format!("`{path}` is an old name of `{new}` (docs.fivem.net); FiveM still accepts it.")
    };
    let fix = Fix { title: format!("Use {new}"), edits: vec![(range, new.clone())] };
    l.push_full("fivem/renamed-native", range, message, Some(Tag::Deprecated), Some(fix));
}

/// Whether a call runs only after a check for FiveM for GTA V Enhanced: inside
/// an `if` / `and` whose condition reads `IsGameEnhancedVersion()` (client), the
/// `gamename` convar (server, as txAdmin does) or a name the file sets from
/// one, or after an `if <check> then return end` in a block around it.
fn enhanced_guarded(l: &Linter, call: &SyntaxNode) -> bool {
    let base = |t: &str| t.contains("IsGameEnhancedVersion") || t.contains("gamename");
    // Names the file sets from a check (`local isGen9 = GetConvar('gamename', '') == 'gta5enhanced'`,
    // `function IsEnhanced() return IsGameEnhancedVersion() end`).
    let mut flags: Vec<String> = Vec::new();
    for n in l.root.descendants().filter(|n| matches!(n.kind(), LOCAL_STAT | ASSIGN_STAT | FUNCTION_STAT | LOCAL_FUNCTION_STAT)) {
        if !base(l.src(n.text_range())) {
            continue;
        }
        let head = match n.kind() {
            LOCAL_STAT | ASSIGN_STAT => n.first_child().map(|c| l.src(c.text_range()).to_string()),
            _ => n.children().find(|c| matches!(c.kind(), FUNC_NAME | LOCAL_NAME | NAME_EXPR)).map(|c| l.src(c.text_range()).to_string()),
        };
        if let Some(h) = head {
            flags.extend(h.split(',').map(|s| s.trim().trim_start_matches("local ").to_string()).filter(|s| !s.is_empty()));
        }
    }
    let check = |t: &str| base(t) || flags.iter().any(|f| t.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.' || c == ':')).any(|w| w == f));
    let cond = |n: &SyntaxNode| n.children().find(|c| c.kind() != BLOCK).is_some_and(|c| check(l.src(c.text_range())));
    let mut node = call.clone();
    while let Some(parent) = node.parent() {
        match parent.kind() {
            IF_STAT | ELSEIF_CLAUSE if node.kind() == BLOCK && cond(&parent) => return true,
            BINARY_EXPR if parent.first_child().is_some_and(|left| left != node && check(l.src(left.text_range()))) => return true,
            BLOCK => {
                // `if not IsGameEnhancedVersion() then return end` before the call.
                for stat in parent.children().take_while(|s| s.text_range().end() <= node.text_range().start()) {
                    if stat.kind() == IF_STAT && cond(&stat) && stat.descendants().any(|d| d.kind() == RETURN_STAT) {
                        return true;
                    }
                }
            }
            _ => {}
        }
        node = parent;
    }
    false
}

/// fivem/enhanced-only-native: a native docs.fivem.net marks "only works in
/// FiveM for GTA V Enhanced" in a resource whose manifest also lists Legacy
/// (`gta5`, `common`) and no check for Enhanced around the call.
fn enhanced_native(l: &mut Linter, path: &str, range: TextRange, call: &SyntaxNode) {
    let Some(builds) = l.ctx.gta_builds.filter(|b| b.legacy) else { return };
    if path.contains('.') || own_global(l, path) {
        return;
    }
    // A server one in a file that may run on the client calls the GTA V
    // client native of that name, if there is one (`SetVehicleEngineHealth`).
    match crate::library::native_facts().enhanced.get(path) {
        None => return,
        Some(Side::Server) if l.ctx.side != FileSide::Server => return,
        Some(Side::Client) if l.ctx.side == FileSide::Server => return,
        _ => {}
    }
    let message = if !builds.enhanced {
        format!("`{path}` only works in FiveM for GTA V Enhanced, and fxmanifest.lua lists only Legacy (`gta5`): add `gta5enhanced` to `games`, or do not call it.")
    } else if enhanced_guarded(l, call) {
        return;
    } else {
        format!("`{path}` only works in FiveM for GTA V Enhanced, and fxmanifest.lua also lists Legacy (`gta5`): call it after `IsGameEnhancedVersion()` (client) or `GetConvar('gamename', '') == 'gta5enhanced'` (server).")
    };
    l.push("fivem/enhanced-only-native", range, message);
}

/// The operands of a `..` chain, left to right (parentheses opened).
fn concat_operands(e: &SyntaxNode, out: &mut Vec<SyntaxNode>) {
    let concat = e.kind() == BINARY_EXPR && e.children_with_tokens().filter_map(|x| x.into_token()).any(|t| t.kind() == DOT2);
    match e.kind() {
        _ if concat => e.children().for_each(|c| concat_operands(&c, out)),
        PAREN_EXPR if e.first_child().is_some_and(|c| c.kind() == BINARY_EXPR) => {
            let before = out.len();
            concat_operands(&e.first_child().unwrap(), out);
            // `(a + b)` is one number, not a chain.
            if out.len() == before + 1 {
                out.truncate(before);
                out.push(e.clone());
            }
        }
        _ => out.push(e.clone()),
    }
}

/// Whether SQL text ending in `sql` expects a value next: after a comparison,
/// inside a quoted string, or inside a `VALUES (` / `IN (` list. A table or
/// column name (`FROM `, `SELECT a, `, `INSERT INTO t (`) is not a value.
fn sql_value_position(sql: &str) -> bool {
    let upper = sql.to_uppercase();
    let t = upper.trim_end();
    for q in ['\'', '"'] {
        if t.matches(q).count() % 2 == 1 {
            return true;
        }
    }
    if t.ends_with('=') || t.ends_with('<') || t.ends_with('>') || t.ends_with(" LIKE") {
        return true;
    }
    if t.ends_with('(') || t.ends_with(',') {
        // The innermost open parenthesis and the word before it.
        let mut depth = 0i32;
        for (i, c) in t.char_indices().rev() {
            match c {
                ')' => depth += 1,
                '(' if depth > 0 => depth -= 1,
                '(' => {
                    let word = t[..i].trim_end().rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
                    return matches!(word, "VALUES" | "VALUE" | "IN");
                }
                _ => {}
            }
        }
    }
    false
}

/// security/sql-concatenation: a value joined into the query string of a
/// database call (`'... WHERE id = ' .. id`) instead of passed as a `?`
/// parameter. The plugins say which calls take a query (`Plugin::sql_query`).
fn sql_concatenation(l: &mut Linter, call: &SyntaxNode) {
    let Some(query) = crate::plugins::ALL.iter().find_map(|p| p.sql_query(l, call)) else { return };
    let mut operands = Vec::new();
    concat_operands(&query, &mut operands);
    if operands.len() < 2 {
        return;
    }
    let mut sql = String::new();
    // Operands already used as a name (`SET ` .. col .. ` = ` .. col .. ` + 1`).
    let mut names: Vec<String> = Vec::new();
    for (i, op) in operands.iter().enumerate() {
        if let Some(s) = literal_str(l, op) {
            sql.push_str(&s);
            continue;
        }
        let text = l.src(op.text_range()).to_string();
        // `IN (` .. list .. `)`: a list built in code, almost always `?, ?, ?`.
        let alone_in_parens = sql.trim_end().ends_with('(')
            && operands.get(i + 1).and_then(|n| literal_str(l, n)).is_some_and(|n| n.trim_start().starts_with(')'));
        let numeric = match op.kind() {
            LITERAL_EXPR => true,
            UNARY_EXPR => op.first_token().is_some_and(|t| matches!(t.kind(), HASH | MINUS)),
            BINARY_EXPR | PAREN_EXPR => true,
            CALL_EXPR => l.callee(op).is_some_and(|p| {
                matches!(p.as_str(), "tonumber" | "math.floor" | "math.ceil" | "math.abs" | "math.min" | "math.max" | "os.time" | "table.concat" | "string.rep")
            }),
            // `('?, '):rep(n)`: placeholders.
            METHOD_CALL_EXPR => crate::api::method_name(op).is_some_and(|m| m.text() == "rep"),
            _ => false,
        };
        if !sql_value_position(&sql) {
            names.push(text);
        } else if !numeric && !alone_in_parens && !names.contains(&text) {
            l.push(
                "security/sql-concatenation",
                op.text_range(),
                "A value is joined into the SQL text: pass it as a `?` parameter instead (`'... WHERE id = ?', { id }`), or a quote in it changes the query.",
            );
        }
        sql.push_str(" x ");
    }
}

/// A string literal's contents.
fn literal_str(l: &Linter, expr: &SyntaxNode) -> Option<String> {
    let t = expr.first_token().filter(|t| t.kind() == STRING && expr.kind() == LITERAL_EXPR)?;
    let s = l.src(t.text_range());
    crate::util::unquote(s).map(str::to_string)
}

/// FiveM's Lua sandbox (docs.fivem.net/docs/developers/sandbox): blocked calls,
/// the `ls` / `dir`-only `io.popen`, no `..` in paths, no writes into another
/// resource without `add_filesystem_permission`, `io.readdir` returns a handle,
/// `os.setlocale` cannot change the locale.
fn sandbox(l: &mut Linter, path: &str, call: &SyntaxNode, args: &[SyntaxNode]) {
    let r = call.text_range();
    match path {
        "os.execute" | "io.tmpfile" => {
            l.push("fivem/sandbox-blocked", r, format!("`{path}` is blocked by the FiveM sandbox (error 13, Permission denied)."));
        }
        "io.popen" => {
            if let Some(cmd) = args.first().and_then(|a| literal_str(l, a)) {
                let first = cmd.split_whitespace().next().unwrap_or("");
                if !matches!(first, "ls" | "dir") {
                    l.push("fivem/sandbox-blocked", r, "The FiveM sandbox only runs emulated `ls` and `dir` through `io.popen`.");
                }
            }
        }
        "os.setlocale" if !args.is_empty() => {
            l.push("fivem/sandbox-setlocale", r, "`os.setlocale` cannot change the locale in FiveM; it only returns the current one.");
        }
        "pairs" | "ipairs" if args.first().and_then(|a| l.callee(a)).as_deref() == Some("io.readdir") => {
            l.push(
                "fivem/readdir-pairs",
                r,
                "`io.readdir` returns a directory handle, not a table: iterate it with `for name in dir:lines() do`.",
            );
        }
        _ => {}
    }
    // Paths of file functions: the first argument, except `SaveResourceFile(resource, file, ...)`.
    let file_arg = match path {
        "io.open" | "io.lines" | "io.readdir" | "os.remove" | "os.rename" => args.first(),
        "SaveResourceFile" | "LoadResourceFile" => args.get(1),
        _ => return,
    };
    if let Some(p) = file_arg.and_then(|a| literal_str(l, a)) {
        let p = p.replace('\\', "/");
        if p.split('/').any(|seg| seg == "..") {
            l.push("fivem/sandbox-path", r, "The FiveM sandbox rejects paths with `..`: use `@resource/path`.");
        }
    }
    let target = match path {
        "io.open" => {
            let write = args.get(1).and_then(|m| literal_str(l, m)).is_some_and(|m| m.contains(['w', 'a', '+']));
            let p = args.first().and_then(|a| literal_str(l, a));
            write.then(|| p.and_then(|p| p.strip_prefix('@').and_then(|r| r.split('/').next()).map(str::to_string))).flatten()
        }
        "SaveResourceFile" => args.first().and_then(|a| literal_str(l, a)),
        _ => None,
    };
    if let (Some(target), Some(own)) = (target, l.ctx.resource)
        && !target.eq_ignore_ascii_case(own)
    {
        l.push(
            "fivem/sandbox-write",
            r,
            format!("The FiveM sandbox blocks writing into another resource (`{target}`) unless server.cfg has `add_filesystem_permission {own} write {target}`."),
        );
    }
}

fn wrong_side(l: &mut Linter, path: &str, range: TextRange, call: &SyntaxNode) {
    let file = l.ctx.side;
    if !matches!(file, FileSide::Client | FileSide::Server) || path.contains('.') || own_global(l, path) {
        return;
    }
    // A client native FiveM for GTA V Enhanced also has on the server: fine
    // there, on Legacy only after a check for Enhanced.
    if file == FileSide::Server
        && crate::library::native_facts().enhanced_server.contains(path)
        && let Some(b) = l.ctx.gta_builds.filter(|b| b.enhanced)
    {
        if b.legacy && !enhanced_guarded(l, call) {
            let message = format!(
                "`{path}` is a client native that only FiveM for GTA V Enhanced also has on the server, and fxmanifest.lua also lists Legacy (`gta5`): call it after `GetConvar('gamename', '') == 'gta5enhanced'`."
            );
            l.push("fivem/enhanced-only-native", range, message);
        }
        return;
    }
    let items = library().get(path);
    let natives: Vec<_> = items.iter().filter(|i| i.origin == Origin::Native).collect();
    if natives.is_empty() || items.iter().any(|i| i.origin != Origin::Native) {
        return;
    }
    let sides: Vec<Side> = natives.iter().map(|i| i.side).collect();
    let (native_side, file_side) = match file {
        FileSide::Client if sides.iter().all(|&s| s == Side::Server) => ("server", "client"),
        FileSide::Server if sides.iter().all(|&s| s == Side::Client) => ("client", "server"),
        _ => return,
    };
    l.push(
        "fivem/wrong-side-native",
        range,
        format!("`{path}` is a {native_side} native, and fxmanifest.lua loads this file on the {file_side}."),
    );
}

/// A `while true` / `repeat ... until false` loop whose body never reaches a
/// yield, `break`, `return` or `goto` and calls nothing that could yield
/// (only library functions): it freezes the game or server.
fn loop_without_wait(l: &mut Linter, stat: &SyntaxNode) {
    let forever = match stat.kind() {
        WHILE_STAT => stat.children().find(|c| c.kind() != BLOCK).is_some_and(|c| l.src(c.text_range()).trim() == "true"),
        _ => stat.children().filter(|c| c.kind() != BLOCK).last().is_some_and(|c| l.src(c.text_range()).trim() == "false"),
    };
    if !forever {
        return;
    }
    let Some(body) = stat.children().find(|c| c.kind() == BLOCK) else { return };
    let lib = library();
    let mut walk = body.preorder();
    while let Some(event) = walk.next() {
        let rowan::WalkEvent::Enter(n) = event else { continue };
        match n.kind() {
            FUNC_BODY => walk.skip_subtree(),
            BREAK_STAT | RETURN_STAT | GOTO_STAT | METHOD_CALL_EXPR => return,
            CALL_EXPR => match l.callee(&n) {
                Some(p) if !is_yield(l.ctx, &p) && !lib.get(&p).is_empty() => {}
                _ => return,
            },
            _ => {}
        }
    }
    let Some(kw) = stat.first_token() else { return };
    let kw = stat
        .children_with_tokens()
        .filter_map(|e| e.into_token())
        .find(|t| matches!(t.kind(), WHILE_KW | REPEAT_KW))
        .unwrap_or(kw);
    l.push(
        "fivem/loop-without-wait",
        kw.text_range(),
        "This loop never yields: add `Wait(ms)` inside it, or it blocks the thread forever.",
    );
}

const SIGNED_LIMIT: u64 = 1 << 31;

/// Hash fields the server's game events send as unsigned 32-bit numbers
/// (`uint32_t` in citizen-server-impl's `ServerGameState.cpp`).
const UNSIGNED_EVENT_FIELDS: &[(&str, &str)] = &[
    ("weaponDamageEvent", "weaponType"),
    ("ptFxEvent", "effectHash"),
    ("ptFxEvent", "assetHash"),
    ("startNetworkSyncedSceneEvent", "cameraAnimHash"),
    ("startNetworkSyncedSceneEvent", "animDictHash"),
];

/// `data.weaponType` where `data` is a parameter of the handler of a game
/// event that sends that field unsigned.
fn unsigned_event_field(l: &Linter, e: &SyntaxNode) -> bool {
    if e.kind() != INDEX_EXPR {
        return false;
    }
    let (Some(object), Some(field)) = (e.first_child().filter(|o| o.kind() == NAME_EXPR), super::field_name(e)) else { return false };
    let Some(Target::Decl(d)) = object.first_token().and_then(|t| l.names.refs.iter().find(|r| r.range == t.text_range())).map(|r| r.target) else { return false };
    if l.names.decls[d].kind != crate::names::DeclKind::Param {
        return false;
    }
    let decl = l.names.decls[d].range;
    let Some(func) = object.ancestors().find(|a| a.kind() == FUNCTION_EXPR && a.children().find(|c| c.kind() == FUNC_BODY).is_some_and(|b| b.text_range().contains_range(decl))) else { return false };
    let Some(call) = func.parent().filter(|p| p.kind() == ARG_LIST).and_then(|a| a.parent()) else { return false };
    if l.callee(&call).as_deref() != Some("AddEventHandler") {
        return false;
    }
    let Some(event) = Linter::args(&call).first().and_then(|a| crate::util::unquote(l.src(a.text_range()).trim())) else { return false };
    UNSIGNED_EVENT_FIELDS.iter().any(|(ev, f)| *ev == event && *f == field.text())
}

fn unsigned_hash(l: &mut Linter, expr: &SyntaxNode) {
    if expr.kind() != LITERAL_EXPR {
        return;
    }
    let Some(t) = expr.first_token().filter(|t| t.kind() == NUMBER) else { return };
    let s = l.src(t.text_range());
    let v = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16).ok(),
        None => s.parse::<u64>().ok(),
    };
    let Some(v) = v.filter(|&v| (SIGNED_LIMIT..1 << 32).contains(&v)) else { return };
    let signed = v as i64 - (1 << 32);
    let r = trimmed(expr).unwrap_or(t.text_range());
    let fix = Fix { title: format!("Use {signed}"), edits: vec![(r, signed.to_string())] };
    l.push_fix(
        "fivem/unsigned-hash",
        r,
        format!("FiveM hashes are signed 32-bit integers, so `{s}` never matches one: use `{signed}`."),
        fix,
    );
}
