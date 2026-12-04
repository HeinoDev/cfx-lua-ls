# CfxLua Language Server

**The Lua language server and linter built for FiveM.** A Rust port of
lua-language-server in a fraction of its memory, plus what FiveM code needs: `fxmanifest.lua` sides and imports, natives, exports, events, ox_lib,
QBCore, Qbox and ESX. Written in Rust.

![A server event handler: cfx-lua-ls flags a value joined into an SQL query and a client value passed to AddItem unchecked](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/security.png)

## Features

- **Reads your server the way FiveM does.** Every `fxmanifest.lua` decides
  which files run on the client, the server or both, what they import and which
  globals each file can see.
- **Light.** Checking 586 files takes about 85 MB where lua-language-server
  takes a gigabyte, and runs about 25 times faster
  ([numbers](https://github.com/TGIANN/cfx-lua-ls#speed-and-memory)).
- **143 rules.** Every LuaLS diagnostic, plus 80 of its own: code that breaks on
  Lua 5.5 (FiveM for GTA V Enhanced), client values passed
  unchecked into money and item calls, values joined into SQL text, unknown
  exports, events fired with the wrong arguments, natives on the wrong side,
  ox_lib's `cache` values, translation keys no language file has, item names
  your inventory does not define,
  performance traps
  ([full list](https://github.com/TGIANN/cfx-lua-ls/blob/main/docs/RULES.md)).
- **ox_lib aware.** `lib.` completes ox_lib's modules for the file's side;
  `PlayerPedId()` becomes `cache.ped` in one key.
- **Your frameworks, from your workspace.** Exports and framework objects
  (`exports['qb-core']:GetCoreObject()`, `ESX.GetPlayerFromId(src).`) complete
  with their parameters and docs; go-to-definition opens them, from Lua and
  from TypeScript resources alike. Event names complete inside
  `TriggerServerEvent('` and jump to their handlers.
- **ai-lib aware.** `aiLib.` lists the modules of the file's side, a module of
  the other side is an error, and callback names complete and jump.
- **Natives.** Hover, completion and signature help with the native docs.
- **Types.** LuaCATS annotations across the workspace: hover, inlay hints
  (`Lua.hint.enable`, off by default, on in the screenshots) and type checks.
- **Formatter.** EmmyLuaCodeStyle's style, from `.editorconfig`.
- **GTA V model and animation names.** In `RequestModel`, `TaskPlayAnim` and
  the other natives that take one, in spawn helpers, model comparisons and
  config fields like ``{ model = `adder` }``, names complete from the game's
  own lists and your stream files, hover says where a name (or a hash number)
  comes from, and a clip its dictionary does not have or a mistyped model is
  flagged with a "did you mean".
- **Weapons and game references.** Weapon and component names complete with
  their in-game labels; control numbers and `~INPUT_X~` codes show their key,
  blip sprites, markers and vehicle colours their picture, and HUD colours,
  radio stations, zones, key mappings and `data_file` types what they are,
  from [the FiveM docs' game references](https://docs.fivem.net/docs/game-references/).
- **Asset viewer.** `.ydr`, `.yft`, `.ydd`, `.ytd` and `.ycd` files open with
  a click: models with their LODs and textures, texture dictionaries, and
  animation clips played on the freemode ped.
- **Stream folder audit.** **CfxLua: Check Stream Folders** lists files the
  game cannot load, files over FiveM's 16 MiB warning with their largest
  textures, file names streamed twice, and vehicles a `vehicles.meta` defines
  with no model.

![Hovering PlayerPedId() shows the cache.ped suggestion and the native's docs; Ctrl+. offers "Use cache.ped" and applies it](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/quick-fix.gif)

![Typing lib. lists ox_lib's modules, lib.callback. its functions, and lib.callback.await( shows the parameters and offers the workspace's event names](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/completion.gif)

![Passing the client's price into exports.ox_inventory:AddItem is flagged as you type](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/security.gif)

![Hovering joaat('WEAPON_PISTOL_MK2') and a flashlight component shows their in-game labels and hashes; -1569615261 next to GetSelectedPedWeapon reads as WEAPON_UNARMED; completion of weapon_carb offers the carbine rifles](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/weapons.gif)

![Hovering IsControlJustPressed's 38 shows INPUT_PICKUP on E; SetBlipSprite's 357 shows the garage blip's picture; ~INPUT_CONTEXT~ and ~y~ in a help text show their key and colour; completion inside SetBlipColour lists the colours by name and the 5 it inserts hovers as Yellow](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/game-refs.gif)

![Hovering an animation dictionary shows it comes from GTA V with 3 clips; the clip idle_e is flagged with "did you mean idle_a", and completion lists idle_a, idle_b and idle_c](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/asset-names.gif)

![A casino interior .ydr turns in the viewer, an embedded texture opens, then a .ytd shows the casino's wall art](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/asset-model.gif)

![A shadow boxing clip from a .ycd plays on a stick figure of the freemode ped while the camera turns](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/asset-anim.gif)

![Check Stream Folders lists two texture dictionaries over 16 MiB with their largest textures, and a file streamed by two resources, in the Problems panel](https://raw.githubusercontent.com/TGIANN/cfx-lua-ls/main/docs/images/asset-stream.gif)

## Coming from the Lua (LuaLS) extension

Settings use LuaLS's keys (`.luarc.json`, `Lua.*`), and the diagnostic codes
and annotations are the same. Disable the Lua extension for the workspace,
or both servers run and every problem shows twice.

## Settings

| setting | default | |
|---|---|---|
| `cfxLuaLs.server.path` | empty | Absolute path to `cfx-lua-ls`, from user settings only (a workspace cannot choose the program that runs). Empty: the binary shipped in the extension, else `cfx-lua-ls` from an absolute `PATH` folder. |
| `cfxLuaLs.trace.server` | `off` | `messages` / `verbose` log the protocol to the output channel. |
| `cfx.gameAssets` | `true` | `false` turns off the GTA V model and animation names (completion, hover and the three `unknown-*` rules). Set in `.luarc.json`. |
| `Lua.runtime.version` | `Lua 5.4` | `Lua 5.5` reads the files as FiveM for GTA V Enhanced: `global` declarations and the other 5.5 syntax are allowed and checked, and code 5.5 cannot compile is an error. |
| `Lua.*` | | LuaLS's settings: `Lua.diagnostics.*`, `Lua.workspace.library`, `Lua.hint.enable`, ... ([configuration](https://github.com/TGIANN/cfx-lua-ls/blob/main/docs/CONFIGURATION.md)) |

Commands: **CfxLua: Restart Language Server**, **CfxLua: Check Stream Folders**.

The same engine runs as a CLI for whole servers, a GitHub Action with code
scanning and an MCP server for AI agents: see the
[repository](https://github.com/TGIANN/cfx-lua-ls).
