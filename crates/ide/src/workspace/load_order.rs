//! `fivem/load-order`: a global that is still nil when a file's top-level code
//! runs, because the file that defines it loads later.
//!
//! FiveM loads a resource's scripts per side in one fixed order: every
//! `shared_script` entry, then the side's own entries, each list in manifest
//! order, the files of one glob sorted by name, an `@res/file` import in its
//! place (citizen-scripting-core `ResourceScriptingComponent.cpp`,
//! citizen-resources-core `ResourceMetaDataComponent.cpp`). A file's top-level
//! code runs while it loads, so a global it calls or indexes there must be
//! defined by an earlier file, or earlier in the same file. Functions the
//! top-level code calls run at that moment too: a function defined in an earlier
//! file may read a global a later file defines, and that read fails the same way.
//!
//! Only what raises on nil counts (a call, an index, a field set); a statement
//! that also reads the name bare (`if X then X() end`, `X = X or {}`) tests it
//! first and is skipped. Function literals passed along (threads, handlers) run
//! later and are skipped too.

use super::{FileEntry, Resource, Workspace, key};
use crate::manifest::FileSide;
use crate::names::{Access, DeclKind, Names, Target};
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::{SyntaxNode, TextRange};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A global read that raises when the global is nil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Read {
    pub name: String,
    pub range: TextRange,
    /// Where the code runs from: the read itself, or the call of the local
    /// function it sits in.
    pub at: u32,
}

/// What a function body (or a file's top level) does when it runs: the global
/// reads that raise on nil and the global functions it calls (`A.b`, with a
/// local alias `local A = G` resolved to `G.b`), each with the offset it runs
/// from. Local functions it calls are followed into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Body {
    pub reads: Vec<Read>,
    pub calls: Vec<(String, u32)>,
}

/// A file's load-time facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    /// Globals the file's top-level code assigns, with the offset of the first
    /// such write.
    pub top_defs: Vec<(String, u32)>,
    /// What runs while the file loads.
    pub top: Body,
    /// Global functions the file defines at its top level, by path.
    pub fns: Vec<(String, Body)>,
}

struct Reader<'a> {
    text: &'a str,
    names: &'a Names,
    /// Name references by range.
    refs: HashMap<TextRange, usize>,
    /// Local declaration -> the global it is an alias of (`local A = G`).
    aliases: HashMap<usize, String>,
    /// Local function declaration -> its body.
    local_fns: HashMap<usize, SyntaxNode>,
}

fn in_function(node: &SyntaxNode, stop: &SyntaxNode) -> bool {
    node.ancestors().take_while(|a| a != stop).any(|a| a.kind() == FUNC_BODY)
}

impl Body {
    fn shape(&self) -> (Vec<&str>, Vec<&str>) {
        (self.reads.iter().map(|r| r.name.as_str()).collect(), self.calls.iter().map(|(c, _)| c.as_str()).collect())
    }
}

impl Facts {
    /// The same names in the same order: what other files' findings depend on.
    /// Offsets change on every edit; they only order code within this file,
    /// whose own findings are rebuilt with it.
    pub(crate) fn same_shape(&self, other: &Facts) -> bool {
        self.top_defs.iter().map(|(n, _)| n).eq(other.top_defs.iter().map(|(n, _)| n))
            && self.top.shape() == other.top.shape()
            && self.fns.iter().map(|(p, b)| (p, b.shape())).eq(other.fns.iter().map(|(p, b)| (p, b.shape())))
    }

