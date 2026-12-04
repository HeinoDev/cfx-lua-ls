//! oxmysql's query calls, and mysql-async's that oxmysql also provides.

use crate::lint::Linter;
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::SyntaxNode;

/// The query argument of an oxmysql / mysql-async call: `MySQL.query(q)`,
/// `MySQL.single.await(q)`, `MySQL.Async.fetchAll(q)`, `exports.oxmysql:execute(q)`.
pub(super) fn sql_query_arg(l: &Linter, call: &SyntaxNode) -> Option<SyntaxNode> {
    let callee = call.first_child()?;
    let ok = match call.kind() {
        CALL_EXPR => {
            let path = l.callee(call)?;
            let mut parts = path.split('.');
            parts.next() == Some("MySQL") && {
                let rest: Vec<&str> = parts.collect();
                let rest: &[&str] = match rest.as_slice() {
                    ["Async" | "Sync", f] => &[*f][..],
                    [f, "await"] => &[*f][..],
                    [f] => &[*f][..],
                    _ => &[],
                };
                matches!(
                    rest,
                    [
                        "query" | "single" | "scalar" | "insert" | "update" | "prepare" | "rawExecute" | "execute" | "fetchAll"
                            | "fetchScalar" | "fetchSingle"
                    ]
                )
            }
        }
        METHOD_CALL_EXPR => {
            let object = l.src(callee.text_range()).replace(char::is_whitespace, "");
            let root = callee.descendants().find(|d| d.kind() == NAME_EXPR);
            root.is_some_and(|r| l.src(r.text_range()) == "exports" && l.is_global_name(&r))
                && matches!(object.as_str(), "exports.oxmysql" | "exports['oxmysql']" | "exports[\"oxmysql\"]")
        }
        _ => false,
    };
    if !ok {
        return None;
    }
    Linter::args(call).into_iter().next()
}

