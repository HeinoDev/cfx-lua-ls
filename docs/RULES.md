# Lint rules

The diagnostics `cfx-lua-ls check`, the language server and the MCP server
report, beyond syntax errors. The list and default levels are the `RULES` table
in `crates/ide/src/lint/mod.rs`; the one-line descriptions (`lint/docs.rs`) are
what SARIF output and the MCP `rules` tool show. Rules that improve code
structure are **on by default** (owner decision). Every rule can be turned off or
re-levelled in `.luarc.json` / `Lua.diagnostics` (`disable`, `severity`,
`globals`), and per line with `---@diagnostic disable-next-line: <code>`.

Sources for the rules beyond LuaLS: Manason/effective-fivem-lua, cfx forum "Best
practice: improve your resource performance" (t/105509), ESX docs "Coding
practices", electron-services "optimization", pityus.net "FiveM Lua performance
optimization", docs.fivem.net "Server security" (developers/server-security) and
"Sandbox" (developers/sandbox), FiveM's Lua `scheduler.lua`, the ox_lib API
(v3.39, read for API facts only), Roberto Ierusalimschy "Lua Performance Tips"
(Lua Programming Gems; Lua 5.1 numbers, the ratios matter).

Level: E error, W warning, I information, H hint. Fix: the quick fix that
`check --fix`, the editor and the MCP `check` tool apply.

## How resources are read

- Each resource and side is its own Lua state. A global is visible to the files
  of the same resource on the same side (shared files on both), and through
  manifest imports (`@ox_lib/init.lua`, `@oxmysql/lib/MySQL.lua`, `@es_extended/...`,
  `@qb-core/...`, `@qbx_core/...`, any `@res/file.lua` in the workspace).
- `undefined-global` is silent for a resource with escrow (`FXAP`) files, a
  dynamic manifest, or an import outside the workspace or encrypted: the names
  those define cannot be known.
- Files no manifest loads are skipped by `check` (`--all-files` checks them),
  unless the resource loads modules itself (`require`, `load`, `lib.load`) or
  another manifest imports them.
- Escrow files and files with syntax errors get no lint and are never fixed.

## LuaLS rules