    pub(crate) fn read(root: &SyntaxNode, text: &str, names: &Names) -> Facts {
        let mut r = Reader { text, names, refs: HashMap::new(), aliases: HashMap::new(), local_fns: HashMap::new() };
        for (i, nr) in names.refs.iter().enumerate() {
            r.refs.entry(nr.range).or_insert(i);
        }
        let decl_at = |range: TextRange| names.decls.iter().position(|d| d.range == range);
        for node in root.descendants() {
            match node.kind() {
                LOCAL_STAT => {
                    // `local A = G`: one name, one global value.
                    let locals: Vec<_> = node.children().filter(|c| c.kind() == LOCAL_NAME).collect();
                    let values: Vec<_> = node.children().filter(|c| c.kind() == EXPR_LIST).flat_map(|l| l.children().collect::<Vec<_>>()).collect();
                    if locals.len() == 1
                        && values.len() == 1
                        && values[0].kind() == NAME_EXPR
                        && let Some(name) = locals[0].children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == NAME)
                        && let Some(d) = decl_at(name.text_range())
                        && r.global_at(values[0].text_range())
                    {
                        r.aliases.insert(d, text[values[0].text_range()].to_string());
                    }
                    // `local f = function () end`
                    if locals.len() == 1
                        && values.len() == 1
                        && values[0].kind() == FUNCTION_EXPR
                        && let Some(name) = locals[0].children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == NAME)
                        && let Some(d) = decl_at(name.text_range())
                        && let Some(body) = values[0].children().find(|c| c.kind() == FUNC_BODY)
                    {
                        r.local_fns.insert(d, body);
                    }
                }
                LOCAL_FUNCTION_STAT => {
                    if let Some(name) = node.children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == NAME)
                        && let Some(d) = names.decls.iter().position(|d| d.range == name.text_range() && d.kind == DeclKind::LocalFunction)
                        && let Some(body) = node.children().find(|c| c.kind() == FUNC_BODY)
                    {
                        r.local_fns.insert(d, body);
                    }
                }
                _ => {}
            }
        }
        let mut facts = Facts::default();
        // Top-level writes.
        let mut seen = HashSet::new();
        for nr in &names.refs {
            if nr.target == Target::Global && nr.access == Access::Write {
                let name = text[nr.range].to_string();
                let node = root.covering_element(nr.range);
                let node = match node {
                    rowan::NodeOrToken::Node(n) => n,
                    rowan::NodeOrToken::Token(t) => t.parent().unwrap_or_else(|| root.clone()),
                };
                if !in_function(&node, root) && seen.insert(name.clone()) {
                    facts.top_defs.push((name, nr.range.start().into()));
                }
            }
        }
        let block = root.children().find(|c| c.kind() == BLOCK).unwrap_or_else(|| root.clone());
        let mut visited = HashSet::new();
        r.body(&block, &mut facts.top, &mut visited, None);
        // Global functions defined by top-level code.
        let mut walk = block.preorder();
        while let Some(event) = walk.next() {
            let rowan::WalkEvent::Enter(n) = event else { continue };
            match n.kind() {
                FUNCTION_STAT => {
                    if let Some(path) = n.children().find(|c| c.kind() == FUNC_NAME).and_then(|f| r.func_name(&f))
                        && let Some(fb) = n.children().find(|c| c.kind() == FUNC_BODY)
                    {
                        let mut body = Body::default();
                        r.body(&fb, &mut body, &mut HashSet::new(), None);
                        facts.fns.push((path, body));
                    }
                    walk.skip_subtree();
                }
                ASSIGN_STAT => {
                    let targets: Vec<_> = n.children().filter(|c| c.kind() == VAR_LIST).flat_map(|l| l.children().collect::<Vec<_>>()).collect();
                    let values: Vec<_> = n.children().filter(|c| c.kind() == EXPR_LIST).flat_map(|l| l.children().collect::<Vec<_>>()).collect();
                    if targets.len() == 1
                        && values.len() == 1
                        && values[0].kind() == FUNCTION_EXPR
                        && let Some(path) = r.path(&targets[0])
                        && let Some(fb) = values[0].children().find(|c| c.kind() == FUNC_BODY)
                    {
                        let mut body = Body::default();
                        r.body(&fb, &mut body, &mut HashSet::new(), None);
                        facts.fns.push((path, body));
                    }
                    walk.skip_subtree();
                }
                FUNC_BODY | LOCAL_FUNCTION_STAT => walk.skip_subtree(),
                _ => {}
            }
        }
        facts
    }
}

