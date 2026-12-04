# Plugins

cfx-lua-ls itself knows FiveM (natives, fxmanifest, events, exports, NUI,
state bags, game assets) and Lua. Everything about a library, framework, core or
inventory comes from a plugin. The built-in plugins live in
[crates/ide/src/plugins](../crates/ide/src/plugins), one folder per system, each
with its data (`plugin.json`) and its Rust code (rules, readers, hooks):

`ox_lib`, `ai-lib`, `oxmysql`, `es_extended`, `qb-core`, `qbx_core`,
`tgiann-core`, `ox_inventory`, `tgiann-inventory`, `qb-inventory`, and
`common-setters` (money, item and job setters many frameworks share).

Your own framework, core or inventory is added with a JSON plugin: the globals
an `@resource/file.lua` import defines, the calls that take an item name, an
inventory's exports, the setters a client value must not reach unchecked. The
rules pick it up; nothing in the server changes. A JSON plugin is data only: it
never runs code. The built-in `plugin.json` files are examples of every key.

The JSON format is experimental: version 1 may still change before it is
released.

## Using a JSON plugin

Name the files in `.luarc.json`, relative to its folder:

```json
{
  "cfx.plugins": ["plugins/my-core.json"]
}
```

A plugin is read again when `.luarc.json` changes;
after editing only the plugin file, save `.luarc.json` or restart the server. A
broken plugin is left out and a wrong entry skipped; the reason goes to the
server's log (the `check` command prints it).

## Format

```json
{
  "format": 1,
  "name": "my-core",
  "description": "My core's import, item calls and money setters.",
  "imports": {
    "@my-core/import.lua": ["MyCore"]
  },
  "itemCalls": {
    "MyCore.giveItem": 1,
    "MyCore.hasItem": { "arg": 1, "list": true }
  },
  "inventories": {
    "my-inventory": {
      "AddItem": { "server": 1 },
      "Search": { "server": 2, "client": 1, "list": true }
    }
  },
  "itemLists": {
    "my-inventory": [
      { "file": "data/items.json", "json": "records" },
      { "file": "shared/items.lua", "table": "Shared.Items" },
      { "file": "data/weapons.lua" }
    ]
  },
  "netArgSinks": ["grantCash", "setRank"]
}
```

| Key | What it does |
|---|---|
| `format` | Required, `1`. A plugin of another format is left out. |
| `name`, `description` | For people; not read. |
| `imports` | `@resource/file.lua` -> the globals it defines. Added to what the workspace's copy of the file shows, and used alone when that resource is not in the workspace. An import whose globals are unknown turns `undefined-global` off for the files that load it; once a plugin names them, other unknown names there are reported, so list every global the file defines. |
| `itemCalls` | A call path as written (`MyCore.giveItem`) -> the item name's argument (0 = first). `{ "arg": n, "list": true }` when a table of names is accepted too. `fivem/unknown-item` checks the names there, and hover and completion offer the workspace's items. |
| `inventories` | An inventory resource -> its exports that take an item name: the argument on the server and on the client side (leave a side out when it has none), and `list` as above. Read only when the resource is in the workspace. |
| `itemLists` | A resource -> the files that hold its item list. A `.json` file: the object at the key path `json` (`a.b`; left out: the whole file), its keys the item names, or an array of objects with a `name`; `label` (a string, or one per language) and `weight` are read. A `.lua` file: the table literal it returns, or with `table` the one it assigns to that name (`Shared.Items`); its keys are the names, `label` and `weight` are read. Only a returned table literal or one assigned to a global name is read, not a `local`. The files are read from the workspace, a Lua list also as you type. A list that is not where the plugin says, is empty (filled later by code) or has a key the text does not show turns `fivem/unknown-item` off rather than report every name. |
| `netArgSinks` | Method or function names (any case) that give a player money, items, weapons, a job or permissions: `fivem/unchecked-net-arg` reports a server net event parameter passed into one unread. |

