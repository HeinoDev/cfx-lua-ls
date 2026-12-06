<p align="center">
  <img src="editors/vscode/images/icon.png" width="112" alt="">
</p>

<h1 align="center">cfx-lua-ls</h1>

<p align="center">
  <b>The Lua language server and linter built for FiveM.</b><br>
  A Rust port of lua-language-server in a fraction of its memory, plus what FiveM code needs.
</p>

<p align="center">
  <a href="https://marketplace.visualstudio.com/items?itemName=tgiann.cfx-lua-ls"><img src="https://img.shields.io/badge/VS%20Code-Marketplace-0B1220?logo=visualstudiocode&logoColor=white" alt="VS Code Marketplace"></a>
  <a href="https://open-vsx.org/extension/tgiann/cfx-lua-ls"><img src="https://img.shields.io/open-vsx/v/tgiann/cfx-lua-ls?label=Open%20VSX&color=0B1220" alt="Open VSX"></a>
  <a href="https://github.com/TGIANN/cfx-lua-ls/actions/workflows/ci.yml"><img src="https://github.com/TGIANN/cfx-lua-ls/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-0B1220" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#what-it-knows-about-fivem">Features</a> ·
  <a href="#models-animations-and-stream-files">Assets</a> ·
  <a href="#check-a-whole-server">CLI</a> ·
  <a href="#in-github-actions">GitHub Actions</a> ·
  <a href="#for-ai-agents-mcp">MCP</a> ·
  <a href="docs/RULES.md">Rules</a>
</p>

![A server event handler in VS Code: cfx-lua-ls flags a value joined into an SQL query and a client value passed to AddItem unchecked](docs/images/security.png)

## Why cfx-lua-ls

- **It reads your server the way FiveM does.** Every `fxmanifest.lua` decides
  which files run on the client, the server or both, what they import
  (`@ox_lib/init.lua`, `@oxmysql/...`, your framework) and which globals each
  file can see. Exports and events are followed across resources.