impl Reader<'_> {
    fn global_at(&self, range: TextRange) -> bool {
        self.refs.get(&range).is_some_and(|&i| self.names.refs[i].target == Target::Global)
    }

    /// The canonical path of a name or field chain (`A.b.c`, `A:b`), with a local
    /// alias of a global resolved; `None` when it does not start at a global.
    fn path(&self, expr: &SyntaxNode) -> Option<String> {
        match expr.kind() {
            NAME_EXPR => {
                let &i = self.refs.get(&expr.text_range())?;
                match self.names.refs[i].target {
                    Target::Global => Some(self.text[expr.text_range()].to_string()),
                    Target::Decl(d) => self.aliases.get(&d).cloned(),
                }
            }
            INDEX_EXPR | METHOD_CALL_EXPR => {
                let object = expr.first_child()?;
                let field = expr
                    .children_with_tokens()
                    .filter_map(|e| e.into_token())
                    .skip_while(|t| !matches!(t.kind(), DOT | COLON))
                    .find(|t| t.kind() == NAME)?;
                Some(format!("{}.{}", self.path(&object)?, field.text()))
            }
            _ => None,
        }
    }

    /// `function A.b:c()` -> `A.b.c` (the root resolved like [`Reader::path`]).
    fn func_name(&self, name: &SyntaxNode) -> Option<String> {
        let mut tokens = name.children_with_tokens().filter_map(|e| e.into_token()).filter(|t| t.kind() == NAME);
        let first = tokens.next()?;
        let root = match self.refs.get(&first.text_range()).map(|&i| self.names.refs[i].target) {
            Some(Target::Global) => first.text().to_string(),
            Some(Target::Decl(d)) => self.aliases.get(&d)?.clone(),
            None => return None,
        };
        Some(tokens.fold(root, |acc, t| format!("{acc}.{}", t.text())))
    }

    /// Collects what `scope` (a block or function body) does when it runs; `at`:
    /// the call it runs from, when it is a local function.
    fn body(&self, scope: &SyntaxNode, out: &mut Body, visited: &mut HashSet<TextRange>, at: Option<u32>) {
        if !visited.insert(scope.text_range()) {
            return;
        }
        // Per statement directly under the scope's block: names read bare there.
        let block = if scope.kind() == BLOCK { scope.clone() } else { scope.children().find(|c| c.kind() == BLOCK).unwrap_or_else(|| scope.clone()) };
        for stat in block.children() {
            let mut bare: HashSet<String> = HashSet::new();
            let mut reads: Vec<Read> = Vec::new();
            let mut local_calls: Vec<(usize, u32)> = Vec::new();
            let mut walk = stat.preorder();
            while let Some(event) = walk.next() {
                let rowan::WalkEvent::Enter(n) = event else { continue };
                match n.kind() {
                    // Run later (a nested function, a handler, a thread).
                    FUNC_BODY => walk.skip_subtree(),
                    NAME_EXPR => {
                        let Some(&i) = self.refs.get(&n.text_range()) else { continue };
                        let nr = &self.names.refs[i];
                        let parent = n.parent();
                        let first = parent.as_ref().and_then(|p| p.first_child()).is_some_and(|f| f == n);
                        let kind = parent.as_ref().map(|p| p.kind());
                        match nr.target {
                            Target::Global => {
                                let name = self.text[nr.range].to_string();
                                let raises = first && matches!(kind, Some(CALL_EXPR | INDEX_EXPR | METHOD_CALL_EXPR));
                                if raises {
                                    reads.push(Read { name, range: nr.range, at: at.unwrap_or(nr.range.start().into()) });
                                } else if nr.access != Access::Write {
                                    bare.insert(name);
                                }
                            }
                            Target::Decl(d) => {
                                if first
                                    && kind == Some(CALL_EXPR)
                                    && self.local_fns.contains_key(&d)
                                    && let Some(call) = parent.as_ref()
                                {
                                    local_calls.push((d, at.unwrap_or(call.text_range().start().into())));
                                }
                            }
                        }
                    }
                    CALL_EXPR | METHOD_CALL_EXPR => {
                        let callee = if n.kind() == CALL_EXPR { n.first_child() } else { Some(n.clone()) };
                        if let Some(path) = callee.as_ref().and_then(|c| self.path(c))
                            && path.contains('.')
                        {
                            out.calls.push((path, at.unwrap_or(n.text_range().start().into())));
                        } else if let Some(c) = callee.filter(|c| c.kind() == NAME_EXPR)
                            && self.global_at(c.text_range())
                        {
                            out.calls.push((self.text[c.text_range()].to_string(), at.unwrap_or(n.text_range().start().into())));
                        }
                    }
                    _ => {}
                }
            }
            // `function A.b()` sets a field of A: A must exist.
            if stat.kind() == FUNCTION_STAT
                && let Some(first) = stat
                    .children()
                    .find(|c| c.kind() == FUNC_NAME)
                    .and_then(|f| f.children_with_tokens().filter_map(|e| e.into_token()).find(|t| t.kind() == NAME))
                && stat.children().find(|c| c.kind() == FUNC_NAME).is_some_and(|f| f.children_with_tokens().any(|e| matches!(e.kind(), DOT | COLON)))
                && self.global_at(first.text_range())
            {
                reads.push(Read { name: first.text().to_string(), range: first.text_range(), at: at.unwrap_or(first.text_range().start().into()) });
            }
            out.reads.extend(reads.into_iter().filter(|r| !bare.contains(&r.name)));
            for (d, call) in local_calls {
                if let Some(fb) = self.local_fns.get(&d) {
                    self.body(fb, out, visited, Some(call));
                }
            }
        }
    }
}