The built-in plugins read the lists of the systems they know
(`tgiann-inventory/data/items.json`, ox_inventory's `data/items.lua`,
`QBShared.Items`), and the core an SQL `INSERT INTO items`.

What a JSON plugin cannot do yet: rules that need logic (ox_lib's `cache.*`
suggestions, ai-lib's handlers, the player-object checks of ESX and QB) are
written in Rust in the built-in plugins. Ask for a key in an issue when your
system needs one.

## Writing a built-in plugin

A built-in plugin is a module in `crates/ide/src/plugins/<system>/` that
implements the `Plugin` trait ([plugin.rs](../crates/ide/src/plugin.rs)) and is
listed in `plugins::ALL`. Every hook has a default that does nothing, so a
plugin implements only what its system needs. The core does not name a
library: [`tests/plugin_boundary.rs`](../crates/ide/tests/plugin_boundary.rs)
fails when one of the names it lists appears in core code beyond the few
documented examples it allows, so a new system's names belong in its plugin
(and in that list).

| Hook | What it gives the core |
|---|---|
| `name`, `data` | The plugin's name (as the MCP `plugins` argument and `resource_info` write it) and its `plugin.json`, read like a JSON plugin. |
| `rules`, `lint_node` | The plugin's rule codes with their docs, and the check run on each syntax node of a file the plugin is active in. |
| `active` | Whether the system is in a file's Lua state (ox_lib: the manifest loads `@ox_lib/init.lua`). Most hooks below run only where it is. |
| `defines_global`, `missing_global_hint` | Globals the system defines without a file to read them from, and the hint added to `undefined-global` when one is used where the system is not loaded. |
| `local_ped`, `covers_native` | Where the system keeps the local ped (`cache.ped`), and natives one of its own rules reports, so the core's rules leave them alone. |
| `member_globals` | The globals whose files and members the plugin shapes (`lib`, `aiLib`). The three hooks below are asked only for these. |
| `global_files` | More files that may define such a global or a field of it, with the state each runs in (ox_lib's `lib.x` falls back to ox_lib's own files and to `imports/x/`). |
| `lazy_fields` | Fields loaded on first use, listed for completion (`lib.<module>`). |
| `filter_members` | Takes members away from such a global in a state (ai-lib's client-only and server-only modules). |
| `state_files` | More files a Lua state sees given the ones it does: what a library runs at start in every resource that loads it. |
| `init_runs` | The files an `@res/init.lua` import runs at start, whose globals the importer sees (ox_lib's `Class`). |
| `event_call`, `callback_prefix` | What a call of the system's event or callback function does (handler, trigger, callback, which argument is the sender), and the net event prefix its callbacks travel as. Used by `events`, completion and hover. |
| `file_facts` | What the plugin reads from a file's text once per edit, one value per kind of fact. Other hooks read them back with `Workspace::resource_file_facts::<T>()`; a change resets what depends on them. |
| `file_lints` | Rules over a whole file that need the workspace (other files, exports, locale keys). |
| `translation` | The lint for a translation call's key (`_U('key')`, `Lang:t('key')`). |
| `item_facts` | Like `file_facts`, for what a file says about the system's item lists; kept apart, so the item index is rebuilt only when these change. |
| `item_lists` | The item lists the system keeps in Lua files (`QBShared.Items`, ox_inventory's returned tables), from its item facts, and names registered at run time. |
| `item_methods` | The player object's methods that take an item name (`addInventoryItem`): a resource that defines one itself calls its own, not the framework's. |
| `item_files`, `read_item_file` | Non-Lua files of a resource that are the system's own item list (tgiann-inventory's JSON), and how to read them. |
| `loads_code`, `sql_query` | Whether a file calls the system's code loader, and the query argument of a call that runs SQL (`security/sql-concatenation`). |

Each plugin keeps its tests next to its code. A change that moves code between
the core and a plugin must leave the `check` output of real servers unchanged.