| id | flags | level | fix |
|---|---|---|---|
| `undefined-global` | a global no visible file defines, not in the library or `diagnostics.globals` | W | |
| `lowercase-global` | a global set with a lower-case name no other file of the resource reads (usually a missing `local`) | I | |
| `unused-local` | a local, local function or parameter never read; `diagnostics.unusedLocalExclude` globs are skipped | H | |
| `unused-vararg` | `...` never used | H | |
| `unused-label` | a label no `goto` jumps to | H | |
| `redefined-local` | a local hiding an outer local of the same name | H | |
| `trailing-space` | spaces at the end of a line | H | |
| `empty-block` | an `if` / loop with an empty body | H | |
| `code-after-break` | statements after `break` | H | |
| `unbalanced-assignments` | fewer values than variables, last value single-valued | W | |
| `redundant-value` | more values than variables | W | |
| `duplicate-index` | the same key twice in a table constructor | W | |
| `newline-call` | a line starting with `(` continues the previous line as a call | W | |
| `count-down-loop` | `for i = 10, 1` without a negative step | W | |
| `deprecated` | a field, global or export whose definition in the workspace is marked `---@deprecated`; the message carries the definition's advice (Qbox's qb bridge marks its old API this way); with `cfx.lualsCompat` also a library global of another Lua version (`unpack`, kept by CfxLua). In the resource that holds the definition it is a hint, still struck through, not a warning (ox_lib still uses the `lib.vehicle` it deprecates for others) | W | |
| `unreachable-code` | statements after an `if` whose every branch (with an `else`) returns or calls `error` / `os.exit`, a `do` / `repeat` block that does, or a `while true` loop without `break`; unlike LuaLS a `return` inside a `for` / `while` loop does not count | H | |
| `redundant-return` | a `return` without values as the last statement of a function | H | |
| `unused-function` | a function stored in a local that nothing calls, or that only other unused functions call | H | |
| `ambiguity-1` | `a + b or 0`, `a or 0 + 1`: `or` binds looser than arithmetic and `..`; unlike LuaLS `a or "text" .. b` is left alone | W | |
| `duplicate-doc-field` | a `---@field` key given twice for one class in the file; `fun` fields are overloads and may repeat | W | |
| `duplicate-doc-param` | a `---@param` name given twice in one doc block | W | |
| `undefined-doc-param` | a `---@param` naming no parameter of the function the block sits on (`self` counts for `function t:m()`), or a block on a statement without a function | W | |
| `doc-field-no-class` | a `---@field` in a doc block without a `---@class` above it | W | |
| `unknown-cast-variable` | `---@cast x` where no local `x` is visible and no global `x` is known | W | |
| `unknown-diag-code` | a code in `---@diagnostic` that neither LuaLS nor this server has and that is one or two letters from one of theirs (a typo); unlike LuaLS other codes are left alone, servers run other linters too (Qbox's `unused-argument`); `cfx.lualsCompat` reports every unknown code | W | |
| `unknown-operator` | a `---@operator` name LuaLS does not know | W | |
| `duplicate-doc-alias` | a `---@alias` declared twice in the file, or named like a `---@class` of the file | W | |
| `undefined-doc-class` | a `---@class` parent that no class of the workspace or the library declares; silent where `undefined-doc-name` is | W | |
| `circle-doc-class` | a `---@class` that, through its parents, inherits from itself | W | |
| `newfield-call` | a call in a table constructor whose arguments start on a later line (`{ print`, then `'a' }` on the next line, is `print('a')`) | W | |
| `duplicate-set-field` | one function field of one object defined twice in the same branch of the file; other `if` branches and other files are left alone | W | |
| `close-non-object` | `local x <close> = v` where `v` is a number, string or boolean, or there is no value | W | |
| `missing-return` | a function with a required `---@return` (not optional, not nil-able, not `any`) whose end can be reached without a `return`; an empty body is a declaration, in every file (LuaLS: `---@meta` files only; `cfx.lualsCompat` checks it) | W | |
| `missing-return-value` | a `return` with fewer values than the `---@return` lines require; a call or `...` last counts as enough | W | |
| `redundant-return-value` | a `return` with more values than the `---@return` lines give | W | |
| `redundant-parameter` | more arguments than any definition of the function takes (a `:` call counts `self`); functions of the caller's own resource and the Lua library only, silent on `...`, `---@overload`, `---@type`, values that are not plain functions and locals assigned again | W | |
| `missing-parameter` | fewer arguments than every definition requires (documented, not optional, nil-able or `any`, and not tested for nil in the body: LuaLS goes by the doc alone); a call or `...` last counts as enough; own resource only | W | |
| `discard-returns` | a call statement whose function is `---@nodiscard` (a local function, a workspace function or the library's, such as `string.format(...)` alone) | W | |
| `param-type-mismatch` | an argument whose type surely does not fit the `---@param` type of a function of the same file; aliases and `---@enum`s of literal values are checked by their members (a table constructor is none of an enum's table values), a literal argument by its value, a `---@generic T: B` parameter by its bound, `C:f()` on `function C.f(a)` passes `C` as `a` (reported at the `:`), `C(x)` on a `---@class C` against its `---@overload`s, table shapes field by field; the classes of the resource's other files and of the resources its manifest names count as declared (the file's own declaration of a name wins); a documented function of another file of the resource or a resource it names, called through a global (`F(x)`, `A.b(x)`, `A:m(x)`, or a field set to it, `U.send = F`), a local the file declares once and never rewrites (`local send = F`) or an export (`exports.res:f(x)`, also through a name holding `exports['res']`; the `:` passes the proxy, not a parameter, and `exports.res.f(x)` is left alone), is checked by the `---@overload` (or the function) the arguments pick; a function defined more than once (client and server copies) only when every definition has the same signature; silent on `fun` shapes; a GTA V or CFX native: a string or function given for an `integer`, `number` or `boolean` parameter (FiveM passes a string as its address; a hash takes a string, nil and booleans pass as 0 / 1, a table its `__data`), a name only when it is a local never written after its declaration; the check stops at a vector, and at a value of unknown type on a `number` parameter (a vector may start there) | W | |
| `assign-type-mismatch` | a value given to a `---@type` local where it is declared, a value written to a field of a `---@class` of the same file that surely does not fit its `---@field` type (or the `---@type` written above another assignment of that field), or a table constructor entry that does not fit the type the constructor is declared with (`---@type T[]`, a field's type, `{ x: T, [1]: U }`, a parameter's type); the value must be a literal, constructor, call or fixed `---@type` local, nil is not checked | W | |
| `cast-local-type` | a local assigned a value that surely does not fit its `---@type` (a parameter: its `---@param`); a `---@type` above the assignment gives the value's type, a literal keeps its value against literal types (`---@type 1\|2`), a fractional number does not fit `integer`, `table<K, V>` compares its arguments; a local typed by its first value is not checked (LuaLS checks it; so does `cfx.lualsCompat`), names and `a or b` values are left alone (`a and b` is checked: `n and tostring(n)` is `string?`) (`type.checkTableShape` checks a local table constructor field by field), nil is not checked (unless `type.weakNilCheck` is `false` or `cfx.lualsCompat` is on), `number` and `integer` fit each other otherwise (`type.castNumberToInteger` lets a `number` fit `integer` always; `type.weakUnionCheck` lets a union fit when one member does) | W | |
| `return-type-mismatch` | a returned literal, table or function that surely does not fit the `---@return` type at that position, or a call returned last whose own `---@return` lines (a function of this file) do not fit the positions from there on; names, calls and `---@overload` functions are left alone, nil is not checked | W | |
| `missing-fields` | a table constructor where a `---@class` (or a union of them: the table must fit one) is expected, a `---@type` on a `return` included, that leaves out required `---@field`s (parents included, a class's own `---@field x? T` hiding a parent's `x`, `---@field [1] T` too); the class may be declared in the file, another file of the resource or a resource its manifest names (declarations of one name in one resource are merged, `(partial)` honoured); silent when a parent is declared elsewhere or a key is computed | W | |
| `need-check-nil` | a local used as an object, callee or written key that may still be nil there: its `---@type T?` / `---@param x? T` says so and no check before it rules nil out; upvalues in other functions are not checked; a flag guarding the local (`ok = x and f(x)`, `if ok then x.y`) still warns | W | |
| `undefined-field` | a field read on a value of a `---@class` that the class (parents included) does not declare and no code writes; a class this file alone declares, or one only other files of the resource or of the resources its manifest names declare (their declarations merged; silent while a resource declaring it, or the file's own, has a file that cannot be read: escrow, a dynamic manifest), without `[K]` index fields or a basic parent; also `X.C` on an `---@enum X` of named fields, and a field of neither class of a `---@generic T: A|B`; a name written as a field in the resource or a resource it names, or in the file on a value not known to be of another class, keeps it silent; `assert(type(x) == 'T')` narrows as `if` does, and a class value stays itself after `type(x) == 'table'` | W | |
| `inject-field` | a field written on a value of a `---@class` that the class does not declare and no code defines on the class's own variable (its constructor, `self` in its methods); a field beyond a `---@type { a: T }` shape; with `(exact)`, writes on the class's own variable too; only classes declared in this file alone | W | |
| `invisible` | a `---@field private` field used outside its class, a `protected` one outside the class and its subclasses; only classes of this file; `Lua.doc.privateName` / `protectedName` globs (`m_*`) make a field without its own visibility private / protected: a `---@field` or a field of the class's own table (constructor, `C.f = v`, `self.f = v` in its methods); case-sensitive, as LuaLS; with `Lua.doc.regengine` `lua` they are Lua patterns found anywhere in the name (`string.find`, `^_[%w_]*_$`), a malformed one matches nothing; a `---@field package` field, a field written on the class under `---@package`, or one named by a `Lua.doc.packageName` glob, used from a file other than the one declaring it (the class declared only in other files, parents followed) | W | |
| `await-in-sync` | off by default (as in LuaLS): a `---@async` function called from a function not marked `---@async` | W | |
| `not-yieldable` | off by default (as in LuaLS): an async function passed to a parameter not typed `async fun()` / `any` | W | |
| `cast-type-mismatch` | `---@cast x T` on a local whose doc type `T` does not fit (a subclass or a union member does) | W | |
| `global-in-nil-env` | a global used where `_ENV` is nil (`local _ENV`, `_ENV = nil` earlier) | W | |
| `undefined-env-child` | a global used where `_ENV` holds a `---@type C` value without that field | I | |
| `incomplete-signature-doc` | off by default (as in LuaLS): `---@param` / `---@return` lines leaving out a parameter or returned value | W | |
| `missing-global-doc` | off by default (as in LuaLS): a global function without docs, or with undescribed parameters / returns | W | |
| `missing-local-export-doc` | off by default (as in LuaLS): the same for local functions the file's returned table exposes | W | |
| `global-element` | off by default (as in LuaLS): any global written outside `diagnostics.globals` | W | |
| `different-requires` | one file required under two names in a resource (`a.b` / `a/b`) | W | |
| `no-unknown` | off by default (as in LuaLS): a local whose type the inference cannot tell | W | |
| `name-style-check` | off by default (as in LuaLS): a name that breaks its `Lua.nameStyle.config` rule (EmmyLuaCodeStyle's `NameStyleChecker`, its quirks too: only the first name of a top-level `local a, b` and never a numeric `for` index); `pattern` rules use Rust's `regex` syntax, which has no look-around or back-references (such a pattern counts as `off`, as an invalid one does in LuaLS); same findings as LuaLS 3.19.2 on 158 server files, with and without a config | W | |
| `spell-check` | off by default (as in LuaLS): a word of a name or short string missing from LuaLS's dictionaries and `Lua.spell.dict`; quick fixes: add to `Lua.spell.dict` (offered to clients that send `initializationOptions.spellAddWord`, as the VS Code extension does; other editors get the replacements only) and up to 14 closest words; same findings as LuaLS 3.19.2 on 158 server files | I | |
| `codestyle-check` | off by default (as in LuaLS): where the text differs from the formatter's output (EmmyLuaCodeStyle's `CodeStyleChecker`), with the file's `.editorconfig` or `Lua.format.defaultConfig`; same messages and ranges as LuaLS 3.19.2 on 158 server files with the default style and on 42 of them under four other `.editorconfig`s (tabs, quote styles, semicolon modes, call parentheses, no final newline), except "must end with new line", which LuaLS ends one column past the end of the file | W | |
| `unnecessary-assert` | off by default: `assert(x)` with an always-truthy `x`; LuaLS 3.19.2 has this check but leaves it unregistered (its positive test is disabled over `assert(arg[1])`), so only a configured severity turns it on here. Narrower than LuaLS's: only a literal, a table or function expression, or a library or native function that exists where the file runs (`local lower = assert(string.lower)`; not `unpack` and other Lua versions' globals, not a native of the other side, not one the file assigns); LuaLS's type-based version also flags locals, fields, lookups and calls, and on the test servers those were the asserts guarding `CLASSES[invType]`, `instances[i]`, `---@param` values checked at run time and a local assigned in a loop | W | |
| `undefined-doc-name` | a type in a doc tag that no `---@class` / `---@alias` / `---@enum` of the workspace or the library declares (`int`, `float`, `object` get Lua's name in the message, a misspelt builtin such as `booleanab` gets "did you mean `boolean`?"); when the resource, or one it depends on or imports `@res/` files from, has escrow files or is outside the workspace, only those two kinds are reported, which no file can declare | W | |

## FiveM API

| id | flags | level | fix |
|---|---|---|---|
| `fivem/wrong-side-native` | a client-only native in a server file or the reverse (manifest side + native apiset); the three client natives FiveM for GTA V Enhanced also has on the server (`BreakOffVehicleWheel`, ...) are fine in a server file of a resource listing `gta5enhanced` | E | |
| `fivem/renamed-native` | a native called by an old name (`GetVehicleCurrentAcceleration`) or its hash name (`N_0x...`) that docs.fivem.net lists as an alias; FiveM still defines it (`codegen_out_lua.lua`), the fix writes the current name. Shown struck through. Data: `tools/gen_native_facts.py` | I | yes |
| `fivem/enhanced-only-native` | a native docs.fivem.net marks "only works in FiveM for GTA V Enhanced" when fxmanifest.lua `games` lists Legacy: with only `gta5` it never works; with `gta5` and `gta5enhanced` (or `common`) it needs a check first: inside an `if` / `and` on `IsGameEnhancedVersion()`, the `gamename` convar or a name the file sets from one, or after `if not <check> then return end`. Also an Enhanced-only server use of the three natives above | W | |
| `fivem/backtick-hash` | a CfxLua hash string `` `name` `` (owner decision: hashes are written with `joaat`) | W | `joaat("name")` |
| `fivem/gethashkey` | `GetHashKey(x)` | I | `joaat(x)` |
| `fivem/citizen-prefix` | `Citizen.Wait`, `Citizen.CreateThread`, `Citizen.SetTimeout` | H | drop the prefix |
| `fivem/native-distance` | `GetDistanceBetweenCoords`, `Vdist`, `Vdist2` | W | |
| `fivem/getplayerped-self` | `GetPlayerPed(-1)` | W | `PlayerPedId()` (or `cache.ped` with ox_lib) |
| `fivem/loop-without-wait` | a `while` loop in a thread whose body (nested functions excluded) can run without reaching `Wait` / `coroutine.yield` / `break` / `return` | W | |
| `fivem/invariant-native-in-loop` | `PlayerPedId()`, `PlayerId()`, `GetPlayerServerId(PlayerId())` inside a loop body | I | |
| `fivem/unsigned-hash` | an integer above 2^31 - 1 compared with a hash or used as a table key (FiveM hashes are signed 32-bit); not when compared with a field the server's game events send unsigned (`weaponDamageEvent` `weaponType`, `ptFxEvent` `effectHash` / `assetHash`, `startNetworkSyncedSceneEvent` `cameraAnimHash` / `animDictHash`) | W | signed value |
| `fivem/source-after-wait` | `source` read after a `Wait` / yield in an event handler (the scheduler restores the previous `source` at the first yield) | W | |
| `fivem/unchecked-net-arg` | a server net event handler (also ai-lib's `aiLib.onClientEvent` / `aiLib.onClientCallback`, whose first parameter is the sender's id) passing a parameter it never read before into a money, item, weapon, job or permission call (`addMoney`, `addAccountMoney`, `addInventoryItem`, `AddItem`, `setJob`, ...); for `setJob` only the job and grade, not the duty flag | W | |
| `fivem/load-order` | a global still nil when a file's top-level code runs: fxmanifest.lua loads the file that defines it later (every `shared_script` first, then the side's own scripts, each list in order, a glob's files sorted by name, an `@res/file` import in its place), or the file defines it further down; functions the top-level code calls (local ones and global ones such as `A.number` through `local A = G`) are followed, and the read inside them is reported, naming the file whose loading calls it. Only calls, indexes and field sets; a statement that also tests the name (`if X then`, `X = X or {}`) and functions passed along to run later are skipped | E | |
| `fivem/unloaded-global` | a global read in a file the manifest loads but defined only in a file of the resource that no script list loads (`files` alone does not run a file, it only lets the resource read it or others import it); nil where it is read unless code loads that file at run time. Silent with a dynamic manifest, escrow files, when a loaded file or an `@res/file` import defines it too, or when a loaded file of the resource runs its own code at run time (`require`, `lib.load` / `lib.require`, `load` of a `LoadResourceFile` that does not name another resource by a literal) | W | |

## Lua 5.5 (FiveM for GTA V Enhanced)

FiveM for GTA V Enhanced runs Lua 5.5 since 3 December 2026; Legacy and RedM
stay on Lua 5.4. These rules flag code that runs on 5.4 but does not compile,
or behaves differently, on 5.5, so a resource that passes them runs on both
(the manual's "Incompatibilities in the Language" and Cfx's announcement). They
are off in RedM resources (`game 'rdr3'`). Stock Lua 5.5 builds with
`LUA_COMPAT_GLOBAL`, which keeps `global` a plain name; Cfx's announcement says
`global` is reserved in FiveM, and the rule follows the announcement. The
fourth change, a chain of `__call` metamethods limited to 15 objects, cannot be
seen in the source and has no rule. With `"runtime.version": "Lua 5.5"` (a
resource for Enhanced only) the file is read as 5.5: `global` declarations and
the other 5.5 syntax are allowed and checked, and the two rules marked W are
errors unless their level is set
([CONFIGURATION.md](CONFIGURATION.md#runtimeversion)).

| id | flags | level | fix |
|---|---|---|---|
| `fivem/lua55-global-name` | `global` as a name: local, parameter, global, field (`t.global`), method, table key (`{ global = 1 }`), label | W | `["global"]` for fields and keys |
| `fivem/lua55-for-variable` | an assignment (also `+=`, also from a closure) to a `for` loop's control variable: the numeric loop's variable, the first name of a generic loop (`k` in `for k, v in pairs(t)`, not `v`) | W | |
| `fivem/lua55-nil-error` | `error()` / `error(nil)`: 5.5 raises a string message in place of the nil, so `pcall` returns `false, "<message>"` | H | |

## Exports, NUI and frameworks

The export rules read the exporting resource from the workspace: its
`exports('name', fn)` calls, manifest `export` / `server_export` entries,
`exports(k, v)` loops over a table, wrappers that register
`__cfx_export_<res>_%s`, `provide` and the literal `exports('name', ...)` calls
of its JavaScript scripts. They stay silent when the resource is not in the
workspace or its exports cannot all be known (escrow files, a dynamic manifest,
a computed export name, a .NET script). The framework rules were checked against
the qb-core and qbx_core sources; nothing from them is built in.

| id | flags | level | fix |
|---|---|---|---|
| `fivem/unknown-export` | `exports.res:Name()` where `res` has no export `Name` (fails with "No such export"), with a "did you mean" | W | |
| `fivem/unknown-anim-clip` | A literal clip its literal dict does not have (stream `.ycd` files of that name first, else GTA V's list), with a "did you mean"; silent when the dict cannot be read in full. Off with `"cfx.gameAssets": false` | W | |
| `fivem/unknown-model` | A model that is neither a GTA V model nor a stream file of the workspace, only when a name within two edits exists (one for names of up to four letters). Checked: string, `` `x` `` and `joaat('x')` in the model argument of 112 natives and of the ESX, QBCore, ox_lib and tgiann-core spawn helpers, a hash in a table field named `model`, `...Model`, `vehicle`, `prop`, `ped` or `object`. Completion and hover only: a plain string in such a field (it may be a phone or display name), a `GetEntityModel(e)` comparison and `IsVehicleModel`, `IsPedModel`, `IsPedInModel`, `IsEntityTouchingModel`, `IsModelValid`, `IsModelInCdimage` (asking about a model the server lacks is correct code). A name that differs from the suggestion only in its trailing number (`tampa5` for `tampa3`) also asks whether the resource that streams it is missing. Not in RedM resources. Off with `"cfx.gameAssets": false` | H | |
| `fivem/unknown-anim-dict` | A literal dict that is neither in GTA V nor a stream `.ycd` of the workspace, only when a name within two edits exists. Off with `"cfx.gameAssets": false` | H | |
| `fivem/unknown-weapon` | A weapon, vehicle weapon, gadget, component, ammo type or pickup name that is neither in GTA V's weapon files (the `<Name>` items of the game's weapon, ammo, pickup and loadout metas, Legacy and Enhanced) nor in a weapon `data_file` meta of the workspace (`WEAPONINFO_FILE`, `WEAPONCOMPONENTSINFO_FILE`, ...), only when a game name of the same kind is within two edits. Checked: string, `` `x` `` and `joaat('x')` in the weapon, component, ammo and pickup arguments of 90 natives (`GiveWeaponToPed`, `GiveWeaponComponentToPed`, `SetPedAmmoByType`, `CreatePickup`, ...), `lib.requestWeaponAsset`, `ESX.GetWeapon(Label)` and ESX's `xPlayer.addWeapon` family. Only completed and hovered: the natives that ask (`HasPedGotWeapon`, `IsWeaponValid`, ...), a `GetSelectedPedWeapon(ped)` / `GetPedCauseOfDeath(ped)` comparison, and a game weapon name written anywhere else (a config, an inventory item, whose item hover comes first). Hover gives the in-game label (FiveM docs) and the hash; a number in a weapon position names the weapon. Not in RedM resources. Off with `"cfx.gameAssets": false` | H | |
| `fivem/unknown-radio-station` | A radio station name that is not in the FiveM docs' station list (`RADIO_01_CLASS_ROCK`, ..., and `OFF`), only when one is within two edits: the station argument of `SetVehRadioStation`, `SetRadioToStationName`, `SetEmitterRadioStation`, `LockRadioStation` and the other radio natives. Hover gives the station's in-game name. A hint: a resource can add stations of its own. Not in RedM resources. Off with `"cfx.gameAssets": false` | H | |
| `fivem/unknown-zone` | A string compared with `GetNameOfZone(...)` that no zone of the FiveM docs' list has: lower case (the native returns upper case, so the test is never true) or within two edits of a zone name. Hover gives the zone's full name. Not in RedM resources. Off with `"cfx.gameAssets": false` | W | |
| `fivem/unknown-key-mapping` | A `RegisterKeyMapping` input mapper or default key that the FiveM docs' input mapper lists do not have, only when a listed one is within two edits. Case does not matter; an empty key (no default) and a one-character key are not checked. Hover names the key, completion lists the mapper's keys. Not in RedM resources. Off with `"cfx.gameAssets": false` | H | |
| `fivem/unknown-item` | An item name that no item list of the workspace has, in the item argument of an inventory call: `tgiCore.addItem` / `removeItem` / `getItemByName` / `itemName` / `CreateUseableItem` / `search` and the stash calls, `xPlayer.addInventoryItem` (and `removeInventoryItem`, `getInventoryItem`, `canCarryItem`, `hasItem`) and `Player.Functions.AddItem` (and `RemoveItem`, `GetItemByName`, `HasItem`) on a player held in a local, `QBCore.Functions.CreateUseableItem`, `ESX.RegisterUsableItem`, and the exports of ox_inventory, tgiann-inventory and qb-inventory (`AddItem`, `RemoveItem`, `Search`, `GetItemCount`, `HasItem`, ...; the item position by side) when that inventory is in the workspace. A table of names (`HasItem({ 'a', 'b' })`, `{ a = 1 }`) is checked name by name. The lists: tgiann-inventory's `data/items.json` and `data/weapons.json` (or the older `itemsData` table), ox_inventory's `data/items.lua` and the `Weapons`, `Components` and `Ammo` tables of `data/weapons.lua`, qb-core's `QBShared.Items`; names `INSERT INTO items` statements in `.sql` files add, and so do items registered at run time (`QBCore.Functions.AddItem('x', ...)`, `AddItems`, `exports['qb-core']:AddItem`). Names are compared without case, as the inventories do. Off when the workspace has no list or a list has a computed key; a resource that defines such a method itself (es_extended, qb-core, its own `self.Functions.RemoveItem`) is not checked for it | W | |
| `fivem/export-wrong-side` | an export `res` registers only on the other side (each side's Lua state has its own exports) | E | |
| `fivem/export-dot-call` | `exports.res.Name(a)`: exports take `self` first (`function(self, ...)` in scheduler.lua), so `a` is lost | W | `:` |
| `fivem/nui-message-encoded` | `SendNUIMessage(json.encode(t))`: `SendNUIMessage` encodes the table itself, the page gets a string | I | |
| `qb/unchecked-player` | a player from `Functions.GetPlayer` / `GetPlayerByCitizenId` (QBCore object or `exports.qbx_core`) indexed before a nil check: both return `nil` for a player who is not loaded or has left (often safe where the player is known loaded, such as a usable-item callback) | I | |
| `esx/shared-object-event` | `TriggerEvent('esx:getSharedObject', cb)` where the workspace's `es_extended` exports `getSharedObject` (ESX Legacy 1.12.4 and 1.13.4 still answer the event in `shared/main.lua`; 1.12.4 prints a warning on each use) | I | |
| `qb/core-object-event` | `TriggerEvent('QBCore:GetObject', cb)` where no file handles the event and the resource answering `qb-core` is fully known (qbx_core has no handler; qb-core has one, sometimes with extra checks the export skips, so no automatic fix) | W | |
| `fivem/event-argument-count` | a net trigger (`TriggerServerEvent('e', ...)`, `TriggerClientEvent('e', target, ...)`, the latent forms) sending more arguments than the handlers of `e` on the side it reaches take (a shared file's handler counts on both). Not `TriggerEvent`: a local event is often a hook other resources read more of. Silent unless the name is a literal no other string names, every handler is a function of the sender's resource without `...` and all of them take the same arguments, and neither the sender, the handlers nor the resource the name starts with is escrowed or found twice. Trailing `nil` / `{}` placeholders are not counted (`TriggerClientEvent('x:refresh', src, {})` to a handler without parameters), and TypeScript handlers of the name silence it. Qbox Lua's code of the same name | W | |
| `fivem/event-missing-arguments` | a trigger (`TriggerEvent` too; from a shared file it reaches both sides) sending fewer arguments than the handlers require, on the same conditions; a parameter is required as for `missing-parameter` (its `---@param` type does not allow nil and the body never tests it for nil), so an undocumented parameter left out is not reported. Silent when the last argument is a call or `...`. Qbox Lua's code of the same name | W | |
| `fivem/event-argument-type` | a trigger sending a literal string, number or boolean, or a table constructor, where the `---@param` type of every handler of the event takes no such value; on the conditions of `fivem/event-argument-count` (every handler a documented function of the sender's resource), silent on a parameter whose type has a class, alias or `any` member | W | |
| `fivem/net-event-same-side` | `RegisterNetEvent('x', ...)` in a server file when the workspace fires `x` only with `TriggerEvent` and no client sends it (`TriggerServerEvent`): a net event accepts any client's call, so code meant for the server alone becomes callable by players. Silent when the name appears in another string (a wrapper argument, a table of names) or an escrow file may send it | I | |

## fxmanifest.lua

Each manifest's literal entries checked against the resource folder on disk
(URLs and paths with `\` skipped).

| id | flags | level | fix |
|---|---|---|---|
| `fivem/manifest-missing-file` | a script, `ui_page` or `data_file` path that does not exist. Data files are looked up only for the types whose path names a file of the resource (`VEHICLE_METADATA_FILE`, `HANDLING_FILE`, `CARCOLS_FILE`, `VEHICLE_VARIATION_FILE`, `VEHICLE_LAYOUTS_FILE`, `DLC_TEXT_FILE`, the weapon and ped metadata files, ...): `DLC_ITYP_REQUEST` names a streamed `.ytyp`, `AUDIO_WAVEPACK` a folder, the audio `.dat` types a file with another extension | E | |
| `fivem/manifest-path-case` | the file exists with another letter case (works on Windows, not on a Linux server) | W | |
| `fivem/manifest-no-match` | a glob, or a `files` entry, matching no file (a `data_file` glob such as `data/**/carcols.meta` too) | W | |
| `fivem/manifest-missing-import` | `@res/file` where `res` is in the workspace and has no such file | E | |

## FiveM sandbox

From docs.fivem.net "Sandbox": what the server's Lua sandbox blocks or limits.

| id | flags | level | fix |
|---|---|---|---|
| `fivem/sandbox-blocked` | `os.execute`, `io.tmpfile`, `io.popen` with a command other than `ls` / `dir` | E | |
| `fivem/sandbox-path` | a constant file path with a `..` segment | E | |
| `fivem/sandbox-write` | writing into another resource's folder (needs `add_filesystem_permission` in server.cfg) | W | |
| `fivem/readdir-pairs` | `pairs(io.readdir(...))`: it returns a handle, iterate with `:lines()` | E | |
| `fivem/sandbox-setlocale` | `os.setlocale` (cannot change the locale in the sandbox) | W | |

## Database

| id | flags | level | fix |
|---|---|---|---|
| `security/sql-concatenation` | a value joined with `..` into the query of an oxmysql or mysql-async call (`MySQL.query`, `MySQL.single.await`, `MySQL.Async.fetchAll`, `exports.oxmysql:execute`...): an operand after a comparison (`=`, `<`, `>`, `LIKE`), inside a quoted SQL string, or in a `VALUES (` / `IN (` list. A table or column name (`FROM ` .. t, `SELECT a, ` .. c, `INSERT INTO t (` .. cols) is not a value; numbers (`tonumber(x)`, `#t`, arithmetic) and a list alone in its parentheses (`IN (` .. placeholders .. `)`, almost always `?, ?`) are left alone, as is an operand the chain already used as a name (`SET ` .. c .. ` = ` .. c .. ` + 1`). Qbox Lua's code of the same name | W | |

## ox_lib

Only where the manifest loads `@ox_lib/init.lua` for the file's side.

| id | flags | level | fix |
|---|---|---|---|
| `ox/missing-locale` | `locale('key')` (a literal key) where none of the resource's `locales/*.json` files has `key` (nested objects flattened with `.`, as ox_lib reads them); ox_lib then shows the key itself. Only in a file the manifest lists and no other resource imports with `@res/file.lua`, in a resource that loads `@ox_lib/init.lua`, keeps the default folder (no `locales_path`), defines no `locale` of its own and does not call `lib.getLocale` | W | |
| `esx/missing-locale` | `_U('key')`, `_('key')`, `Translate('key')` or `TranslateCap('key')` (a literal key) where no ESX locale table of the resource has `key`: neither a `Locales['<lang>'] = { ... }` in any of its files nor a table a `locales/*.lua` file returns (the two ways es_extended's `Translate` reads them; every language counts, so a key one language has is never reported); ESX then shows `Translation [<lang>][key] does not exist`. Only in a resource that loads `@es_extended/locale.lua`, defines none of the four functions itself, and writes every table with literal keys (a computed key or `Locales` written another way turns the rule off for the resource); same file conditions as `ox/missing-locale` | W | |
| `esx/incomplete-locale` | `_U('key')` (and `_`, `Translate`, `TranslateCap`) with a key some ESX locale table of the resource has and another language lacks: with that language chosen ESX shows `Translation [<lang>][key] does not exist`. Languages are the `Locales['<lang>']` tables and the tables `locales/<lang>.lua` files return; only keys the code asks for count, so a key left in one language and used nowhere is not reported. Same conditions as `esx/missing-locale`, and off when a file writes a language whose name is computed. A hint: community translations of ESX resources often lag | H | |
| `qb/missing-locale` | `Lang:t('key')` (a literal key) where none of the resource's `Locale:new({ phrases = ... })`, `Lang:extend(...)` or `Lang:replace(...)` tables has `key` (nested tables joined with `.`, as `Locale:extend` does; every language counts); qb-core prints `Missing phrase for key` and returns the key itself. Only in a resource that loads `@qb-core/shared/locale.lua` and makes a locale; `phrases` must be a table or a name the same file binds only to tables; same file conditions as `ox/missing-locale` | W | |
| `fivem/missing-translation` | a resource's own translation function: `t('key')` where the resource defines the global `t` (in its own files or in a file its manifest imports from another resource, such as `@tgiann-lib/lib/lang.lua`) and writes `<config>.langs.<lang> = { ... }` tables (the tgiann layout), and no such table has `key` (every language counts; a nested table counts both as `key` and as `key.sub`, since such a `t` may split the key at its dots). Also the first argument of a global function of the resource that passes its first parameter straight to `t` (`function Notify(msg, ...) notif(t(msg, ...)) end`, an imported file's too), on the side that definition runs (an `if IsDuplicityVersion()` branch counts; a definition of the same name that does not pass it to `t` and runs on the same side turns that name off); same file conditions as `ox/missing-locale` | W | |
| `fivem/incomplete-translation` | `t('key')` (or a function passing its first parameter to `t`, as for `fivem/missing-translation`) with a key one `<config>.langs.<lang>` table of the resource has and another lacks: with that language chosen the player sees `[key] Missing translation` (a language file left empty, or a key added to one language only). Only keys the code asks for count. Off when a file writes a language whose name is computed | W | |
| `ox/cache-ped` | `PlayerPedId()` | I | `cache.ped` |
| `ox/cache-playerid` | `PlayerId()` | I | `cache.playerId` |
| `ox/cache-serverid` | `GetPlayerServerId(PlayerId())` | I | `cache.serverId` |
| `ox/cache-vehicle` | `GetVehiclePedIsIn(<own ped>, false)` (`cache.vehicle` is `false` on foot, not `0`) | I | |
| `ox/cache-weapon` | `GetSelectedPedWeapon(<own ped>)` (`cache.weapon` is `false` when unarmed) | H | |
| `ox/cache-resource` | `GetCurrentResourceName()` | I | `cache.resource` |
| `ox/request-asset` | a request-and-wait loop for a model / dict / asset | I | |
| `ox/callback` | ESX / QBCore callbacks | H | |
| `ox/notify` | native or framework notifications | H | |
| `ox/text-ui` | per-frame help text | H | |
| `ox/progress` | framework progress bars | H | |
| `ox/closest` | entity pool scans, framework closest-entity helpers | H | |
| `ox/keybind` | key polling in a loop, `RegisterKeyMapping` | H | |
| `ox/add-command` | manual `chat:addSuggestion` in a server file that does not use `lib.addCommand` (server only) | H | |
| `ox/raycast` | hand-rolled shape tests | H | |

## ai-lib

Where `aiLib` comes from ai-lib: a resource that loads `@ai-lib/init.lua`, or one
that carries a copy (ai-core's `bridge/lib/`). ai-lib loads `aiLib.<name>` on
first use from `lua/<side>/<name>.lua`, else `lua/shared/<name>.lua`; that layout
gives each module its side, and `aiLib.` completes only the modules of the
file's side.

| id | flags | level | fix |
|---|---|---|---|
| `ai/wrong-side` | `aiLib.<name>` in a client file when ai-lib has the module only on the server, or the reverse (ai-lib raises an error on first use). Shared files are left alone: they can test `aiLib.side` | E | |
| `ai/cache-ped` | `PlayerPedId()` in a client file | I | `aiLib.cache.ped` |
| `ai/cache-playerid` | `PlayerId()` | I | `aiLib.cache.playerId` |
| `ai/cache-serverid` | `GetPlayerServerId(PlayerId())` | I | `aiLib.cache.serverId` |
| `ai/cache-vehicle` | `GetVehiclePedIsIn(<own ped>, false)` (`aiLib.cache.vehicle` is `false` on foot, not `0`) | I | |
| `ai/cache-weapon` | `GetSelectedPedWeapon(<own ped>)` (`aiLib.cache.weapon` is `false` when unarmed) | H | |

With ox_lib loaded as well, these replace `ox/cache-ped`, `ox/cache-playerid`,
`ox/cache-serverid`, `ox/cache-vehicle` and `ox/cache-weapon`. ai-lib's own
files (`init.lua`, `lua/`) are left alone.

## Lua performance

| id | flags | level | fix |
|---|---|---|---|
| `perf/concat-in-loop` | `s = s .. x` on the same variable inside a loop (quadratic); not a local declared in that loop, which starts over on every iteration | W | |
| `perf/table-insert-append` | `table.insert(t, v)` with two arguments | H | `t[#t + 1] = v` |
| `perf/sequential-index-keys` | `{ [1] = a, [2] = b, ... }` (goes to the hash part) | I | `{ a, b, ... }` |
| `perf/constant-table-in-loop` | a constant table passed to a library function inside a loop body | H | |
| `perf/closure-in-loop` | a function passed to a Lua library function (`table.sort`, `string.gsub`, `pcall`) in a loop that never waits, using no local of the loop | H | |
| `perf/global-in-loop` | off by default: `math.floor(x)` (math, string, table, utf8, bit32) called in a `for` loop that never waits, once per name and loop | H | |
| `perf/runtime-load` | `load` / `loadstring` with a non-constant chunk | I | |

## Readability and naming

| id | flags | level | fix |
|---|---|---|---|
| `style/redundant-boolean-return` | `if c then return true else return false end` with a boolean `c` | H | `return c` |
| `style/string-key-access` | `t["name"]` with an identifier-like key (not on `exports`) | H | `t.name` |
| `naming/local` | a local variable or local function not in camelCase | I | rename |
| `naming/const` | a `<const>` local holding a literal not in UPPER_SNAKE | I | |

## Stream folders

Not lint: `cfx-lua-ls stream <folder>`, the editor command "CfxLua: Check
Stream Folders" (findings in the Problems panel on the stream files) and the MCP
`stream_audit` tool check every resource's `stream/` folder on request. Only the
header and the system pages of each file are read; escrow files are counted.
The table is `RULES` in `crates/ide/src/stream_audit.rs`.

| Code | What | Level |
|---|---|---|
| `stream/unreadable` | A file the game cannot load: empty, an XML export, inflated pages without the `RSC7` header (an extracted copy), binary data saved as text (`EF BF BD` in place of bytes), a version GTA V Legacy does not have, broken or cut compressed data | E |
| `stream/oversized` | More than 16 MiB of physical (graphics pages) or virtual (system pages) memory, the sizes FiveM's "Oversized assets can and WILL lead to streaming issues" warning prints (equal on all 274 files of corpus A it warned about and that are still the same); the textures, their total and the three largest are listed | W |
| `stream/duplicate` | The same file name (with extension) streamed from two places, once per name: warning when the sizes differ (the game keeps one, such as two maps replacing the same `ymap` / `ybn`), information when every copy has the same size (players download each) | W / I |
| `stream/vehicle-without-model` | A `vehicles.meta` that a `VEHICLE_METADATA_FILE` data file of its resource names (`CVehicleModelInfo__InitDataList`) defines a vehicle whose `modelName` is neither a `.yft` in a stream folder of the workspace nor a GTA V model: spawning it gives nothing. One finding per file, naming the vehicles | W |

## Syntax messages

- `..=` gets its own message ("`..=` is not supported in CfxLua; write `s = s .. x`")
  instead of the generic error; the ESX docs list it as a Lua 5.4 feature, but FiveM
  does not build the patch for it.

## Not adopted

Advice from the sources that is wrong or conflicts with our conventions:

- `fivem/client-net-no-source-check` (a client net handler that never tests
  `source`): the same page says client checks "can be easily be overridden"
  and cheats trigger events in any context; the boundary is the server, which
  `fivem/unchecked-net-arg` covers. A hint on nearly every client handler
  would bury the rest.
- `fivem/source-65535` (flagging a client handler that compares `source` with
  `65535`): docs.fivem.net "Server security" recommends exactly that check
  (`if source ~= 65535 then return end`; the server sends `65535`).

- `table.remove(t, i)` replaced by `t[i] = nil` (ESX): leaves a hole in the array.
- "`#t` is O(n)" (effective-fivem-lua): it is O(log n); a running count is still
  faster in an append loop.
- `if GetInvokingResource() then return end` as net event protection: not verified; the FiveM "Server security" page does not mention it.
- Event naming `resource:side:event` and "past tense" event names: style, varies by
  project; no diagnostic.
- Function-size, parameter-count and "no boolean parameters" advice: judgement
  calls, no diagnostic.