/// Lints per file key: (range, message).
pub(crate) type Results = HashMap<String, Vec<(TextRange, String)>>;

impl Workspace {
    /// The `fivem/load-order` findings of a file, on every side it loads on.
    pub(crate) fn load_order_lints(&self, path: &std::path::Path) -> Vec<(TextRange, String)> {
        let k = key(path);
        let Some(entry) = self.files.get(&k) else { return Vec::new() };
        let Some(id) = entry.resource else { return Vec::new() };
        let sides: &[FileSide] = match entry.side {
            FileSide::Client => &[FileSide::Client],
            FileSide::Server => &[FileSide::Server],
            _ => &[FileSide::Client, FileSide::Server],
        };
        let mut out: Vec<(TextRange, String)> = Vec::new();
        for &side in sides {
            let results = self.load_order_results(id, side);
            for (range, msg) in results.get(&k).into_iter().flatten() {
                if !out.iter().any(|(r, _)| r == range) {
                    out.push((*range, msg.clone()));
                }
            }
        }
        out
    }

    fn load_order_results(&self, id: usize, side: FileSide) -> Arc<Results> {
        let slot = (id, side == FileSide::Server);
        if let Some(r) = self.load_order.lock().ok().and_then(|m| m.get(&slot).cloned()) {
            return r;
        }
        let r = Arc::new(self.load_order_uncached(&self.resources[id], side));
        if let Ok(mut m) = self.load_order.lock() {
            m.insert(slot, r.clone());
        }
        r
    }

