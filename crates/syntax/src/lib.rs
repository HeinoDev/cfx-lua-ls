//! Lossless CfxLua (FiveM's Lua 5.4) syntax tree.
//!
//! `parse` never fails: it always returns a tree whose text equals the input,
//! plus the syntax errors found on the way. Lua 5.5 syntax (FiveM for GTA V
//! Enhanced: `global` declarations, `local <const> x`, `...args`) is parsed
//! too; whether it is an error depends on the version the errors are read for
//! (`Parse::errors_in`).

mod build;
mod grammar;
mod kind;
pub mod lexer;
mod parser;
mod validate;

pub use kind::{CfxLua, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};
pub use parser::Only;
pub use rowan::{GreenNode, TextRange, TextSize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    pub range: TextRange,
    /// Stable code, LuaLS error type names where one exists (`MISS_NAME`,
    /// `BREAK_OUTSIDE`, ...). Future LSP diagnostic code.
    pub code: &'static str,
    pub message: String,
    /// `Lua54`: Lua 5.5 syntax; `Lua55`: a rule of 5.5 `global` declarations.
    pub only: Only,
}

/// The Lua a file is read as.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LuaVersion {
    /// CfxLua 5.4: FiveM for GTA V Legacy and RedM, and code meant for both.
    #[default]
    Lua54,
    /// FiveM for GTA V Enhanced (since 3 December 2026).
    Lua55,
}

#[derive(Debug, Clone)]
pub struct Parse {
    green: GreenNode,
    /// As read by Lua 5.4.
    errors: Vec<SyntaxError>,
    /// As read by Lua 5.5.
    errors55: Vec<SyntaxError>,
    /// Deeper than `DEEP_TREE`: dropped iteratively (see `Drop`).
    deep: bool,
}

/// rowan frees a green tree recursively, one stack frame per level. Long
/// `a.b.b...` / `a + a + ...` chains are valid Lua and nest without limit.
const DEEP_TREE: u32 = 1000;

impl Drop for Parse {
    /// Takes a deep tree apart top-down: each node's children are held on a heap
    /// stack while the node itself is freed, so no free recurses. Trees cloned out
    /// of `green()` / `syntax()` still free recursively when they go last.
    fn drop(&mut self) {
        if !self.deep {
            return;
        }
        let root = std::mem::replace(&mut self.green, GreenNode::new(SyntaxKind::SOURCE_FILE.into(), []));
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            stack.extend(node.children().filter_map(|c| c.into_node()).map(|n| n.to_owned()));
        }
    }
}

impl Parse {
    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }

    pub fn green(&self) -> &GreenNode {
        &self.green
    }

    /// The errors as Lua 5.4 reads the file.
    pub fn errors(&self) -> &[SyntaxError] {
        &self.errors
    }

    pub fn errors_in(&self, version: LuaVersion) -> &[SyntaxError] {
        match version {
            LuaVersion::Lua54 => &self.errors,
            LuaVersion::Lua55 => &self.errors55,
        }
    }

    /// Indented tree dump, used by tests.
    pub fn debug_tree(&self) -> String {
        format!("{:#?}", self.syntax())
    }
}

pub fn parse(text: &str) -> Parse {
    let (mut tokens, lex_errors) = lexer::tokenize(text);
    // The non-trivia tokens: kind, index in `tokens`, and whether it is the word `global`.
    let mut kinds = Vec::with_capacity(tokens.len());
    let mut index = Vec::with_capacity(tokens.len());
    let mut global_words = Vec::with_capacity(tokens.len());
    let mut offset = 0usize;
    for (i, t) in tokens.iter().enumerate() {
        let len = usize::from(t.len);
        if !t.kind.is_trivia() {
            kinds.push(t.kind);
            index.push(i);
            global_words.push(t.kind == SyntaxKind::NAME && &text[offset..offset + len] == "global");
        }
        offset += len;
    }
    let mut p = parser::Parser::new(&kinds, &global_words);
    grammar::source_file(&mut p);
    for &(pos, kind) in &p.remaps {
        tokens[index[pos]].kind = kind;
    }
    let (green, mut errors, depth) = build::build(text, &tokens, p.events, p.errors);
    validate::validate(&green, &mut errors, !p.remaps.is_empty());
    errors.extend(lex_errors.into_iter().map(|e| SyntaxError { range: e.range, code: e.code, message: e.message, only: Only::Any }));
    errors.sort_by_key(|e| e.range.start());
    let errors55 = errors.iter().filter(|e| e.only != Only::Lua54).cloned().collect();
    errors.retain(|e| e.only != Only::Lua55);
    Parse { green, errors, errors55, deep: depth > DEEP_TREE }
}

#[cfg(test)]
mod tests;
