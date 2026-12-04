//! The `oxmysql` plugin: oxmysql's MySQL wrapper.

mod lint;

use crate::lint::Linter;
use crate::plugin::Plugin;
use cfx_lua_syntax::SyntaxNode;

pub(crate) struct Oxmysql;

impl Plugin for Oxmysql {
    fn name(&self) -> &'static str {
        "oxmysql"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn sql_query(&self, l: &Linter<'_>, call: &SyntaxNode) -> Option<SyntaxNode> {
        lint::sql_query_arg(l, call)
    }
}