- **It is light.** Checking 586 files takes about 85 MB where
  lua-language-server takes a gigabyte, and runs about 25 times faster
  (see [the numbers](#speed-and-memory)).
- **It catches the bugs that cost a server.** Client values passed straight
  into money and item calls, values joined into SQL text, exports that do not
  exist, events fired with the wrong arguments, natives on the wrong side.
- **It knows GTA V's assets.** Model and animation names are checked against
  the game and your stream folders, stream files open in a built-in viewer
  (models, textures, animations played on the freemode ped), and stream files
  that are too big or streamed twice are reported.
- **It speaks LuaLS.** Settings use LuaLS's keys (`.luarc.json`, `Lua.*`),
  the diagnostic codes and LuaCATS annotations are the same, and it passes
  LuaLS's own test cases ([details](#luals-compatibility)).
- **One engine, four places.** The editor, a CLI for whole servers, a GitHub
  Action with code scanning, and an MCP server for AI agents.

## Install

| where | how |
|---|---|
| VS Code | [Marketplace](https://marketplace.visualstudio.com/items?itemName=tgiann.cfx-lua-ls), or `ext install tgiann.cfx-lua-ls` in Quick Open |
| Cursor, VSCodium, Windsurf | [Open VSX](https://open-vsx.org/extension/tgiann/cfx-lua-ls): search for **CfxLua Language Server** |
| Zed | the dev extension in [editors/zed](editors/zed/README.md) |
| any LSP editor | download `cfx-lua-ls` from [Releases](https://github.com/TGIANN/cfx-lua-ls/releases) and run `cfx-lua-ls lsp` (stdio) |
| from source | `cargo build --release` |

The extension ships the server for Windows, Linux and macOS (Intel and Apple
silicon); there is nothing else to install. Turn off the Lua (LuaLS) extension
in the same workspace, or every problem shows twice.

## What it knows about FiveM

**ox_lib.** With `@ox_lib/init.lua` in the manifest, `lib.` lists ox_lib's
modules for the file's side, and calls ox_lib already caches are pointed out:
`PlayerPedId()` becomes `cache.ped` in one key, `GetVehiclePedIsIn(cache.ped, false)`
is `cache.vehicle`.

![Hovering PlayerPedId() shows the cache.ped suggestion and the native's docs; Ctrl+. offers "Use cache.ped" and applies it](docs/images/quick-fix.gif)

**ai-lib.** Where `aiLib` comes from ai-lib (`@ai-lib/init.lua`, or a copy such
as ai-core's `bridge/lib/`), `aiLib.` lists only the modules the file's side can
load, and reading a module of the other side is an error. `aiLib.cache` values
are offered like ox_lib's, handlers of `aiLib.onClientEvent` take the sender
first, and `aiLib.triggerServerCallback('` completes callback names and jumps to
their `aiLib.onClientCallback`.

**Your workspace is the library.** Nothing from a framework is built in: the
server reads the copies of QBCore, Qbox, ESX and ox_lib in your workspace.
`exports.res:` lists `res`'s exports (also through `provide`, so
`exports['qb-core']:` on a Qbox server lists what qbx_core registers for it). A
value set from an export, such as `local QBCore = exports['qb-core']:GetCoreObject()`,
completes its fields (`QBCore.Functions.`) with the parameters, doc comments and
`---@deprecated` advice of their definitions, and go-to-definition opens them.
A resource written in TypeScript is read too: its `exports(...)` and
`registerExport(...)` calls give Lua callers the names, parameters and JSDoc,
and its `onNet` / `emitNet` events join the event index.

![Typing lib. lists ox_lib's modules, lib.callback. its functions, and lib.callback.await( shows the parameters and offers the workspace's event names](docs/images/completion.gif)

**Events.** Inside `TriggerServerEvent('` and the other event calls, completion
offers the workspace's event names, and go-to-definition jumps from a trigger to
its handlers. A trigger that sends more arguments than its handlers take, or
fewer than they require, is reported.

**Natives.** Hover, completion and signature help for the GTA V and RDR3
natives with their docs; a client-only native in a server file (or the
reverse) is an error.

**Types.** LuaCATS annotations (`---@class`, `---@type`, `---@param`, ...) are
read across the workspace: completion after any expression
(`ESX.GetPlayerFromId(src).`), types on hover, inlay hints (`Lua.hint.enable`,
off by default, on in the screenshots), and type checks
(`param-type-mismatch`, `missing-fields`, `need-check-nil`, `undefined-field`,
...) that stay quiet where they would only be guessing.

**146 rules.** Every LuaLS diagnostic, plus 83 of its own, reported as you type:

![In a server event handler, passing the client's price into exports.ox_inventory:AddItem is flagged at once, with the reason on hover and in the Problems panel](docs/images/security.gif)

| group | examples |
|---|---|
| security | `fivem/unchecked-net-arg`, `security/sql-concatenation`, `qb/unchecked-player`, `fivem/net-event-same-side` |
| FiveM API | `fivem/unknown-export`, `fivem/wrong-side-native`, `fivem/event-argument-count`, `fivem/manifest-missing-file` |
| game assets and items | `fivem/unknown-anim-clip`, `fivem/unknown-model`, `fivem/unknown-anim-dict`, `fivem/unknown-weapon`, `fivem/unknown-item`, `fivem/unknown-key-mapping`, `fivem/unknown-radio-station`, `fivem/unknown-zone` |
| Lua 5.5 (GTA V Enhanced) | `fivem/lua55-global-name`, `fivem/lua55-for-variable`, `fivem/lua55-nil-error` |
| ox_lib | `ox/cache-ped`, `ox/cache-vehicle`, `ox/callback`, ... |
| translations | `ox/missing-locale`, `esx/missing-locale`, `qb/missing-locale`, `fivem/missing-translation` |
| ai-lib | `ai/wrong-side`, `ai/cache-ped`, `ai/cache-vehicle`, ... |
| performance | `perf/concat-in-loop`, `perf/closure-in-loop`, `perf/table-insert-append`, ... |
| frameworks | `qb/core-object-event`, `esx/shared-object-event`, and the frameworks' own `---@deprecated` notes |

The full list, with what each rule flags and where it comes from, is in
[docs/RULES.md](docs/RULES.md).

## Models, animations and stream files

**Names checked against the game.** Inside `RequestModel`, `CreateObject`,
`RequestAnimDict`, `TaskPlayAnim` and the other natives that take one, model
and animation names complete from GTA V's own lists and the workspace's stream
files. Models are also read in backticks and `joaat('x')`, in the ESX, QBCore,
ox_lib and tgiann-core spawn helpers, compared with `GetEntityModel`, and in
config fields such as ``{ model = `adder` }``. Hover says where a name comes
from (the game, or the resource that streams it), what a dictionary holds, and
which model a number like `-1216765807` is; a clip its dictionary does not
have is a warning with a "did you mean", a model one letter or two off a known
one a hint. On by default; `"cfx.gameAssets": false` turns it off.

![Hovering an animation dictionary shows it comes from GTA V with 3 clips; the clip idle_e is flagged with "did you mean idle_a", and completion lists idle_a, idle_b and idle_c](docs/images/asset-names.gif)

**Weapons and the FiveM game references.** Weapon, component, ammo and pickup
names in `GiveWeaponToPed`, `GiveWeaponComponentToPed`, `CreatePickup` and 90
other natives complete from GTA V's weapon files and your weapon metas, with
the in-game label and hash on hover. The numbers and names that
[docs.fivem.net/docs/game-references](https://docs.fivem.net/docs/game-references/)
lists are read where they are used:

- controls in `IsControlJustPressed(0, 38)` and the other control natives, and
  `~INPUT_CONTEXT~` in a help text, show their key and pad button;
- blip sprites and colours, marker and checkpoint types, and vehicle colours
  show their name and the docs' picture;
- HUD colours, gamer tag components, profile settings, radio stations, zone
  names, `data_file` types and `~r~`-style text colours say what they are;
- `RegisterKeyMapping` mappers and keys complete and hover.

An empty argument (`SetBlipSprite(blip, |`) lists the ids by name. A radio
station, a zone compared with `GetNameOfZone(...)`, or a key mapping a letter
or two off a listed one is flagged with a "did you mean".

![Hovering joaat('WEAPON_PISTOL_MK2') and a flashlight component shows their in-game labels and hashes; -1569615261 next to GetSelectedPedWeapon reads as WEAPON_UNARMED; completion of weapon_carb offers the carbine rifles](docs/images/weapons.gif)

![Hovering IsControlJustPressed's 38 shows INPUT_PICKUP on E; SetBlipSprite's 357 shows the garage blip's picture; ~INPUT_CONTEXT~ and ~y~ in a help text show their key and colour; completion inside SetBlipColour lists the colours by name and the 5 it inserts hovers as Yellow](docs/images/game-refs.gif)

**Item names checked against your inventory.** The item given to
`tgiCore.addItem`, `xPlayer.addInventoryItem`, `Player.Functions.AddItem`,
`exports.ox_inventory:AddItem` and the other item calls is looked up in the
workspace's item lists: tgiann-inventory's `data/items.json`, ox_inventory's
`data/items.lua` and `data/weapons.lua`, qb-core's `QBShared.Items`, and the
items ESX resources insert with SQL. A name no list has is a warning, with a
"did you mean" when one is close: the usual cause is a script whose items were
never added to the inventory. Hover shows an item's label, weight and list;
completion offers the list's names.

**Stream files open in the editor.** Click a `.ydr`, `.yft`, `.ydd`, `.ytd` or
`.ycd` file and it opens in the asset viewer: a model with its LODs, triangle
counts and embedded textures, a texture dictionary, or an animation dictionary
whose clips play on the freemode ped. Escrow-encrypted files are named, never
read.

![A casino interior .ydr turns in the viewer, an embedded texture opens, then a .ytd shows the casino's wall art](docs/images/asset-model.gif)

![A shadow boxing clip from a .ycd plays on a stick figure of the freemode ped while the camera turns](docs/images/asset-anim.gif)

**Stream folder audit.** **CfxLua: Check Stream Folders** in the editor (or
`cfx-lua-ls stream`, or the MCP `stream_audit` tool) checks every resource's
`stream/` folder: files the game cannot load, files over FiveM's 16 MiB memory
warning with their largest textures, the same file name streamed from two
resources, and vehicles a `vehicles.meta` defines with no model to spawn.

![Check Stream Folders lists two texture dictionaries over 16 MiB with their largest textures, and a file streamed by two resources, in the Problems panel](docs/images/asset-stream.gif)

## Speed and memory

`--check` on the same 586 Lua files (6.7 MB) of a production server's own
scripts, back to back on the same machine (the escrow-encrypted files of that
server left out, so both read the same files):

| | time | peak memory |
|---|---|---|
| lua-language-server 3.19.2 | 45 s (43-47) | 1,010-1,060 MB |
| **cfx-lua-ls** (main, December 2026) | **1.8 s (1.7-1.9)** | **81-87 MB** |

Windows, 16 threads, a desktop with other programs open; median wall time with
the range in brackets (3 LuaLS runs, 6 cfx-lua-ls runs), peak working set
summed over the process and its children. GTA V's model and animation names
(`cfx.gameAssets`) are part of the cfx-lua-ls figure; without them it is about
75 MB.
Commands: `lua-language-server --check=<dir> --checklevel=Warning` and
`cfx-lua-ls check <dir> --all-files --level warning`.

## Check a whole server

```sh
cfx-lua-ls check path/to/resources
```

Every resource is read with its manifest; escrow-encrypted files are skipped.
`--format sarif` writes SARIF 2.1.0, `--fix` applies the quick fixes in place,
`--fail-on <level>` sets the exit code for CI. All options are in
[docs/CONFIGURATION.md](docs/CONFIGURATION.md#check-options).

```sh
cfx-lua-ls stream path/to/resources
```

checks the stream folders: unreadable, oversized and duplicate files
(`--format text|json`, `--fail-on error|warning`).

### In GitHub Actions

The repository is also an action: it downloads a released `cfx-lua-ls`, checks
the paths given, sends the results to code scanning and fails the step at the
chosen level.

```yaml
permissions:
  contents: read
  security-events: write
steps:
  - uses: actions/checkout@v4
  - uses: TGIANN/cfx-lua-ls@v1
    with:
      path: resources      # folders or files, separated by spaces (default .)
      fail-on: error       # error, warning, information, hint or none
      sarif: true          # upload to code scanning
```

## For AI agents (MCP)

`cfx-lua-ls mcp` is a [Model Context Protocol](https://modelcontextprotocol.io)
server over stdio, so an agent can lint code before writing it and look up
natives, exports and events instead of guessing them. For Claude Code:

```sh
claude mcp add cfx-lua-ls -- /path/to/cfx-lua-ls mcp
```

| tool | |
|---|---|
| `check` | diagnostics for a file or folder, or for unsaved text; optional fixed text |
| `lint_snippet` | lint code before it is written to a file (side, the plugins it runs with, known globals) |
| `native` | a native by name or a search: side, game, parameters, docs |
| `rules` | what each rule flags and why |
| `resource_info` | a file's resource, side, manifest imports and globals |
| `exports` | a resource's exports, from the server's own copy: parameters, side, deprecation, docs, file:line |
| `members` | what an expression holds at the end of a file (`QBCore.Functions`, `lib.callback`) |
| `events` | where an event is registered and triggered, or a search over event names |
| `asset` | where a model, animation dictionary or clip comes from (GTA V or a stream file), with LODs, textures and clip lengths |
| `stream_audit` | unreadable, oversized and duplicate files in the stream folders |

## LuaLS compatibility

cfx-lua-ls is a from-scratch Rust port of
[lua-language-server](https://github.com/LuaLS/lua-language-server), checked
against LuaLS's own test cases:

| LuaLS test set | passing | not scored |
|---|---|---|
| type inference | 609 / 609 | 1 (a `??` operator CfxLua does not have) |
| diagnostics | 538 / 538 | |
| hover | 185 / 185, word for word | 8 (Chinese locale text, plain Lua 5.4's `utf8` / `_G`, `//` comments, a hover on `global *`) |
| completion | 209 / 209 | |
| names (definition, references, rename) | 123 / 136 | 13, each with its reason in the test |

Every LuaLS diagnostic code is implemented, the ones LuaLS ships off stay off,
and `codestyle-check`, `name-style-check` and `spell-check` give LuaLS's
findings on real server code. The formatter follows EmmyLuaCodeStyle and reads
`.editorconfig`. Where a check would guess on FiveM code it is narrower than
LuaLS by default; `"cfx.lualsCompat": true` restores LuaLS's behaviour
([configuration](docs/CONFIGURATION.md#cfxlualscompat)).

## Configuration

`.luarc.json` and the editor's `Lua.*` settings, with LuaLS's keys:

```json
{
  "diagnostics.disable": ["fivem/citizen-prefix"],
  "diagnostics.globals": ["Config"]
}
```

`"cfx.gameAssets": false` turns off the model and animation names, and
`"runtime.version": "Lua 5.5"` reads a resource made only for GTA V Enhanced
as Lua 5.5. Rule levels,
groups, LuaLS's type switches, `Lua.workspace.library` and the `check` options: [docs/CONFIGURATION.md](docs/CONFIGURATION.md).

The core knows FiveM and Lua; ox_lib, ESX, QB, Qbox, tgiann-core and the
inventories come in as plugins. Your own framework, core or inventory: describe
its imports, item calls and money setters in a JSON plugin and name it in
`"cfx.plugins"`, no code change ([docs/PLUGINS.md](docs/PLUGINS.md)).

## Build from source

```sh
cargo build --release            # the server: target/release/cfx-lua-ls
cd editors/vscode
npm ci
npm run typecheck
npm run build                    # the extension
```

Run VS Code with `--extensionDevelopmentPath=<repo>/editors/vscode` and set
`cfxLuaLs.server.path` to `<repo>/target/release/cfx-lua-ls(.exe)`. The plan,
the design decisions and what is still open are in
[docs/ROADMAP.md](docs/ROADMAP.md).

## License

MIT. Behaviour, tests and library definitions come from lua-language-server,
EmmyLuaCodeStyle and fivem-lls-addon, all MIT; see [NOTICE](NOTICE).
