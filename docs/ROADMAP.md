# Roadmap

Goal: everything lua-language-server (LuaLS) does, rewritten in Rust for FiveM's
CfxLua (Lua 5.4 + power patches), at a fraction of the memory, plus a FiveM layer
LuaLS does not have.

Each phase ends with something usable and a check that proves it.

## Baseline (LuaLS 3.19.2, 2026-11-15)

`lua-language-server --check --checklevel=Warning`, peak memory summed over its
two processes:

| folder | files | LuaLS 3.19.2 | target | cfx-lua-ls (2026-11-19) |
|---|---|---|---|---|
| corpus A `[scripts]/[tgiann]` without escrow files | 623 (6.3 MB) | 1,021 MB, 33-36 s | < 300 MB, < 2 s | 70 MB, 1.18-1.20 s |
| same folder as installed, 68 % escrow files | 1,955 | 1,673 MB, 25 s | | same: escrow files are skipped |

cfx-lua-ls column: `cfx-lua-ls check <folder> --all-files --level warning` on
16 threads, wall time and peak working set over three runs (the command itself
reports 0.91 s); the target is met.

FiveM escrow files (encrypted, `FXAP` header) are `.lua` files, and LuaLS has no
check for them. During the run on the installed folder LuaLS also hit an internal
error ("invalid UTF-8 code").

## Phases

- [x] **0. Setup:** cargo workspace, LuaLS / EmmyLuaCodeStyle / CfxLua sources in `ref/`.
- [x] **1. Parser:** lossless CfxLua lexer and parser with error recovery.
  - Check: every non-escrow `.lua` in three server trees (about 9,600 files,
    71 MB) round-trips byte for byte, and no valid file gets an error. Every file
    that does get one was checked by hand: pasted emote snippets, a diff, a JSON
    file named `.lua`, real unterminated strings. corpus A `resources` alone: 3,969
    files, 24.8 MB in 255 ms on 16 threads.
  - Tests cover CfxLua syntax, error recovery, doc-comment attachment (including
    same-line comments that must not attach) and operator precedence shapes.
- [x] **1b. Compile-time checks:** errors Lua reports when loading a chunk (rules
  from `ref/cfxlua/lparser.c`): `break` outside a loop, `...` outside a vararg
  function, goto without a visible label, goto into a local's scope, duplicate
  labels, assignment to `<const>`/`<close>` locals (compound and `in` assignment
  included), unknown attributes, more than one `<close>`, more than 200 active
  locals, keywords used as names. Targeted messages for syntax from other Lua
  versions (`local <const> x`, `...name`, `function t[k]()`, `"x":f()`, `..=`).
  Every error has a stable code (LuaLS type names where one exists).
  - Check: all 62 Lua 5.4 cases of LuaLS `test/parser_test/syntax_check.lua`
    pass with the same code and range (extracted to JSON under the LuaLS binary,
    `tools/extract_luals_syntax_check.lua`); skip list empty. The corpus gives no
    new error. Single-thread parse of corpus A `resources` (`examples/bench.rs`):
    +4-6 % with the checks (836-865 ms against 803-814 ms).
  - 20,000-level `a.b.b...` / `a + a + ...` chains (valid Lua) parse and free
    without overflowing the stack: the green tree is built without rowan's
    `GreenNodeBuilder` (its node cache rehashes recursively) and `Parse` frees
    deep trees iteratively.
- [x] **2. LSP shell + VS Code extension:** stdio server, document sync, syntax
  diagnostics, document symbols, folding, selection range, semantic tokens.
  - Done: stdio server with incremental sync, UTF-8 / UTF-16 positions and syntax
    diagnostics (LuaLS codes and source); escrow files get nothing.
  - Done: document symbols, a port of LuaLS `core/document-symbol.lua`. Check: all
    31 cases of LuaLS `test/document_symbol` match name, detail, kind, ranges and
    nesting (`tools/extract_luals_document_symbol.lua`); the corpus (A, B,
    C: 1.7 million symbols) has no symbol outside its file, its range or its
    parent (`crates/ide/examples/gate.rs`). The symbol pass takes about 1 s
    for all 3,968 corpus A files on one thread; through the server, the largest file
    (800 KB of data) answers in 360-500 ms with 4.9 MB of JSON, most of it
    conversion and serialization, not the symbol pass (about 40 ms).
  - 20,000-link call chains (`f(...)(...)...`, `a:b(...):c(...)...`) stay linear:
    only nodes that take comments search for leading trivia
    (`SyntaxKind::attaches_comments`).
  - Done: folding ranges, a port of LuaLS `core/folding.lua` with its line rule (a
    block's closing line stays visible; comments and regions fold whole). LuaLS has
    no folding fixtures; unit and protocol tests cover each construct. Doc blocks:
    every run of two or more `---` lines folds (LuaLS folds the bound ones; docs are
    parsed in phase 5). Corpus: 447,000 folds, none outside its file; corpus A takes
    about 0.8 s on one thread, most of it walking the red tree token by token.
  - Done: selection ranges (LuaLS has none): the token under the cursor (a string's
    contents first), then each enclosing node without its comments, up to the file;
    each step strictly holds the one before; chains over 200 steps keep their
    inner and outer 100. Corpus: 785,000 positions, every chain nested and ending
    at the whole file; about 3 µs a position.
  - Done: semantic tokens (full document), LuaLS legend and the rules of
    `core/semantic-tokens.lua` the syntax tree decides: keywords, operators,
    integer / float numbers, strings with valid / invalid escapes, comments and the
    LuaCATS `@tag`, parameter and local declarations (`<const>`, `<close>`,
    function values), fields, methods, `goto` / labels. Uses of locals, globals and
    library globals wait for name resolution (phase 4); `` `hash` `` colours as a
    string. `true`, `false` and `nil` get no token (LuaLS sends them only with
    `Lua.semantic.keyword`, off by default): as `keyword` they took VS Code's
    control-keyword colour, purple in Dark+ like `if`; the grammar's
    `constant.language` colour stays (2026-12-04). Tokens over several lines go out one piece per line. Corpus: 4.3
    million tokens, ordered and disjoint; the largest file (800 KB) answers in
    54 ms through the server.
  - Done: VS Code extension in `editors/vscode` (vscode-languageclient 9, esbuild):
    server from `cfxLuaLs.server.path` (user settings only, absolute), else a bundled
    `server/` binary, else an absolute `PATH` folder; never a bare name (Windows
    would look in the workspace first); restart command; trace setting. A
    workspace `cfxLuaLs.server.path` is ignored (checked in VS Code). Checked in VS Code 1.146 with an
    isolated profile: initialize, diagnostics, document symbols, folding and
    semantic tokens round-trip with no client error (protocol log). Checked by
    eye in the editor (2026-11-16): token types and modifiers (parameter /
    function declaration, method, `<const>` read-only, hash string), the syntax
    error squiggle, region fold, expand selection and the restart command. The
    `"` in a CfxLua `/* " */` comment does not leak into later lines: the
    TextMate scopes there stay `source.lua` and the semantic `comment` token
    colours the line, so no injection grammar is needed. Marketplace publishing
    is phase 7.
- [x] **3. Formatter:** EmmyLuaCodeStyle behaviour and options (`.editorconfig`,
  `Lua.format.defaultConfig`), indent first.
  - Done: `crates/fmt` (`cfx-lua-fmt`), a port of EmmyLuaCodeStyle (commit
    `fdbaa0f`, MIT, credited in `NOTICE`): its tree, the seven analyzers (space,
    line break, indent, align, token, semicolon, doc comments incl.
    `---@format disable`), every style option, range formatting and the
    `.editorconfig` reader. Deep expressions are walked with explicit stacks, not
    recursion. Escrow files and files with syntax errors are never formatted.
  - Check: EmmyLuaCodeStyle's test cases, 201 of 209 pass (5 of them range
    formatting); the 8 skipped are syntax errors in CfxLua (trailing comma in call
    arguments, `return` before the end of a block, non-ASCII names, table fields
    without separators), listed with the reason in `crates/fmt/tests/codestyle.rs`.
  - Check against LuaLS 3.19.2's own formatter (`code_format`, run by
    `tools/luals_format.lua`) on every file it formats: corpus A 3,939 of 3,944 files
    byte-identical, corpus B 3,524 of 3,531, corpus C 2,016 of 2,020. Every
    difference is the one deliberate deviation: inside a long string (`[[ ]]`)
    trailing spaces are kept, LuaLS drops them and so changes the string's value
    (in long comments both drop them). No output with syntax errors, no token or comment changed.
    Range formatting (5 ranges per corpus A file): 19,716 of 19,720 identical, the 4
    others the same long-string case.
  - LuaLS is not idempotent: a break it adds inside a one-line `if ... end` opens
    the whole block on the next run (corpus A 688 files, corpus B 529, corpus C 412
    change on a second run). The check is therefore "our second run equals LuaLS's
    second run", and it holds with the same exceptions; the original "idempotent
    on the corpus" check would have meant deviating from LuaLS.
  - Done: `textDocument/formatting` and `rangeFormatting` (the asked lines grown
    to whole tokens, replaced from column 0 to the start of the next line, as
    LuaLS). Settings are LuaLS's own keys, pushed by `workspace/didChangeConfiguration`
    (`Lua.format.enable`, `Lua.format.defaultConfig`); the VS Code extension syncs
    the `Lua.format` section and does not declare it (the sumneko extension does).
    The nearest `.editorconfig` from the file's folder up to its workspace folder
    replaces `defaultConfig`; the editor's `tabSize` / `insertSpaces` apply last.
