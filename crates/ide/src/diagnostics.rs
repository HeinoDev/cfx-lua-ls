use crate::{LuaVersion, Parse, TextRange};

/// A broken or non-Lua file (a JSON file named `.lua`, a pasted diff) can have
/// thousands of syntax errors; the first ones are the useful ones.
pub const MAX_DIAGNOSTICS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: TextRange,
    /// LuaLS spelling: the error type in lower case with dashes (`miss-name`).
    pub code: String,
    pub message: String,
}

/// Syntax and compile-time errors as `version` reads the file, in source
/// order, at most `MAX_DIAGNOSTICS`.
pub fn syntax_diagnostics(parse: &Parse, version: LuaVersion) -> Vec<Diagnostic> {
    parse
        .errors_in(version)
        .iter()
        .take(MAX_DIAGNOSTICS)
        .map(|e| Diagnostic {
            range: e.range,
            code: e.code.to_ascii_lowercase().replace('_', "-"),
            message: e.message.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn codes_use_luals_spelling_and_are_capped() {
        let d = syntax_diagnostics(&parse("local = 1"), LuaVersion::Lua54);
        assert_eq!(d[0].code, "miss-name");
        let broken = "x = = \n".repeat(1000);
        assert_eq!(syntax_diagnostics(&parse(&broken), LuaVersion::Lua54).len(), MAX_DIAGNOSTICS);
    }

    #[test]
    fn lua55_syntax_depends_on_the_version() {
        let p = parse("global x\nlocal <const> y = 1\nfunction f(...args) end\nz = 1\n");
        let codes = |v| syntax_diagnostics(&p, v).into_iter().map(|d| d.code).collect::<Vec<_>>();
        assert_eq!(codes(LuaVersion::Lua54), ["unsupport-global", "unsupport-symbol", "unsupport-named-vararg"]);
        // `f` and `z` are free in the scope of `global x`.
        assert_eq!(codes(LuaVersion::Lua55), ["variable-not-declared", "variable-not-declared"]);
    }
}