    fn load_order_uncached(&self, r: &Resource, side: FileSide) -> Results {
        let mut out = Results::new();
        // A computed script list, or files that cannot be read: the order is not
        // known. (Code a file loads with `load` / `require` runs where that call
        // is, and what it defines is unknown: such globals are not in `defs`, so
        // they are never reported.)
        if r.manifest.dynamic || r.escrow {
            return out;
        }
        let m = &r.manifest;
        let lists: [&Vec<String>; 2] = [&m.shared, if side == FileSide::Server { &m.server } else { &m.client }];
        // (file key, position) in load order; definitions by position.
        let mut order: Vec<(&str, usize)> = Vec::new();
        let mut placed: HashSet<&str> = HashSet::new();
        // name -> (position, offset) of the earliest definition.
        let mut defs: HashMap<String, (usize, u32)> = HashMap::new();
        let def = |defs: &mut HashMap<String, (usize, u32)>, name: &str, at: (usize, u32)| {
            let e = defs.entry(name.to_string()).or_insert(at);
            if at < *e {
                *e = at;
            }
        };
        let mut pos = 0usize;
        for entry in lists.into_iter().flatten() {
            if entry.starts_with('@') {
                // Another resource's file: its globals exist from here on. Unknown
                // globals (missing, escrow): give up on this side.
                let imported = self.imports_entry(entry);
                let Some(globals) = imported else { return out };
                for g in globals {
                    def(&mut defs, &g, (pos, 0));
                }
                pos += 1;
                continue;
            }
            let mut files: Vec<(&str, &FileEntry)> = r
                .files
                .iter()
                .filter_map(|f| self.files.get(f).map(|e| (f.as_str(), e)))
                .filter(|(f, e)| !placed.contains(f) && crate::manifest::glob(entry, &e.rel))
                .collect();
            files.sort_by(|a, b| a.1.rel.cmp(&b.1.rel));
            for (f, e) in files {
                if e.escrow {
                    return out;
                }
                placed.insert(f);
                for (name, off) in &e.load.top_defs {
                    def(&mut defs, name, (pos, *off));
                }
                // Written inside a function or through _G / _ENV / rawset: may
                // exist from the file's start.
                for g in &e.globals {
                    if !e.load.top_defs.iter().any(|(n, _)| n == g) {
                        def(&mut defs, g, (pos, 0));
                    }
                }
                order.push((f, pos));
                pos += 1;
            }
        }
        let game = m.game();
        let lib = crate::library::library();
        let rel_of = |f: &str| self.files.get(f).map(|e| e.rel.clone()).unwrap_or_default();
        let def_file = |at: usize| order.iter().find(|(_, p)| *p == at).map(|(f, _)| rel_of(f)).unwrap_or_default();
        // Nil when the code at (position, offset) runs.
        let nil_at = |name: &str, at: (usize, u32)| -> Option<usize> {
            if lib.has_global(name, game) {
                return None;
            }
            let &(p, off) = defs.get(name)?;
            (p > at.0 || (p == at.0 && off > at.1)).then_some(p)
        };
        // Global functions by path: (file, position, body).
        let mut fns: HashMap<&str, Vec<(&str, usize, &Body)>> = HashMap::new();
        for &(f, p) in &order {
            for (path, body) in &self.files[f].load.fns {
                fns.entry(path.as_str()).or_default().push((f, p, body));
            }
        }
        let push = |out: &mut Results, file: &str, range: TextRange, msg: String| {
            let list = out.entry(file.to_string()).or_default();
            if !list.iter().any(|(r, _)| *r == range) {
                list.push((range, msg));
            }
        };
        for &(f, p) in &order {
            let facts = &self.files[f].load;
            for read in &facts.top.reads {
                if let Some(dp) = nil_at(&read.name, (p, read.at)) {
                    let msg = if dp == p {
                        format!("`{}` is nil here: this file defines it further down, after its top-level code uses it.", read.name)
                    } else {
                        format!(
                            "`{}` is nil here: fxmanifest.lua loads `{}`, which defines it, after this file. Load that file first, or use `{}` only once loading is done.",
                            read.name,
                            def_file(dp),
                            read.name
                        )
                    };
                    push(&mut out, f, read.range, msg);
                }
            }
            // Functions the top-level code calls run now: follow them.
            // Popped from the end: reversed, the file's first call is followed first.
            let mut queue: Vec<(String, u32)> = facts.top.calls.iter().rev().cloned().collect();
            let mut seen: HashSet<(String, u32)> = HashSet::new();
            let caller_rel = rel_of(f);
            while let Some((path, call_off)) = queue.pop() {
                if !seen.insert((path.clone(), call_off)) {
                    continue;
                }
                for &(ff, fp, body) in fns.get(path.as_str()).into_iter().flatten() {
                    // Only a definition already loaded is the one that runs.
                    if fp > p {
                        continue;
                    }
                    for read in &body.reads {
                        if let Some(dp) = nil_at(&read.name, (p, call_off)) {
                            let msg = format!(
                                "`{}` is nil when `{}` calls `{}` while it loads: fxmanifest.lua loads `{}`, which defines `{}`, after it.",
                                read.name,
                                caller_rel,
                                path,
                                def_file(dp),
                                read.name
                            );
                            push(&mut out, ff, read.range, msg);
                        }
                    }
                    for (c, _) in body.calls.iter().rev() {
                        queue.push((c.clone(), call_off));
                    }
                }
            }
        }
        out
    }

    /// The globals an `@res/file` entry brings, known imports included; `None`
    /// when they cannot be read.
    fn imports_entry(&self, entry: &str) -> Option<HashSet<String>> {
        let lower = entry.to_lowercase();
        let known: Option<HashSet<String>> =
            super::KNOWN_IMPORTS.iter().find(|(f, _)| *f == lower).map(|(_, names)| names.iter().map(|n| n.to_string()).collect());
        let mut found = match (known, self.import_globals(entry)) {
            (Some(mut k), Some(w)) => {
                k.extend(w);
                Some(k)
            }
            (k, w) => k.or(w),
        }?;
        found.extend(self.ox_startup_globals(entry));
        Some(found)
    }
}