- [x] **4. Names:** scopes, locals, globals, go to definition, references, rename,
  highlight. Diagnostics: `undefined-global`, `unused-local`, `redefined-local`,
  `lowercase-global`, ...
  - Done: name resolution inside a file (`ide/src/names.rs`, one iterative
    preorder walk): locals, `local function`, parameters, loop variables, method
    `self`, CfxLua `local a, b in t`, labels and `goto` (within the function),
    globals; read / write / field-set access per reference; shadowed locals;
    used and unused varargs. Definition (a local's declaration, its function value
    and its assignments, as LuaLS), references, document highlight (names, keyword
    partners, literals) and rename (with prepare), in the server.
  - Check: LuaLS `test/definition` (local, label, arg, set, function),
    `references`, `highlight` and `rename`: 122 of 136 cases pass (`_G.x` as
    the global `x`, `self` with its object's declaration, a returned function
    found in the locals that receive it); the 14 not scored are a duplicate
    label (a compile error in Lua 5.4), Lua 5.5 `global`, two cases commented
    out in LuaLS, a rename of a global's field (refused: other files may use
    it) and nine renames to a non-name (refused: LuaLS writes `_ENV["!!!"]`,
    and `mt:!!!()` in two of them, which is not Lua); each listed with the
    reason in `crates/ide/tests/luals_names.rs` (`tools/extract_luals_names.py`).
  - Done: field references, highlight and rename inside a file
    (`ide/src/fields.rs`). A field is named by its path from a local or a
    global: `t.a`, `t['a']`, `t[ [[a]] ]`, constructor fields under `local t =`
    / `t =` (nested too), `function t.a()`, `function mt:x()` with `self.x` /
    `self:x()` in its methods. Rename only for a direct field of a local
    table built in the file (`local t` or `local t = { ... }`; not a
    parameter, a loop variable or a call's result) that stays there: never
    passed, returned, reassigned to a non-table or indexed with a computed
    key, and `t:m()` only for a `function t:m()` of the file. A global's field
    is refused, other files may use it. Gate on corpus A: 11,771 positions, every set the same from each
    of its members, 0.55 ms a call, slowest 18 ms.
  - Done: renaming a parameter also renames its `---@param` line, and the
    rename can start on that line. Corpus
    gate: 966,000 references, each a name token resolving to an earlier
    declaration of its name; corpus A in 0.6 s on one thread.
  - Done: references and rename by type across the workspace
    (`ide/src/workspace/query/refs.rs`, LuaLS `core/reference.lua` /
    `core/rename.lua`). Class, alias and enum names: their declarations and
    every type written in a doc comment (`---@param x A|B[]`, a class's
    parents, `--[[@as A]]`), not where a `---@generic` of the same name
    shadows them. Class fields: `---@field`, `C.x = v`, `function C:x()`,
    constructor keys of a value of the class, `o.x` / `o:x()` / `o["x"]` on a
    value of the class or a subclass (`---@type`, `---@param`, `---@return`,
    a field's type, `xs[i]` / `local v = xs[i]` / `for _, v in ipairs(xs)` of
    an `A[]` or `table<K, A>`), owned by the class in the chain that declares
    the field. A name counts in the files that see the same declaring files
    (two resources' own `Config` classes stay apart); a field is looked for
    only in the resources that name its class. The open documents' text wins
    over the disk. Rename refuses a library or builtin name, a taken or
    invalid new name, an escrow resource in scope, a search over the step
    budget, a field name the class chain already has, a site whose value may
    also be another class with the field (`---@type A|B`), and a field when
    any same-named access in scope is on a value of unknown type (an untyped
    parameter, a call's result, a value stored in a field, a constructor,
    local or global table handed to a call, returned or stored elsewhere); LuaLS
    renames what it finds instead. Continued doc lines (`---@type {` over
    several lines) keep each name's own offset. On corpus D a field
    search reads the server in 0.5 to 0.9 s. A call's later values
    (`local a, b = f()`) and a `---@generic T` returned as `T` (the argument's
    class) are followed too.
  - Done: lint (`crates/ide/src/lint`, one walk over the tree feeds every rule):
    15 LuaLS diagnostics that need no types (`undefined-global`, `lowercase-global`,
    `unused-local`, `redefined-local`, `duplicate-index`, `count-down-loop`, `deprecated`, ...)
    and 50 FiveM / sandbox / manifest / export / framework / ox_lib / performance / naming rules, listed with
    levels and fixes in [RULES.md](RULES.md); a test fails when a rule has no row
    there. Globals are resolved across files per resource and side (phase 6).
  - Check: unit tests for every rule (most with negative cases), and the corpus:
    hits on corpora A, B and C were read rule by rule (every hit of the
    rare rules, samples of the frequent ones such as `trailing-space` or
    `fivem/backtick-hash`), and each false-positive class found was fixed or the
    rule narrowed (manifest directives, globals used across files or by escrow
    files, ox_lib / framework imports, `for` headers, `exports["x"]`, count-down
    loops with negative literals, own functions named like natives). The hits
    read include real bugs in those servers' code
    (undefined `ok` / `multiplier`, a trailing comma that turns a call into a
    value, `source` after `Wait`, `local _, b = c and f() or g()` truncating to
    one value, duplicate table keys).
- [x] **5. Types:** LuaCATS doc parser, type engine (semantics of LuaLS `script/vm`,
  not its memory model), Lua 5.4 standard library meta, hover, completion,
  signature help, type diagnostics.
  - Done: the embedded library (`crates/ide/library`, 150 files, 5 MB): LuaLS's
    Lua 5.4 meta and fivem-lls-addon's natives (about 14,700 functions with game
    and side) and runtime, generated by `tools/gen_library.lua` (applies the
    `---#if` / `#DES` templating of LuaLS meta) and indexed on first use.
  - Done without types: hover (library declarations and docs, locals with their
    leading comments), completion (locals in scope, the file's globals, keywords,
    library globals filtered by side and game, `a.` fields from the library and
    from the file) and signature help (library functions, active parameter, even
    in an unclosed call), in `crates/ide/src/assist.rs`.
  - Done: the LuaCATS parser (`crates/ide/src/luacats.rs`: every tag of LuaLS's
    doc grammar, the full type syntax, multi-line `{`/`(` types; over the
    corpora 17,059 files and 124,992 tags parse, the only errors are the
    authors'), `---@class` / `---@field` / `---@operator` / `[K]` index fields /
    class generics in the file summary.
  - Done: types across the workspace in the query (`Base::Class`, `fun` types,
    weak `---@return table` not hiding the value returned, values stored under a
    computed key, class bound to a local inside a constructor, library classes
    such as `vector3`, natives' `---@return`): completion after any expression,
    `: type` on hover for locals and parameters. ESX 1.12.4
    `ESX.GetPlayerFromId(1).` lists the 74 members of `xPlayer` in about 5 ms;
    1.13.4 (`---@class xPlayer: StaticPlayer`) its 79.
  - Done: single-file inference (`crates/ide/src/types.rs`): literals and
    operators (with `---@operator`), multiple returns, `---@generic` binding from
    arguments and iterator state, `pairs` / `ipairs` and other iterators, flow
    narrowing (`if x then`, `x and`, `if not x then return end`, `assert(x)`,
    `type(x) == 'string'`, writes in earlier branches), `---@cast`,
    `--[[@as T]]`, aliases; memoized per expression, so `s = s:gsub():gsub()`
    chains stay linear. Checked by `crates/ide/tests/luals_types.rs` against
    LuaLS's `test/type_inference` (610 cases, extracted by
    `tools/extract_luals_types.py` with the LuaLS settings each runs under:
    `expandAlias`, `enumsLimit`, `inferParamType`, `runtime.special`): all 608
    scored cases pass. Not scored, each with its reason in `NOT_SCORED`: the
    `??` operator case (`runtime.nonstandardSymbol`; CfxLua's lexer,
    `ref/cfxlua/llex.h`, has no `??` token, and its `?` is only safe
    navigation) and `function f(...args)` (Lua 5.5 named
    varargs). The list of passing cases is kept so a regression fails the test. The inferred type prints as LuaLS prints it:
    union members sorted (basic types first, `nil` last), five then
    `...(+N)`, aliases expanded.
  - Done: `undefined-doc-name`, silent when the resource or one it depends on
    or imports from has escrow files (corpus A's tgiann-core declares
    `ChangeClotheData` in an escrow file). 128 hits on the five corpora, all
    read: ox_inventory / ox_target types their releases do not ship
    (`inventory`, `OxServerItem`, `OxTargetBoxZone`, ...), Qbox's `Source` in a
    server without qbx_core, a type from prp-minigames that is not installed,
    descriptions written where the type goes (esx_license's
    `---@param licenseType license type`), `func(t: Item)` for `fun(...)`.
  - Done: the type diagnostics, on a compatibility check after LuaLS's
    `vm.canCastType` (`Infer::cast`: nil is not checked, as with
    `Lua.type.weakNilCheck`; `unknown` anywhere keeps a rule silent; integer and
    number mix; a class and a table fit each other): `param-type-mismatch`,
    `assign-type-mismatch`, `cast-local-type`, `return-type-mismatch`,
    `missing-fields`, `need-check-nil`, `undefined-field`, plus
    `missing-parameter` / `redundant-parameter` across the workspace,
    `missing-return` / `missing-return-value` / `redundant-return-value`,
    `discard-returns`, `duplicate-set-field`, `close-non-object`,
    `newfield-call`, `undefined-doc-class`, `circle-doc-class`,
    `duplicate-doc-alias`. Each is narrower than LuaLS where the inference
    would guess (RULES.md lists every deviation): `undefined-field` on
    classes this file alone declares or only other readable files declare,
    values the flow may have narrowed (names, `a or b`) left alone,
    upvalues not followed. LuaLS's `test/diagnostics` (537 cases, each run
    with the LuaLS switches its test sets, `crates/ide/tests/luals_diags.rs`):
    529 pass by default and all 537 with `cfx.lualsCompat` on (the
    deliberate deviations below, LuaLS's behaviour behind one switch: nil
    checked as LuaLS does, a local typed by its first value, `unpack`
    deprecated, empty bodies, every unknown `---@diagnostic` code); the Lua
    5.5 `global` case is not scored (CfxLua is 5.4). Over the five corpora the
    new rules give 440 hits (194 `redundant-parameter`, 86
    `missing-parameter`, 52 `missing-return-value`, 32 `duplicate-set-field`,
    31 `need-check-nil`, the rest under 20 each), read in buckets by cause,
    every hit of the rarer rules read (`need-check-nil`: 18 where the doc
    allows nil and nothing checks it, 13 behind a flag variable or a
    `#(x or {})` loop, the known gaps); they include real bugs
    (a `---@return boolean` function with no final return, calls with more
    arguments than the function takes, a number passed to a `---@param`
    string, a field ESX's own progress bar reads but its class does not
    declare).
  - Done: the rest of LuaLS's diagnostic codes: `inject-field`, `invisible`,
    `cast-type-mismatch`, `global-in-nil-env`, `undefined-env-child`,
    `different-requires`, and off by default as in LuaLS `await-in-sync`,
    `not-yieldable`, `incomplete-signature-doc`, `missing-global-doc`,
    `missing-local-export-doc`, `global-element`, `no-unknown` (a configured
    severity or `diagnostics.neededFileStatus` turns them on). Also off by
    default: `name-style-check` (`Lua.nameStyle.config`), `spell-check` (LuaLS's
    two dictionaries, `Lua.spell.dict`, quick fixes) and `codestyle-check` (the
    formatter run in EmmyLuaCodeStyle's diagnostic mode, with the file's
    `.editorconfig`); on 158 server files all three give LuaLS 3.19.2's
    findings (9,862 of them, with and without a name-style config), the one
    difference the end column of "must end with new line". `codestyle-check`
    was also compared on 42 of those files under four more `.editorconfig`s
    (tabs, 2 and 3 space indent, both quote styles, the three semicolon modes,
    call parentheses `always` and `remove`, `insert_final_newline = false`):
    4,531 to 7,819 findings each, same as LuaLS but for that end column; the
    run found one difference, fixed: LuaLS keeps only the first finding of a
    code at one place (`mark[result.start]`), which now holds for every code.
    `diagnostics.groupSeverity` / `groupFileStatus` work with LuaLS's groups
    and precedence. `unnecessary-assert` too, which LuaLS 3.19.2 has but does
    not register; ours only flags values the code fixes (literals, table and
    function expressions, library functions present on the file's side and
    in Lua 5.4), because LuaLS's type-based version flags guarded lookups and
    `---@param` checks (on the test servers: 113 findings, all of the
    `local lower = assert(string.lower)` kind, in menuv). `deprecated` also
    sees the file's own `---@deprecated` definitions and marks `T.x` / `T:f` whole, as
    LuaLS does. `inject-field` takes the object's type where it is written
    (`x = x or {}` makes it `C|table`, which takes anything). Over the five
    corpora: 19 hits, all fields ox_inventory and ox_target write that their
    classes do not declare. LuaLS 3.19.2 (`neededFileStatus` `Any!`) on the
    same resources gives 17 of them and about 80 more; ours stays narrower
    (one class per file, no shapes guessed).
  - Done: LuaLS's hover and completion cases
    (`crates/ide/tests/luals_assist.rs`, extracted by
    `tools/extract_luals_cases.lua`), with a list of passing cases. Hover moved
    to LuaLS's layout: `function f(a: any)` plus `  -> T` return lines,
    `local x: T = literal`, loop variables as locals, `(parameter) a: any`, a
    constructor's fields in source order or a class's `---@field`s by name (50
    at most); 25 -> 75 of 190 cases exact, 66 -> 92 of 140 on the type alone.
    Completion: 54 of 207 (CFX natives dropped from our list, LuaLS's call
    snippets from its); `s:` on a string offers the string library, nothing
    while naming a parameter. The rest is LuaLS-specific: word completion
    (`Text`), its item kinds (`Enum`, `Property`), snippets, string enum
    arguments.
  - Done: completion 54 -> 207 of 207 (`crates/ide/src/doc_complete.rs` and
    `assist.rs`): LuaLS's fuzzy `matchKey`, its item kinds (a global or field
    given a literal is `Enum`, a function `Function`, one only read here
    `Text`, table keys `Property`, values `EnumMember`), word completion
    (`showWord`: `Fallback` in the editor as LuaLS ships it, `Enable` in the
    harness as its tests run), doc comments (tags, types, `@param` names,
    `@cast` locals, `@diagnostic` modes and codes, `@operator`, the `---`
    function snippet), literal values and table keys a position takes
    (`---@alias`, `---@enum`, `---|` lines, overloads, class `---@overload`s,
    `` `T` `` generics bound from a string), the trigger rules (after `(`,
    `,`, `{`, `#`, `@`, `|` or a space only those values), `continue`, the
    `do` of a `while` / `for`, names with non-ASCII characters (read with a
    `UNICODE_NAME` error, as LuaLS does). How the harness scores: snippets and
    LuaLS's `function` call snippets are dropped on both sides (ours are
    written for CfxLua), globals score as `Field`, the trigger is the
    character before the cursor as in LuaLS's tests. Two of the three cases
    run with a switch are scored too (`runtime.version` and `unicodeName`
    only change the `textEdit`): 209 of 209. Not scored: the `callSnippet`
    case (it lists only a call snippet, which is left out on both sides),
    LuaLS's `ContinueTyping` follow-up requests and its `<function>`
    placeholder items. A completion in a 1 MB data table costs about 25 ms; the
    re-parse with a probe name runs only where a typed value is asked for.
  - Done: hover 75 -> 184 of 184 scored cases exact (`crates/ide/src/types/hover.rs`,
    `consts.rs`): LuaLS's titles (`(global)`, `(field)`, `(upvalue)`,
    `(self)`, `(method)`), literal values (`= 1|2`, escapes, `0xff` as `255`,
    constants folded through operators and calls), table shapes sorted as
    LuaLS sorts them (50 at most, `...(+n)`), fields reached through
    `setmetatable` and `__index`, library signatures with their doc types and
    aliases expanded, a library table global with its members, `require` of a
    library module, string types with the quote they were written with,
    union members in LuaLS's order, `{...}` as an array of the vararg type,
    `---@vararg`, `---@param` above a `for`, a `---@type` at the end of the
    line, `---|` lines under a `---@type`, names inside doc comments
    (`(class) A`, `(enum) A`, `(alias) A Expand to T`, `---@see A.x`), the
    `function` keyword, a method of a string value (`('x'):sub`), and a call
    that only an `---@overload` fits (`local f: fun(x: number):number`). Not
    scored, with their reason in `HOVER_NOT_SCORED`: 29, 30 and 107 (LuaLS's
    Chinese locale text), 40 and 43 (CfxLua's `utf8` has `strcmputf8i` and
    `strlenutf8`), 58 (`_G` holds the natives in FiveM), 191 (Lua 5.5 named
    vararg), 192 (Lua 5.5 `global *`), 139 (LuaLS reads `//` as a comment
    under `runtime.nonstandardSymbol`; in CfxLua `1 // 2` is floor division,
    0). Case 140 runs with `Lua.hover.expandAlias` off, which the server reads
    from the client's settings (`local uri: uri` instead of `string`).
  - Done: inference 374 -> 397: `---@overload` resolution by argument count and
    types (literals compared as literals), a parameter without `---@param`
    typed from its overloads, an overriding method's parameters from the class
    or a parent (depth-bounded), `C:new()` on `function C.new(self)` binding
    `---@param self T`, a function returned under `---@return fun(...)`, a
    function in a `---@type {[integer]: fun}` constructor, `...` under
    `---@param ... T`. No change on the corpora.
  - Done: inference 397 -> 408: a `---@cast` standing alone between blank
    lines, `local x ---@type T` on one line, `a and b` / `a or b` as LuaLS
    types them (`b` plus what of `a` is falsy; what of `a` is truthy plus `b`),
    `true` / `false` locals never written again read as their value. On the
    corpora two new `param-type-mismatch` hits, both real (a `table<string, _>`
    key passed as a `number`, a value that may be `false` passed on).
  - Done: inference 408 -> 414: the falsy side narrows (`if not x`, the
    `else` of `if x`, `x == nil`, `not x and x`), a truthy `boolean` is
    `true`, a `type(x)` test inside `a and b` narrows. On the corpora one
    `param-type-mismatch` false alarm gone (`x ~= nil and type(x) == 'number'`).
  - Done: inference 414 -> 608 of 608: values past a call's last `---@return`
    (`unknown`, `unknown|nil` when another `return` is fixed), operators of
    generic classes (`Box<string>`, open `<T>` on a bare generic class, an
    operand taking a subclass), `stringlib` members on string values, overload
    choice (by argument types and literals, method overloads through the
    object, a method written twice chosen by its arguments), generics bound
    through returned `fun`s, callbacks and functions passed by name, a
    `list<T>` return carrying its parent table, members written onto a class
    table seen through an instance (all writes of an `a.b.c` path, `function
    a.b.c()`, the class variable), discriminated unions (`obj.type == 'a'`),
    nil comparisons splitting `T|nil`, contradictions (`not x and x`),
    `x or error()`, `os.exit` / `error` leaving a branch, `---@cast` on
    globals and `+?`, `(partial)` aliases, the alias view as LuaLS shows it
    (`Lua.hover.expandAlias`), union print order, `---@type _`, and
    `Lua.runtime.special` (a name standing for `assert`, `error`, `os.exit`,
    `type`, `setmetatable`, `pcall`, `xpcall`, `rawset` or `require`; read from
    `.luarc.json` and the client's settings, used by the diagnostics and hover). No `+` / `-` line on the five corpora at the end.
  - Done: `Lua.doc.privateName` / `protectedName` globs for `invisible`, from
    `.luarc.json` or the client's settings, on `---@field`s and on the class's
    own table fields (LuaLS fixtures 6-9 give the same results through the
    CLI; the diagnostic harness does not score cases with settings), and
    with `Lua.doc.regengine` `lua` as Lua patterns (`string.find`; a port of
    `lstrlib.c`'s matcher, `ide/src/luapat.rs`; fixture 10 in a unit test).
  - Done: `package` visibility across files, as LuaLS's `vm.isVisible`
    compares them: a `---@field package` field, a field written on the class
    under `---@package`, or one named by `Lua.doc.packageName`, used from a
    file other than the one declaring the class, reports `invisible` (`Field
    `x` can only be accessed in same file ...`).
- [x] **6. FiveM layer:** `fxmanifest.lua` resource model, client / server / shared
  sides, natives, exports, events, resource-scoped types (below), escrow files
  skipped.
  - Natives and runtime globals come from overextended/fivem-lls-addon (MIT,
    regenerated weekly): `library/natives/**` carries a `client` / `server` tag
    per native (for wrong-side calls), `library/runtime/*.lua` types `Citizen`,
    `exports`, events, `json`, `msgpack`, `promise`, vectors and the manifest
    directives.
  - Done: manifest reader (sides, `files`, globs incl. `**`, `@res/file` imports,
    dynamic manifests detected), workspace model (`crates/ide/src/workspace.rs`:
    every resource under the workspace folders, escrow files, per-file side, game
    and visible globals, updated on change, delete and manifest edits), side-aware
    native checks, the sandbox rules and the ox_lib suggestions.
  - Done: the workspace API index (`crates/ide/src/api.rs`, `workspace/query.rs`).
    Each file keeps a summary of what it defines: globals, file-level locals,
    table fields, function signatures, the module's return, exports (`exports()`
    calls, manifest `export` entries, `for k, v in pairs(T) do exports(k, v)`,
    wrappers registering `__cfx_export_<res>_%s`), events and leading doc
    comments. A query follows these across files and resources under a step
    budget: `exports.res:Name()` through `provide`, values returned by exports,
    `require`d modules, ox_lib's lazily loaded `lib` modules. It feeds completion,
    hover, signature help and go-to-definition, the export / deprecation /
    framework rules and the MCP `exports` / `members` / `events` tools. Literal
    exports of JavaScript scripts are read too; a resource with a computed
    JavaScript export or a .NET script counts as not fully known.
  - Done: event names (completion inside event calls, definition from a trigger
    to its handlers and back, references), fxmanifest.lua checked against the
    disk.
  - Measured: corpus A `check` 2.2 s and about 140 MB peak (1.8 s and 117 MB before the
    rules; 66 MB before the index); editor features at every 20th `.` / `:` of
    corpus A, 19,336 positions, slowest 83 ms. After the type layer (2026-11-17,
    warm, against the commit before it): corpus A `check` 2.8-3.3 s either way;
    the slowest editor position is still `exports["tgiann-phone"]:` in
    tgiann-realparking (152 exports): complete + hover + definition about
    85 ms in both builds, 79-138 ms in gate runs depending on machine load, so
    the 100 ms line is not met there every run. After the inference work of
    2026-11-19, interleaved with the v1.0.0 build: corpus A `check` 3.7-3.9 s in
    both (the machine is slower than in the earlier lines), gate slowest 96 ms
    at the same position. With inference at 608 of 608 (2026-11-19,
    interleaved with the v1.0.0 build, three runs each over the whole test
    server): `check` 3.04-3.09 s against 2.72-2.86 s for v1.0.0; gate 0 bad,
    slowest editor position 82 ms (the same one), slowest inlay window 60 ms.
  - Checked against: corpus A (Qbox: qbx_core 1.23 with its qb bridge, ox_lib 3.39),
    corpus B (qb-core). ESX: see the ESX Legacy 1.12.4 / 1.13.4 check below.
  - Done: `fivem/net-event-same-side` (a server net event that only server code
    fires). On the corpus it found `esx_license:addLicense` in ESX's own addons
    (any client can grant itself a licence), Discord-log events and framework
    `PlayerLoaded` handlers clients can send.
  - Checked against ESX Legacy 1.12.4 and 1.13.4 (two test servers): `ESX` from
    `exports.es_extended:getSharedObject()` / `@es_extended/imports.lua`
    completes per side; exports registered through tgiann-core's `Export`
    (both first-letter casings) and minified JavaScript with an aliased `exports`
    are handled.
  - Done: `esx/shared-object-event` (Information): `TriggerEvent('esx:getSharedObject', cb)`
    when the workspace's `es_extended` exports `getSharedObject`. Both versions
    still answer the event; 1.12.4 prints a warning on every use. Two hits on
    an ESX Legacy corpus (tgiann-sellnpc, dpemotes).
  - Done: `fivem/unchecked-net-arg` (Warning): a server net handler passing a
    parameter it never read before into `addMoney`, `addAccountMoney`,
    `addInventoryItem`, `AddItem`, `setJob` and the like. 23 hits on the five
    corpora, read one by one: most are item names and amounts the client
    chooses (`tgiann-chair:give-chair`, `opod-artHeist:GiveInventoryItem`,
    `zeu:rcCarAl`), `qb-admin:giveWeapon` with no permission check, a stash
    deposit that adds any weapon and count the client names before removing
    it from the player (`tgiann-stashhouse:putStockItems`), item metadata from
    the client. Where something is checked first (an item removed, a distance
    to the heist), the item name or the count still comes from the client;
    an unused `key` parameter checks nothing. `setJob`'s duty flag
    (codem-phone) is no longer reported. `fivem/source-65535` and
    `fivem/client-net-no-source-check` not adopted (reasons in RULES.md).
  - Done: `perf/closure-in-loop` (Hint; a closure given to a Lua library
    function in a loop that never waits, capturing nothing of the loop: 10
    hits, all `table.sort` / `pcall` comparators) and `perf/global-in-loop`
    (off: about 700 hits per server, mostly loops that run once).
  - Done: resource-scoped types. A class is looked up in the file's own
    resource, then in the resources its manifest names (`dependency`, `@res/`
    imports), then in the whole workspace; two resources declaring the same
    `Config` no longer mix. Globals were already per resource and side.
  - Done: aliases across files. A file's `---@alias` and `---@enum` types are
    kept in its summary; the type diagnostics of a file see those of the other
    files of its resource and of the resources its manifest names (the file's
    own of the same name win). On the corpora this adds one real finding, twice
    (two copies of tgiann-bank): a payload typed `businessName:
    BankHistoryText` (`string | table<string, string>`) passed to a handler
    whose doc says `businessName: string`.
- [x] **7. Rest of LuaLS + release:** code actions, inlay hints, workspace
  diagnostics, `.luarc.json` and `Lua.*` settings compatibility, CLI `check`,
  GitHub Action (SARIF), GitHub release, VS Code Marketplace (publisher `tgiann`,
  owner decision).
  - Done: quick fixes and "disable for this line / file" code actions;
    `.luarc.json` / `.luarc.jsonc` and `Lua.diagnostics` (`enable`, `disable`,
    `severity`, `globals`, flat or nested keys); `---@diagnostic` comments.
  - Done: `cfx-lua-ls check <paths>` with `--format text|json|sarif`, `--level`,
    `--fail-on`, `--fix`, `--all-files`. corpus A (3,922 files, 404 resources) in
    1.1-1.6 s and about 65 MB peak; LuaLS needs 33 s and 1 GB on a sixth of it, but
    it also infers types; with the type layer done, corpus A's `check` takes
    3.7-3.9 s (phase 6).
  - Done: `cfx-lua-ls mcp`, a Model Context Protocol server (stdio) for AI
    agents: `check` (diagnostics of a path or unsaved text, with fixed text),
    `lint_snippet` (code before it is written to a file), `native` (look up or
    search natives with side and docs), `rules`, `resource_info`, and over a
    folder of resources `exports`, `members`, `events`.
  - Done: workspace symbols (globals, their fields, exports, event handlers;
    fuzzy), the MCP `symbols` tool, exports in `resource_info`, and a kept MCP
    workspace: a folder scanned once is refreshed from file sizes and times
    (corpus A: first call 1.2 s, later ones about 0.27 s, most of it listing the
    folder).
  - Done: inlay hints (parameter names of natives, library, file and workspace
    functions; the type of a local whose value does not show it), off unless
    `Lua.hint.enable`, as in LuaLS; `Lua.hint.paramName: "Disable"` leaves the
    names out; the VS Code extension sends `Lua.hint`, and the server asks the
    client to fetch hints again when it changes. Labels drop `unknown`, skip
    unbound generics and show long table shapes as `table`; parameter names
    line up for `obj:f()` on `function obj.f(self, a)` and the reverse.
    Questions to the workspace stop after 40 ms per request (so a request
    near the limit may show a hint more or less from one run to the next).
    Gate, a 4 KB window at a time: corpus A 163,935 hints, slowest window 62 ms;
    ESX 1.12.4 184,522, slowest 85-149 ms by machine load (the 149 ms window,
    tgiann-phone-apps arcade, measures 44-66 ms alone); ESX 1.13.4 32,605,
    slowest 34 ms.
  - Done: `.github/workflows/ci.yml` (tests and clippy on
    Linux and Windows, the extension's type check and build);
    `.github/workflows/release.yml` (release-please; on a release, the server
    for Windows x64, Linux x64 and macOS arm64 / x64 attached to the GitHub
    release, a VS Code extension per platform with the server inside, and the
    Marketplace upload through Trusted Publishing); `action.yml`, the
    repository as an action (downloads a release, runs `check`, uploads SARIF
    to code scanning, fails at `fail-on`).
  - Done: the repository is pushed (private, a fresh history without local
    paths) and v1.0.0 is released: the server for the four targets and a
    `.vsix` per platform on the GitHub release; CI runs on every push.
  - Marketplace: the `tgiann` publisher has a Trusted Publishing policy for
    this repository and `release.yml`; the release workflow's `publish` job
    sends each platform's `.vsix` with `vsce publish --oidc` (vsce 4.1.1), so
    no token is stored (first upload: v1.1.0). Azure DevOps global PATs, the
    earlier `VSCE_PAT` route, are being retired. The same job sends them to
    Open VSX (Cursor, VSCodium, Windsurf) with `ovsx publish
    --trusted-publishing`; Open VSX trusts a publisher only for an extension
    that already exists, so its first version is uploaded once by hand with a
    token.
  - Done: ai-lib (ai-core's library). `aiLib.` lists the modules of the
    file's side (`lua/<side>/<name>.lua`, else `lua/shared/`), `ai/wrong-side`
    reports a module of the other side, `ai/cache-*` point at `aiLib.cache`
    (ox_lib's `cache` rules stay off in those files), `aiLib.onClientEvent` /
    `onClientCallback` handlers take the sender first (unchecked-net-arg and
    the argument count skip it), and callbacks join the event index as
    `aicore:cb:<name>` (completion without the prefix, definition).
  - Done: TypeScript resources (`tsconfig.json` or `package.json` beside the
    manifest). A scan of their `.ts` sources (comments, strings, templates and
    regular expressions stepped over; `node_modules`, `dist`, `web` and test
    files skipped; the side from a `client` / `server` / `shared` folder) reads
    `exports(...)`, `registerExport(...)` with its twin casing and
    `provideExport(...)` with the parameters and JSDoc, and the events of
    `onNet` / `emitNet` and the lib's callbacks. Their export list never
    counts as complete (a computed name is not seen), and their events
    silence the argument-count and same-side rules. An edited, new or deleted
    `.ts` file reads its resource's index again (the editor's file watcher,
    the MCP server's disk stamp).
  - Done: each file's manifest side is kept in its entry; matching the
    manifest's globs again for every file of a state was most of a check on
    ai-core (5.5 s to 4.2 s for 1,322 files).
- [x] **8. Game assets:** stream files and the game's own model and animation
  names (owner request, 2026-12-02). Readers written from scratch (see
  `CLAUDE.md`). Each step ships off by default until its check passes.
  - Rule for "does not exist": a diagnostic on correct code is a bug, and most
    servers hold escrow stream files that cannot be read. So a name is known
    from a file name even when the file is encrypted (`my_prop.ydr` proves
    the model, `x@y.ycd` the dict); an unknown clip is reported only when the
    dict's clip list was actually read; an unknown model or dict only as a near
    miss ("did you mean"); and only on literal arguments of natives that take a
    model or an animation, never on a bare `joaat` or back-tick hash.
  - 8a. Container: classify every stream file by its header (`FXAP` escrow,
    `RSC7` with the resource version its type expects, XML, empty, unknown)
    and give the reason it is skipped; `RSC7` sizes from the flags, raw
    deflate with a cap; every offset, count and pointer bounds-checked, no
    panic. Check: a gate over every stream file of corpora A-E plus truncated
    and bit-flipped copies, zero panics.
    Done: crate `cfx-lua-assets` (`open`, `classify`, bounds-checked pointer
    reads), `cargo run --release -p cfx-lua-assets --example assets_gate -- <folders>`.
    The page-size formula matches the inflated length of 56,611 of 56,630
    resources; the other 19 hold a little more data than declared, and the
    declared pages are kept. Corpora A-E: 135,347 files, 62,170 read, 73,072
    escrow, 94 not a resource (zero headers), 3 empty, 8 XML; 435,190 damaged
    copies, 0 panics (28 min with the copies). Every resource has one version
    per type (165 ydr / ydd, 162 yft, 13 ytd, 46 ycd, 43 ybn, 2 ymap / ytyp);
    no Gen9 file in the corpora.
  - 8b. Names: workspace index of stream file names (models, dicts, `ytyp`
    archetypes; file names only at startup, contents on demand); game lists
    generated offline by a `tools/` script from Legacy and Enhanced (their
    union), names only, compressed into the binary; completion and a hover
    that says where a name comes from (game or resource). Check: size of the
    embedded lists, corpus A startup against the 70 MB / 1.2 s baseline.
    Done, behind `Lua.cfx.gameAssets` (on by default):
    `tools/gen_game_names.ps1` writes `crates/assets/data/*.deflate` (Legacy
    then Enhanced into the same folder: 123,747 models, 159,500 archetype
    hashes, 21,533 dicts, 290,693 clips with lengths; 2.1 MB in the binary,
    inflated on first use in 30 ms, about 12 MB once loaded). Archetype
    names in `.ytyp` are hashes only, so a model is known by its `.ydr` /
    `.yft` file name or by the hash of the name written. `ide::assets` finds
    the model / dict / clip arguments of 30 natives and ox_lib calls
    (`joaat` / `GetHashKey` only inside a model argument); the workspace
    indexes `stream/` of every resource by name (corpus A: about 95,000 files,
    +10 MB, no measurable time); completion (stream names first) and hover
    (GTA V / which resource, `(encrypted)` for escrow files, clip length).
    The file watcher and `update_stream` keep the index current; the MCP
    server reads the stream folders again before an asset question
    (`reindex_stream`). MCP tools `asset` (where a model / dict / clip comes from, with LOD and clip facts) and `stream_audit` (8d). On by default since 4efed55 (owner decision).
  - 8c. Clips: `ycd` clip names and durations; the unknown-clip rule above.
    Done (behind `cfx.gameAssets`): `ycd::clips` (layout in its module doc,
    found from known names, hashes and times in real files). Against
    CodeWalker's export of all 9,133 readable `.ycd` of corpora A-E: 13,633
    single and 5,287 list clips, every name, start, end, rate and length
    equal. Some files keep a clip by hash only (no name pointer) and some
    list clips declare length 0 (the longest part is used); the generator
    marks dicts with unnamed clips (`*`, none in the game today). The
    `idle_a:1 / idle_b:10 / idle_c:15` lengths of a game dict were checked
    against their parts (15.03-16.03 s and so on). A stream `.ycd` replaces
    the game's dict of its name; an unreadable one silences the rule.
    `fivem/unknown-anim-clip` (warning; "did you mean", or the sibling dict
    that has the clip), `fivem/unknown-model` and `fivem/unknown-anim-dict`
    (hints, only with a name within two edits). On corpora A-E: 2 findings,
    both real (`RemoveAnimDict('apickup_object')`, and `exit` asked of
    `amb@prop_human_bum_bin@idle_b`, which only has `idle_d`). Gate with page
    damage (`assets_gate`, every 3rd resource): 269,555 damaged copies, 0
    panics, 3.7 min.
    Models widened (2026-12-04): the model positions are the 112 GTA V and
    CFX natives whose model parameter the native library types
    `integer | string` (was 12), plus the ESX, QBCore, ox_lib and
    tgiann-core spawn helpers; backticks count like `joaat`; a hash in a
    table field named like a model is checked. Only completed and hovered: a
    plain string in such a field (on the five corpora 20,675 `model = '...'`
    fields, many not game models), a `GetEntityModel` comparison and the
    natives that ask (`IsVehicleModel`, `IsPedModel`, `IsModelValid`, ...):
    a HUD asking `IsVehicleModel(v, `windsurf`)` is correct on a server
    without that addon, and the first run flagged exactly that (5 of 7
    findings). A number in a model position hovers as the model with that
    hash. Short names (up to four letters) allow one edit, not two (`gtr` was
    offered `fcr`). The asset lints, hover and completion are off in RedM
    resources (they were not gated before). On corpora A-E: 2 new findings,
    `tampa5` and `bimx` in a rental config that spawns them on a server
    without those models; check times unchanged (base and new back to back).
    A config of 1,000 unknown names alone takes 0.27 s (0.07 s without the
    rule): the "did you mean" scan uses a bounded distance (heap for names
    over 128 letters; game dict names reach 102), a character-set filter and
    the game's names indexed by length (7.5 s with the old full distance).
    `.ytyp` archetype names and `vehicles.meta` `modelName` were not added:
    no finding on the corpora depends on them.
  - 8d. Asset facts and stream audit: `ydr` / `yft` / `ydd` (polygons,
    vertices, LODs, embedded textures), `ytd` (texture names, sizes, formats)
    in hover; `stream/*` rules (oversized `ytd`, the same stream file in two
    resources, ...) from the CLI and on request in the editor.
    Done: `ytd::textures` (name, size, format, mip levels) and
    `drawable::{ydr, yft, ydd}` (LOD models, geometries, vertices, indices,
    triangles, shaders, embedded textures), layouts in the module docs. Against
    CodeWalker on every readable file of corpora A-E: 20,341 of 20,342 `.ytd`
    (93,448 textures; the other has a name that is not UTF-8, now read
    lossy), all 10,943 `.ydr` and 813 `.ydd`, 8,461 of 8,462 `.yft` (the
    other has an empty geometry, count 0 in both places, whose vertex data
    pointer is the same as another geometry's; CodeWalker reports that one's
    5,035 vertices for it, ours the file's 0). `read_system`
    inflates the system pages a piece at a time (a 40 MB `.ytd` costs a few
    KB of reading; equal to the whole-file read on all 62,170 files in the
    gate). Model hover adds the stream file's LODs, triangles and embedded
    textures. `stream_audit`: `stream/unreadable`, `stream/oversized`
    (FiveM's 16 MiB warning; sizes equal to the server log on all 274 warned
    files of corpus A still the same; the other warned files are escrow, gone,
    or changed after the log), `stream/duplicate` (one per name;
    information when the sizes match); CLI `cfx-lua-ls stream`, the
    `cfx-lua-ls/streamAudit` request behind "CfxLua: Check Stream Folders"
    (findings in Problems on the stream files), MCP `stream_audit`; results
    cached by size and time. Resources inside another resource's folder are
    left out of the stream index and the audit (FiveM does not start them;
    the server log has no warning for a 32 MiB `.ytd` in one). A version
    GTA V Legacy does not have is a warning (it may be an Enhanced file).
    Corpus A: 40,486 files (21,354 escrow) in 7.1 s, 3.3 s again; 48
    unreadable (45 extracted copies without the header, 2 saved as text, 1
    empty), 275 oversized, 2,180 conflicting and 416 same-size duplicates.
  - 8e. Viewer: a VS Code custom editor fed by the server (no second parser in
    TypeScript): 3D model, `ytd` texture preview, `ycd` clip list with
    durations and bones; an `FXAP` file shows "encrypted, no preview".
    Done: `ydr` / `yft` / `ydd` / `ytd` / `ycd` open in the CfxLua Asset
    Viewer by default (owner request: no "open anyway" for a binary file;
    "Open With" still offers the text editor). The page asks the
    `cfx-lua-ls/assetView` request one part at a time (`info`, `mesh` per LOD,
    `texture` per texture); the extension puts the document's own path on
    every request. Meshes are positions and indices only (WebGL 2, flat
    shading from screen derivatives); textures go to the GPU as they are
    (DXT1/3/5, BC4/5/7; the first mip at most 1024 wide) or as RGBA8 for the
    plain formats, "no preview on this GPU" when the extension is missing.
    The vertex data pointer is `+0x20` of the vertex buffer: `+0x10` is the
    same in most files and null in 179 of 1,559 sampled geometries. Mesh
    reader on corpora A-E (`assets_mesh` example): 21,527 files, 25,190
    drawables, 113,324 geometries, 2 left out (the `pbgjv` empty geometry
    above); the decoded box equals the stored one on 23,376 drawables, lies
    inside it on 510 and goes outside on 1,298 (372 `ydr`, mostly map
    pieces). The outside case is the file's own box: CodeWalker reads the
    same vertices (`cs4_07_glue_02.ydr`: one geometry, the same 4 vertices)
    outside the box the file stores. `media/fixture.html` runs the page in a
    browser with a cube, a checker texture and a clip list. The mesh and
    every texture mip are in the damage gate (gate3: 0 panics).
  - 8f. Playback (owner request): the freemode skeletons (`mp_m` / `mp_f`:
    bone names, ids, parents, rest pose; a few KB, generated by the tools
    script like the name lists) embedded, and `ycd` animation channels
    decoded to play a clip on a stick figure in the viewer. No ped mesh is
    embedded.
    Done: `tools/gen_skeletons.ps1` writes `crates/assets/data/skeletons.txt`
    (128 bones per ped: name, tag, parent, rest translation and rotation;
    24 KB). `anim` (layout in its module doc): the animation map, the
    sequences and their channels (static quaternion / vector / float,
    quantized float, indirect quantized float through a table, quaternions
    with one component rebuilt or stored whole), and FK by bone tag on the
    embedded skeleton. Checks: a Python decoder written first against
    CodeWalker's XML export of 600 sampled stream `.ycd` and one game dict
    (2,030 sequences, every frame): 208,737 quantized, 97,585 indirect,
    30,859 static float and 94,865 static vector channels and 15,086
    quaternion slots equal; of 48,229 static quaternions 389 differ, all in
    `w` only (at most 0.0002 against 0, float rounding where x, y, z are
    nearly unit). The same holds on the 176 sequences whose slot lists end
    before the block does (filler after them) and on the 613 with a coded
    channel (below), whose 16,578 coded slots are left out of the count.
    The Rust decoder agrees with the Python one on 1,416 animations at the
    first, middle and last frame (4,199 frames, within f32 rounding). The game's
    `cellphone@self` `selfie` at frame 10 puts `PH_R_Hand` at (-0.463,
    -0.538, 0.524), the anchor the ped-anim skill measured in game is
    (-0.462, -0.538, 0.525) (`assets_anim` example). Sequences share one
    frame at each joint: of 611 joints in 216 animations, 610 repeat the
    last frame of one sequence as the first of the next and 1 moves by one
    frame step (quaternions compared up to sign, coded ones left out). The
    animation's frame count is the sum with the shared frames counted once
    in 192 of them and the plain sum in 24. A sequence of 0 frames at the end
    of a dict (16 sequences, one dance) declares bits anyway and is skipped.
    The coded float kind (list 6, in 7.6% of files and 2.3% of channels,
    mostly body bone translations and rotations) is second differences in
    blocks of 64 frames, Rice coded (layout in `anim::linear`). The header
    shape came from rage9-re's notes on GTA VI's class 10 (MIT / Apache-2.0,
    documentation only); the GTA V codes differ (one stream, a Rice
    parameter in place of 8 lanes) and were found from the values. All
    16,578 coded channels of the 600 sampled files equal CodeWalker's export
    (each walked by its length word, which ends exactly at the block's frame
    data); the Rust decoder equals the Python one at the first, middle and
    last frame of the 1,416 animations (1,017 samples with a coded channel);
    the selfie anchor above is unchanged. A channel that does not read
    (damage) stays at rest and the viewer counts it.
    The viewer asks `pose` per clip: the server samples the clip at 30 fps
    (at most 450 frames, lower rate for longer clips) and sends the world
    positions of the 55 `SKEL_*` bones plus the line pairs (about 300 KB for
    the longest clip); the page only draws lines and points, with play /
    pause, a frame slider and the orbit camera. A list clip is shown with the
    part that moves the most body bones; a clip with fewer than half of its
    bone tracks on the ped (an object, a door) says so instead of playing.
    Decoder and FK are in the damage gate: every stream file under the test
    servers folder, 254,867 files, 149,139 read, 645,957 damaged copies
    (every 3rd resource), 0 panics, 8.6 min; again with the coded kind
    decoded: the same counts, 0 panics, 8.3 min.

## Open gaps

- Translation keys: `ox/missing-locale` (ox_lib JSON), `esx/missing-locale`
  (`Locales['en'] = {...}` and `locales/*.lua` files that return a table),
  `qb/missing-locale` (`Locale:new` / `Lang:extend` phrases, nested keys
  joined with `.`) and `fivem/missing-translation` (a resource's own `t` over
  `<config>.langs.<lang>` tables, plus functions passing their first
  parameter to it, by side) are done. Each file's keys are read once with its
  summary, so a check costs nothing measurable (corpus A 4.1 s before and
  after). On the five test corpora: 20 findings (17 places; the ESX addons
  are in two corpora), every one a key no language file has: the ESX addons'
  own bugs, keys missing from tgiann language files, and in an old
  tgiann-core `company.noMoney` (only `noMoneyCompany` exists) and
  `company.removeCommandParamDesc` (it is under `company.command`). The `_U`
  users of the other corpora define `_U` themselves (rcore, gksphone), so the
  rule stays off there. 357 `Lang:t` calls in six qbcore-framework resources
  gave none, and a key planted there was found. A language file edited in the
  editor re-checks the open files. Still not checked, on purpose: keys built at
  run time (`_U('x_' .. n)`), tables written with a computed key (the rule
  turns off for that resource), and a translation function another resource
  exports.
- Keys one language lacks (2026-12-04): `fivem/incomplete-translation`
  (warning) and `esx/incomplete-locale` (hint) at the call, when the key is in
  some language of the resource and not in another. A first version compared
  each language table with the union of all languages and reported on the
  table: 318 ESX findings, most of them keys left in some locales that no code
  asks for any more (`esx_identity`'s `create_a_character` flagged in every
  language). Asking only for keys the code uses removed that noise. On the
  five corpora: 14 in one tgiann script whose `en.lua` lacks every key added
  after its first version (all confirmed by grep), 376 ESX hints in the
  official addons (`esx_property`'s `fr.lua` has no `height`, and so on;
  checked by hand on several). qb-core is left out: its `Lang:t` falls back to
  the fallback locale. The empty `en.lua` of tgiann-support (fixed on
  2026-12-04) is the case this was made for.
- Item names (2026-12-04): `fivem/unknown-item` checks the item argument of
  tgiann-core, ESX and qb-core player calls and of the ox_inventory,
  tgiann-inventory and qb-inventory exports against the workspace's item
  lists, with hover (label, weight, list) and completion. Measured first with a
  throwaway script on the five corpora. Taking every `X.Functions.AddItem`
  gave about 400 findings on one corpus, most of them a market script's own
  `Data.Functions.RemoveItem('market_sell', ...)` and the items of an older
  tgiann-inventory kept in an `itemsData` table; the player must now be a
  local, a resource that defines the method itself is skipped, and `itemsData`
  is read. Exports are checked only when the inventory is in the workspace (a
  bridge's `exports.ox_inventory:AddItem(src, 'money')` on a server without ox
  said nothing true), and `INSERT INTO items` names from `.sql` files count, so
  stock ESX addons stay quiet. Result: 0, 20, 37, 18 and 0 findings, every one
  read: store scripts whose items were never added to the inventory, two typos
  with the right "did you mean" (`kirmizi_kkart`, `hackv22`), and a fuel and a
  weapons script missing their items in a qb-core list. Check times unchanged.
- Addon vehicles (2026-12-04): `data_file` paths are manifest entries now, so
  `fivem/manifest-missing-file` and `fivem/manifest-no-match` check them as
  you type, but only for the types whose path names a file of the resource.
  A first measurement over every type gave 400 to 850 "missing" files per
  corpus: `DLC_ITYP_REQUEST` names a streamed `.ytyp` wherever it is,
  `AUDIO_WAVEPACK` a folder, the audio `.dat` types a `.dat151.rel` file. With
  the path types only: 8, 122, 13 findings, all real (layout and carcols files
  a pack lists and never shipped; 115 of the 122 in ten subpacks of one
  styling pack). The stream audit gained `stream/vehicle-without-model`: a
  `vehicles.meta` its resource lists defines a vehicle whose model is neither a
  streamed `.yft` nor a GTA V model (2, 2, 2 files: police packs whose models
  were left out, and a pack copy dropped inside another resource whose
  `stream/` folder is not at the resource root). Left out: a `.yft` that no
  `vehicles.meta` names (modkit parts are `.yft` files named only in
  `carcols.meta`), and whether a data file is also in `files` (none of the
  five corpora missed one).
- Weapons (2026-12-04, owner asked for the FiveM docs' game references): the
  names come from the game, not the docs. The docs' weapon page lists 113 player
  weapons; on the five corpora it lacks real hashes scripts use
  (`GADGET_PARACHUTE`, `WEAPON_FALL`, `WEAPON_RUN_OVER_BY_CAR`, vehicle weapons).
  `gen_game_names.ps1` now also writes `weapons.deflate`: the `<Name>` items of
  the weapon, ammo, pickup and loadout metas, Legacy and Enhanced (1,112 names;
  Enhanced adds `WEAPON_NEWSPAPER`). The same run picked up 60 models of the
  latest game update. `tools/gen_game_refs.py` writes `refs.txt` from the docs at
  a pinned commit: the docs repository has no licence, so only names, ids and
  short in-game labels are taken, never descriptions or images; hovers link to
  the page. `fivem/unknown-weapon` checks the weapon, component, ammo and pickup
  arguments of 90 natives found from the native library's parameter names and
  checked by signature (`blip`, `pickup`, `checkpoint` there are handles;
  `componentHash` of the shop natives is clothing). In the corpora weapon
  arguments are almost never literals (14-27 per server, all backtick or
  `joaat`, all valid): 0 findings, same check time. Hover is where it pays: a
  game weapon name anywhere, the label, the hash as Lua sees it (signed), and
  `GetSelectedPedWeapon(ped) == -1569615261` reads as `WEAPON_UNARMED`.
- **Game references (2026-12-04).** `refs.txt` now holds the rest of the docs'
  game references: controls (361), blip sprites (966) and colours (86), markers
  (44), checkpoints (190), HUD colours (212), vehicle colours (159), gamer tag
  components, profile settings, radio stations (36), zones (93), `data_file`
  types (90), the `~r~` text colours and the 26 input mappers with their keys.
  The positions come from native signatures (`control`, `spriteId`,
  `hudColorIndex`, `radioStation`, ...), not names: `GetZoneFromNameId` takes
  the zone's name id (`PrLog`), not the short name `GetNameOfZone` returns, so
  it is not read as a zone. Numbers are only hovered and completed, never
  linted: the lists are the docs' and they lag the game. Strings get a
  near-miss lint where the list is closed: radio stations, zone names compared
  with `GetNameOfZone(...)` (a lower-case one never matches), and
  `RegisterKeyMapping` mappers and keys (68 calls in the corpora: 33 lower
  case, 4 with an empty default key, all valid, so case is ignored and `''`
  allowed); those two are hints (a resource can add radio stations, and the
  docs' lists lag the game), the zone rule a warning. A one-character key is not
  checked (one edit from every other one). The docs' radio index column depends
  on the game build, so indexes are not read. `data_file` types are hover only: the corpora use five real types
  the docs miss (`DLCTEXT_FILE`, `CARCOLS_GEN9_FILE`, ...). Formatting codes
  (`~INPUT_CONTEXT~`, `~HC_13~`, `~r~`) are hovered and completed inside any
  string. A string call argument (`data_file 'X'`) now counts as argument 0
  for every asset position. Five corpora: 0 new findings, same check time.

## Design decisions

- **Lua 5.4 / CfxLua only.** The CfxLua syntax is taken from
  `ref/cfxlua/lparser.c` and the defines FiveM builds with (`code/vendor/lua.lua`
  in citizenfx/fivem): compound operators, `in` unpacking, set constructors, safe
  navigation `?.`/`?[`, C block comments, back-tick hashes. `defer` is a function
  in FiveM, not a keyword.
- **Lua 5.5 for GTA V Enhanced, behind `runtime.version`** (2026-12-03; Enhanced
  moved to 5.5 that day, Legacy and RedM stay on 5.4). One parse serves both:
  `global` is a declaration only at a statement start before `<`, a name, `*`
  or `function` (5.5's `LUA_COMPAT_GLOBAL` reading, which LuaLS's 5.5 tests
  follow), and each syntax error is tagged as 5.4 only, 5.5 only or both, so
  `errors_in(version)` picks the view. The 5.5 compile rules (`buildvar` /
  `searchvar`, const globals, `<close>` on a global, `_ENV` named by a
  `global` at a global access, the read-only `...args`, a leading attribute as
  the default of every local, declarations taking no register) follow
  `lparser.c` of Lua 5.5.1. The default stays 5.4, byte for byte on the
  corpora; the `fivem/lua55-*` rules warn there and are errors in 5.5 mode.
  Declared globals reach the workspace index and document symbols. LuaLS's
  5.5 cases are scored: syntax 36 (one skipped: LuaLS flags `global _ENV` at a
  later declaration, Lua 5.5 only at a global access), definition, hover,
  types, `lowercase-global`.
- **Lossless tree** (rowan). Comments and whitespace are part of the tree, so the
  formatter and doc comments work on the same tree as everything else. LuaCATS
  comment blocks directly above a statement or table field belong to that node.
- **Every global, class and alias is keyed by (resource, name).** Lookup order:
  the open file's resource, then resources it imports through the manifest
  (`@res/file.lua`, `dependency`), then the rest. The same type in two resources
  is a warning, not a duplicate error; the same type twice in one resource stays
  an error.
- **Quality rules are on by default.** Rules that improve code structure (for
  example global names starting with an upper-case letter, `lowercase-global`)
  ship enabled. The FiveM, performance and naming rules beyond LuaLS, with their
  sources, are listed in [RULES.md](RULES.md).
- **LuaLS behaviour is ported, not its design.** LuaLS keeps full ASTs and lazy
  caches for every file. Here a closed file keeps only a compact declaration index.
