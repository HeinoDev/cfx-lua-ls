//! Plugins: everything the server knows about a library, framework, core or
//! inventory. The core knows FiveM and Lua only; ox_lib, ESX, QB, an inventory
//! come in as plugins (`crate::plugins`), each a module of its own with its data
//! (`plugin.json`) and its rules. A server owner adds a system of their own with
//! a JSON plugin (`docs/PLUGINS.md`), named in `.luarc.json` `cfx.plugins`; it is
//! read by the same reader as the built-in data and never runs code.
//!
//! The plugins in force travel with the workspace ([`Plugins`]), never through a
//! global: two workspaces (tests, the MCP server) can hold different sets.

use crate::lint::Severity;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// The JSON plugin format this build reads.
pub const FORMAT: u64 = 1;

/// A rule a plugin adds: its code (the group prefix included, `ox/cache-ped`),
/// default severity (`None`: off unless turned on) and one-line description.
#[derive(Debug, Clone, Copy)]
pub struct Rule {
    pub code: &'static str,
    pub severity: Option<Severity>,
    pub doc: &'static str,
}

/// A built-in plugin.
pub(crate) trait Plugin: Send + Sync {
    /// The system's name (`ox_lib`, `tgiann-inventory`).
    fn name(&self) -> &'static str;
    /// Its data, in the JSON plugin format.
    fn data(&self) -> &'static str {
        ""
    }
    /// The rules it adds.
    fn rules(&self) -> &'static [Rule] {
        &[]
    }

    /// Lints a node of the tree walk (every node, in order; the plugin checks
    /// whether it applies to the file: `l.ctx.active`).
    fn lint_node(&self, _l: &mut crate::lint::Linter<'_>, _n: &cfx_lua_syntax::SyntaxNode) {}

    /// The globals whose files and members the system shapes (`lib`,
    /// `aiLib`): [`Plugin::global_files`], [`Plugin::lazy_fields`] and
    /// [`Plugin::filter_members`] are asked only for these.
    fn member_globals(&self) -> &'static [&'static str] {
        &[]
    }

    /// More files that may define one of the system's globals at `path` in a
    /// state (`res`, `side`), whose files are `files`; with the state each
    /// runs in (`lib` falls back to ox_lib's own, `lib.x` to its module).
    #[allow(clippy::too_many_arguments)]
    fn global_files<'a>(
        &self,
        _q: &crate::workspace::query::Q<'a>,
        _path: &[String],
        _res: Option<usize>,
        _side: crate::manifest::FileSide,
        _files: &[&'a str],
        _out: &mut Vec<(&'a str, crate::workspace::query::Cx)>,
    ) {
    }

    /// Fields of one of the system's globals loaded on first use, with the
    /// file each loads from (`lib.<module>`), sorted by name, given the files
    /// that may define the global.
    fn lazy_fields<'a>(&self, _q: &crate::workspace::query::Q<'a>, _side: crate::manifest::FileSide, _files: &[&'a str]) -> Vec<(&'a str, &'a str)> {
        Vec::new()
    }

    /// Takes from the members listed for one of the system's globals in a
    /// state (`res`, `side`).
    fn filter_members(
        &self,
        _q: &crate::workspace::query::Q<'_>,
        _res: Option<usize>,
        _side: crate::manifest::FileSide,
        _out: &mut Vec<crate::workspace::query::Member>,
    ) {
    }

    /// More files a state sees, given the ones it does (`files`): what a
    /// library runs at start in every resource that loads it.
    fn state_files<'a>(&self, _q: &crate::workspace::query::Q<'a>, _files: &mut Vec<&'a str>) {}

    /// The files (relative to the resource at `root`) an `@res/init.lua`
    /// import runs at start, whose globals the importer sees.
    fn init_runs(&self, _root: &std::path::Path) -> Vec<String> {
        Vec::new()
    }

    /// What a call of one of the system's event functions does, by its callee
    /// (`aiLib.onClientEvent`). Read while a file is summarized: built-in
    /// plugins only.
    fn event_call(&self, _callee: &str) -> Option<EventCall> {
        None
    }

    /// The prefix of the net event a callback of the system travels as.
    fn callback_prefix(&self) -> Option<&'static str> {
        None
    }

    /// Whether the system is in this file's Lua state (`info`: the file's).
    fn active(&self, _ws: &crate::workspace::Workspace, _path: &std::path::Path, _info: &crate::workspace::FileInfo) -> bool {
        false
    }

    /// Where the system keeps the local player's ped for a file it is active
    /// in (`cache.ped`), offered in place of `GetPlayerPed(-1)`.
    fn local_ped(&self, _ctx: &crate::lint::Context<'_>) -> Option<&'static str> {
        None
    }

    /// A native whose calls one of the system's own rules reports where it is
    /// active, so the core's rules leave it alone.
    fn covers_native(&self, _name: &str) -> bool {
        false
    }

    /// A global the system defines where it is active.
    fn defines_global(&self, _name: &str) -> bool {
        false
    }

    /// What the plugin reads from a file's text, once per edit, for its
    /// resource-wide rules (`Workspace::resource_facts`); one value per kind
    /// of fact, each of its own type.
    fn file_facts(&self, _text: &str, _root: &cfx_lua_syntax::SyntaxNode, _out: &mut Vec<Box<dyn FileFacts>>) {}

    /// Like [`Plugin::file_facts`], for what a file says about the system's
    /// item lists (read back by [`Plugin::item_lists`]): kept apart, so the
    /// workspace's item index is rebuilt only when these change.
    fn item_facts(&self, _text: &str, _root: &cfx_lua_syntax::SyntaxNode, _out: &mut Vec<Box<dyn FileFacts>>) {}

    /// The item lists the system reads from the workspace's files
    /// (`QBShared.Items`, an inventory's data files), from its file facts.
    fn item_lists<'a>(&self, _ws: &'a crate::workspace::Workspace, _out: &mut crate::workspace::items::ItemLists<'a>) {}

    /// The files of a resource named `resource` that are the system's own item
    /// list, read at scan and when they change.
    fn item_files(&self, _resource: &str) -> &'static [&'static str] {
        &[]
    }

    /// The methods of the system's player object that take an item name
    /// (`addInventoryItem`): a resource that defines one itself calls its own.
    fn item_methods(&self) -> &'static [&'static str] {
        &[]
    }

    /// The items of one of [`Plugin::item_files`].
    fn read_item_file(&self, _text: &str) -> Option<Vec<crate::workspace::items::Item>> {
        None
    }

    /// Rules over a whole file that need the workspace (other files, exports,
    /// resources); `push(code, range, message)`.
    fn file_lints(&self, _f: &crate::workspace::query::FileCx<'_>, _push: &mut dyn FnMut(&'static str, crate::TextRange, String)) {}

    /// A call of a global function with a literal first argument
    /// (`_U('key')`, `Lang:t('key')`): `None` when the call is not the
    /// system's translation function, else the lint for its key, if any. The
    /// first plugin that answers wins. `state` is the plugin's own, kept for
    /// the file (its language tables, read once).
    fn translation(
        &self,
        _ws: &crate::workspace::Workspace,
        _call: &TranslationCall<'_>,
        _state: &mut Option<Box<dyn std::any::Any>>,
    ) -> Option<Option<(&'static str, String)>> {
        None
    }

    /// Whether a file's text calls the system's code loader (the file may run
    /// code it reads at run time). Read when a file is summarized.
    fn loads_code(&self, _text: &str) -> bool {
        false
    }

    /// The query argument of a call that runs SQL (`security/sql-concatenation`).
    fn sql_query(&self, _l: &crate::lint::Linter<'_>, _call: &cfx_lua_syntax::SyntaxNode) -> Option<cfx_lua_syntax::SyntaxNode> {
        None
    }

    /// Added to `undefined-global` for one of the system's globals in a file it
    /// is not loaded for (say how to load it).
    fn missing_global_hint(&self, _name: &str) -> Option<&'static str> {
        None
    }
}

/// The `TriggerEvent('<event>', ...)` calls of a file.
pub(crate) fn trigger_event_calls<'a>(
    f: &'a crate::workspace::query::FileCx<'_>,
    event: &'a str,
) -> impl Iterator<Item = cfx_lua_syntax::SyntaxNode> + 'a {
    use cfx_lua_syntax::SyntaxKind::*;
    f.parse.syntax().descendants().filter(move |n| {
        n.kind() == CALL_EXPR
            && n.first_child().is_some_and(|c| c.kind() == NAME_EXPR && &f.text[c.text_range()] == "TriggerEvent")
            && n
                .children()
                .find(|c| c.kind() == ARG_LIST)
                .and_then(|a| a.children().next())
                .filter(|a| a.kind() == LITERAL_EXPR)
                .is_some_and(|a| crate::util::unquote(f.text[a.text_range()].trim()) == Some(event))
    })
}

/// What a plugin reads from one file, kept with the file's summary
/// (`Plugin::file_facts`): any type that compares, so an edit that changes
/// nothing a plugin reads does not count as a change.
pub(crate) trait FileFacts: std::any::Any + Send + Sync + std::fmt::Debug + std::panic::RefUnwindSafe + std::panic::UnwindSafe {
    fn as_any(&self) -> &dyn std::any::Any;
    fn same(&self, other: &dyn FileFacts) -> bool;
}

impl<T: std::any::Any + Send + Sync + std::fmt::Debug + std::panic::RefUnwindSafe + std::panic::UnwindSafe + PartialEq> FileFacts for T {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn same(&self, other: &dyn FileFacts) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }
}

/// The built-in plugins' facts of a file, in the order of
/// [`crate::plugins::ALL`]: [`Plugin::file_facts`], and apart from them
/// [`Plugin::item_facts`].
#[derive(Debug, Clone, Default)]
pub(crate) struct PluginFacts {
    facts: Vec<std::sync::Arc<dyn FileFacts>>,
    items: Vec<std::sync::Arc<dyn FileFacts>>,
}

fn same(a: &[std::sync::Arc<dyn FileFacts>], b: &[std::sync::Arc<dyn FileFacts>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.same(&**b))
}

impl PartialEq for PluginFacts {
    fn eq(&self, other: &Self) -> bool {
        same(&self.facts, &other.facts) && same(&self.items, &other.items)
    }
}

impl PluginFacts {
    pub(crate) fn read(text: &str, root: &cfx_lua_syntax::SyntaxNode) -> PluginFacts {
        let (mut facts, mut items) = (Vec::new(), Vec::new());
        for p in crate::plugins::ALL {
            p.file_facts(text, root, &mut facts);
            p.item_facts(text, root, &mut items);
        }
        let arc = |v: Vec<Box<dyn FileFacts>>| v.into_iter().map(std::sync::Arc::from).collect();
        PluginFacts { facts: arc(facts), items: arc(items) }
    }

    /// The facts of type `T` (each plugin has its own type).
    pub(crate) fn get<T: 'static>(&self) -> Option<&T> {
        self.facts.iter().chain(&self.items).find_map(|f| f.as_any().downcast_ref::<T>())
    }

    /// Whether the item facts are the same as `other`'s.
    pub(crate) fn same_items(&self, other: &PluginFacts) -> bool {
        same(&self.items, &other.items)
    }

    pub(crate) fn has_items(&self) -> bool {
        !self.items.is_empty()
    }
}

/// The plugins that shape a global ([`Plugin::member_globals`]). A short
/// list, scanned: this runs for every global a query resolves.
pub(crate) fn hooked(name: &str) -> impl Iterator<Item = &'static dyn Plugin> + '_ {
    static HOOKS: std::sync::OnceLock<Vec<(&'static str, &'static dyn Plugin)>> = std::sync::OnceLock::new();
    HOOKS
        .get_or_init(|| crate::plugins::ALL.iter().flat_map(|p| p.member_globals().iter().map(move |g| (*g, *p))).collect())
        .iter()
        .filter(move |(g, _)| *g == name)
        .map(|(_, p)| *p)
}

/// What a call of a system's event function does ([`Plugin::event_call`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EventCall {
    /// Registers a handler; else triggers.
    pub handler: bool,
    /// A callback: the net event is [`callback_prefix`] + the name written.
    pub callback: bool,
    /// The handler gets the sender's id before what was sent (a net event
    /// from a client).
    pub sender_first: bool,
    /// Triggered towards the server.
    pub server_bound: bool,
}

/// The event function a callee is, from the built-in plugins.
pub(crate) fn event_call(callee: &str) -> Option<EventCall> {
    crate::plugins::ALL.iter().find_map(|p| p.event_call(callee))
}

/// The prefix of the net event a callback travels as (`aicore:cb:`).
pub fn callback_prefix() -> &'static str {
    crate::plugins::ALL.iter().find_map(|p| p.callback_prefix()).unwrap_or_default()
}

/// A call that may be a translation (`Plugin::translation`).
pub(crate) struct TranslationCall<'a> {
    /// The global called (`_U`), or the object of a method call (`Lang`).
    pub name: &'a str,
    /// The method of a method call (`t`).
    pub method: Option<&'a str>,
    pub method_call: bool,
    /// The literal first argument.
    pub key: &'a str,
    /// The resource whose language files count.
    pub res: usize,
    pub side: crate::manifest::FileSide,
}

/// The built-in plugins active for a file (a set over [`crate::plugins::ALL`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Active(u64);

impl Active {
    /// The plugins of these names (`ox_lib`, `ai-lib`).
    pub fn named(names: &[&str]) -> Active {
        Active(crate::plugins::ALL.iter().enumerate().filter(|(_, p)| names.contains(&p.name())).fold(0, |m, (i, _)| m | 1 << i))
    }

    pub fn has(self, name: &str) -> bool {
        crate::plugins::ALL.iter().position(|p| p.name() == name).is_some_and(|i| self.0 >> i & 1 == 1)
    }

    /// The names, in plugin order.
    pub fn names(self) -> Vec<&'static str> {
        self.plugins().map(|p| p.name()).collect()
    }

    pub(crate) fn plugins(self) -> impl Iterator<Item = &'static dyn Plugin> {
        crate::plugins::ALL.iter().enumerate().filter(move |(i, _)| self.0 >> i & 1 == 1).map(|(_, p)| *p)
    }

    pub(crate) fn with(self, i: usize) -> Active {
        Active(self.0 | 1 << i)
    }
}

/// An item list file a JSON plugin names (`itemLists`), in a resource.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemList {
    /// The path relative to the resource, with `/`.
    pub file: String,
    pub source: ListSource,
}

/// Where in its file an item list is.
#[derive(Debug, Clone, PartialEq)]
pub enum ListSource {
    /// A JSON file: the object (item name -> fields) or the array (objects
    /// with a `name`) at this key path (`a.b`; empty: the whole file).
    Json(String),
    /// A Lua file: the table literal it returns (`None`) or assigns to this
    /// name (`MyItems`, `Shared.Items`).
    Lua(Option<String>),
}

/// An inventory export that takes an item name: its argument on each side, and
/// whether a table of names is accepted too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemExport {
    pub server: Option<usize>,
    pub client: Option<usize>,
    pub list: bool,
}

/// The data of every plugin in force, merged.
#[derive(Debug, Default)]
pub struct Data {
    /// `@res/file` (lowercase) -> the globals it defines.
    pub imports: HashMap<String, HashSet<String>>,
    /// `A.b` -> the item name's argument, and whether a table of names is accepted.
    pub item_calls: HashMap<String, (usize, bool)>,
    /// Inventory resource (lowercase) -> export -> its item argument.
    pub inventories: HashMap<String, HashMap<String, ItemExport>>,
    /// Resource (lowercase) -> the item list files JSON plugins name in it.
    pub item_lists: HashMap<String, Vec<ItemList>>,
    /// Method names (lowercase) a server net event must not pass a client value to.
    pub net_arg_sinks: HashSet<String>,
    /// Calls that yield the running coroutine besides `Wait` and the `.await` /
    /// `.Await` ones (`source` is restored after them).
    pub yield_calls: HashSet<String>,
    /// Server net event handlers besides `RegisterNetEvent`: whether the first
    /// parameter is the sender's id (not a client value).
    pub net_handlers: HashMap<String, NetHandler>,
    /// Methods that take an item name, by method name: on a local
    /// (`xPlayer.addInventoryItem`) or a field of one (`Player.Functions.AddItem`).
    pub item_methods: HashMap<String, Vec<ItemMethod>>,
    /// Calls with arguments that name a model, dict, clip or weapon:
    /// `lib.requestModel` -> `[(0, Model)]`.
    pub asset_calls: HashMap<String, Vec<(usize, crate::assets::AssetRole)>>,
    /// The same for a method on any object (`xPlayer.addWeapon`).
    pub asset_methods: HashMap<String, Vec<(usize, crate::assets::AssetRole)>>,
}

/// `"model"`, `"weapon"`... in `assetCalls` / `assetMethods`.
fn asset_role(name: &str) -> Option<crate::assets::AssetRole> {
    use crate::assets::AssetRole;
    use cfx_lua_assets::game::WeaponKind;
    Some(match name {
        "model" => AssetRole::Model,
        "dict" => AssetRole::Dict,
        "clip" => AssetRole::Clip,
        "weapon" => AssetRole::Weapon(WeaponKind::Weapon),
        "component" => AssetRole::Weapon(WeaponKind::Component),
        "ammo" => AssetRole::Weapon(WeaponKind::Ammo),
        "pickup" => AssetRole::Weapon(WeaponKind::Pickup),
        _ => return None,
    })
}

/// `[[0, "model"], [1, "dict"]]`.
fn asset_roles(v: &Value) -> Option<Vec<(usize, crate::assets::AssetRole)>> {
    v.as_array()?
        .iter()
        .map(|pair| {
            let p = pair.as_array().filter(|p| p.len() == 2)?;
            Some((arg(&p[0])?, asset_role(p[1].as_str()?)?))
        })
        .collect()
}

/// A method that takes an item name (`itemMethods`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemMethod {
    /// `None`: the method is on a local; `Some("Functions")`: on that field of one.
    pub field: Option<String>,
    pub arg: usize,
    pub list: bool,
}

/// A server net event handler a plugin knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetHandler {
    pub sender_first: bool,
}

/// The plugins in force: the built-in ones and the user's JSON plugins.
#[derive(Debug)]
pub struct Plugins {
    pub data: Data,
}

/// Every built-in plugin's name, in plugin order.
pub fn builtin_names() -> Vec<&'static str> {
    crate::plugins::ALL.iter().map(|p| p.name()).collect()
}

/// The globals a built-in plugin's library gives the files that import it
/// (its `imports` data, every file together): what a snippet run with the
/// plugin sees.
pub fn import_globals(name: &str) -> Vec<String> {
    let Some(p) = crate::plugins::ALL.iter().find(|p| p.name() == name) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<Value>(p.data()) else { return Vec::new() };
    let files = v["imports"].as_object().into_iter().flat_map(|m| m.values());
    files.filter_map(Value::as_array).flatten().filter_map(|g| g.as_str().map(String::from)).collect()
}

/// Every built-in plugin's rules, in plugin order.
pub fn builtin_rules() -> impl Iterator<Item = &'static Rule> {
    crate::plugins::ALL.iter().flat_map(|p| p.rules().iter())
}

impl Plugins {
    /// The built-in plugins alone.
    pub fn builtin() -> &'static Plugins {
        static B: LazyLock<Plugins> = LazyLock::new(Plugins::default);
        &B
    }

    /// The built-in plugins and the user's JSON plugins (a label for messages,
    /// the text), with what was wrong with the latter: a broken plugin is left
    /// out, a wrong entry skipped.
    pub fn with_user(user: &[(String, String)]) -> (Plugins, Vec<String>) {
        let mut errors = Vec::new();
        let mut data = Data::default();
        for p in crate::plugins::ALL {
            if p.data().is_empty() {
                continue;
            }
            let label = format!("built-in {}", p.name());
            match serde_json::from_str::<Value>(p.data()) {
                Ok(v) => read(&mut data, &label, &v, &mut errors),
                Err(e) => errors.push(format!("{label}: not JSON: {e}")),
            }
        }
        for (label, text) in user {
            match serde_json::from_str::<Value>(text) {
                Ok(v) => read(&mut data, label, &v, &mut errors),
                Err(e) => errors.push(format!("{label}: not JSON: {e}")),
            }
        }
        (Plugins { data }, errors)
    }
}

impl Default for Plugins {
    fn default() -> Self {
        Plugins::with_user(&[]).0
    }
}

fn arg(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok())
}

fn read(out: &mut Data, label: &str, v: &Value, errors: &mut Vec<String>) {
    let Some(obj) = v.as_object() else {
        errors.push(format!("{label}: a plugin is a JSON object"));
        return;
    };
    match obj.get("format").and_then(Value::as_u64) {
        Some(FORMAT) => {}
        Some(n) => {
            errors.push(format!("{label}: format {n}, this build reads format {FORMAT}"));
            return;
        }
        None => {
            errors.push(format!("{label}: \"format\": {FORMAT} is missing"));
            return;
        }
    }
    let mut bad = |what: String| errors.push(format!("{label}: {what}"));
    for (key, value) in obj {
        match key.as_str() {
            "format" | "name" | "description" | "$schema" => {}
            "imports" => {
                for (entry, names) in value.as_object().into_iter().flatten() {
                    let Some(list) = names.as_array().filter(|l| l.iter().all(Value::is_string)) else {
                        bad(format!("imports.{entry}: a list of global names"));
                        continue;
                    };
                    if !entry.starts_with('@') {
                        bad(format!("imports.{entry}: an entry is `@resource/file.lua`"));
                        continue;
                    }
                    out.imports.entry(entry.to_lowercase()).or_default().extend(list.iter().filter_map(Value::as_str).map(str::to_string));
                }
            }
            "itemCalls" => {
                for (path, spec) in value.as_object().into_iter().flatten() {
                    let parsed = match spec {
                        Value::Object(o) => o.get("arg").and_then(arg).map(|a| (a, o.get("list").and_then(Value::as_bool).unwrap_or(false))),
                        other => arg(other).map(|a| (a, false)),
                    };
                    match parsed {
                        Some(p) => {
                            out.item_calls.insert(path.clone(), p);
                        }
                        None => bad(format!("itemCalls.{path}: an argument index (0 = first) or {{ \"arg\": n, \"list\": true }}")),
                    }
                }
            }
            "inventories" => {
                for (resource, exports) in value.as_object().into_iter().flatten() {
                    let table = out.inventories.entry(resource.to_lowercase()).or_default();
                    for (name, spec) in exports.as_object().into_iter().flatten() {
                        let Some(o) = spec.as_object() else {
                            bad(format!("inventories.{resource}.{name}: {{ \"server\": n, \"client\": n, \"list\": true }}"));
                            continue;
                        };
                        let e = ItemExport {
                            server: o.get("server").and_then(arg),
                            client: o.get("client").and_then(arg),
                            list: o.get("list").and_then(Value::as_bool).unwrap_or(false),
                        };
                        if e.server.is_none() && e.client.is_none() {
                            bad(format!("inventories.{resource}.{name}: needs \"server\" or \"client\""));
                            continue;
                        }
                        table.insert(name.clone(), e);
                    }
                }
            }
            "itemLists" => {
                for (resource, lists) in value.as_object().into_iter().flatten() {
                    let shape = "{ \"file\": \"x.json\", \"json\": \"key.path\" } or { \"file\": \"x.lua\", \"table\": \"Name\" }";
                    let Some(lists) = lists.as_array() else {
                        bad(format!("itemLists.{resource}: a list of {shape}"));
                        continue;
                    };
                    for l in lists {
                        let file = l.get("file").and_then(Value::as_str).map(|f| f.replace('\\', "/"));
                        let lower = file.as_deref().unwrap_or_default().to_ascii_lowercase();
                        let source = match (l.get("json"), l.get("table")) {
                            (None, None) if lower.ends_with(".json") => Some(ListSource::Json(String::new())),
                            (Some(Value::String(p)), None) if lower.ends_with(".json") => Some(ListSource::Json(p.clone())),
                            (None, None) if lower.ends_with(".lua") => Some(ListSource::Lua(None)),
                            (None, Some(Value::String(t))) if lower.ends_with(".lua") => Some(ListSource::Lua(Some(t.clone()))),
                            _ => None,
                        };
                        match (file, source) {
                            (Some(file), Some(source)) => out.item_lists.entry(resource.to_lowercase()).or_default().push(ItemList { file, source }),
                            _ => bad(format!("itemLists.{resource}: {shape}")),
                        }
                    }
                }
            }
            "itemMethods" => {
                for (name, spec) in value.as_object().into_iter().flatten() {
                    let on = spec.get("on").and_then(Value::as_str).unwrap_or("local");
                    let field = match on.strip_prefix("local") {
                        Some("") => None,
                        Some(f) if f.starts_with('.') && f.len() > 1 => Some(f[1..].to_string()),
                        _ => {
                            bad(format!("itemMethods.{name}: \"on\" is \"local\" or \"local.<field>\""));
                            continue;
                        }
                    };
                    let Some(arg) = spec.get("arg").and_then(arg) else {
                        bad(format!("itemMethods.{name}: needs \"arg\""));
                        continue;
                    };
                    let list = spec.get("list").and_then(Value::as_bool).unwrap_or(false);
                    out.item_methods.entry(name.clone()).or_default().push(ItemMethod { field, arg, list });
                }
            }
            "assetCalls" | "assetMethods" => {
                for (name, spec) in value.as_object().into_iter().flatten() {
                    let Some(roles) = asset_roles(spec) else {
                        bad(format!("{key}.{name}: a list of [argument, \"model\" | \"dict\" | \"clip\" | \"weapon\" | \"component\" | \"ammo\" | \"pickup\"]"));
                        continue;
                    };
                    let table = if key == "assetCalls" { &mut out.asset_calls } else { &mut out.asset_methods };
                    table.insert(name.clone(), roles);
                }
            }
            "yieldCalls" => match value.as_array() {
                Some(list) => out.yield_calls.extend(list.iter().filter_map(Value::as_str).map(str::to_string)),
                None => bad("yieldCalls: a list of call paths".to_string()),
            },
            "netHandlers" => {
                for (path, spec) in value.as_object().into_iter().flatten() {
                    let sender_first = spec.get("senderFirst").and_then(Value::as_bool).unwrap_or(false);
                    out.net_handlers.insert(path.clone(), NetHandler { sender_first });
                }
            }
            "netArgSinks" => match value.as_array() {
                Some(list) => out.net_arg_sinks.extend(list.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase)),
                None => bad("netArgSinks: a list of method names".to_string()),
            },
            other => bad(format!("unknown key `{other}`")),
        }
    }
}

/// Helpers for the plugins' tests.
#[cfg(test)]
pub(crate) mod test_util {
    use std::path::Path;

    pub(crate) fn write(dir: &Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_plugins_read_cleanly() {
        let (p, errors) = Plugins::with_user(&[]);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(p.data.imports["@ox_lib/init.lua"].contains("lib"));
        assert_eq!(p.data.item_calls["QBCore.Functions.HasItem"], (0, true));
        assert_eq!(p.data.inventories["ox_inventory"]["Search"], ItemExport { server: Some(2), client: Some(1), list: true });
        assert!(p.data.net_arg_sinks.contains("additem"));
        let names: Vec<_> = crate::plugins::ALL.iter().map(|p| p.name()).collect();
        assert_eq!(names.len(), names.iter().collect::<HashSet<_>>().len(), "{names:?}");
    }

    #[test]
    fn broken_plugins_are_reported() {
        let user = [
            ("a".to_string(), r#"{ "format": 2 }"#.to_string()),
            ("b".to_string(), r#"{ "format": 1, "imports": { "x.lua": ["X"] }, "itemCalls": { "f": "one" }, "extra": 1 }"#.to_string()),
            ("c".to_string(), "{".to_string()),
        ];
        let (_, errors) = Plugins::with_user(&user);
        assert_eq!(errors.len(), 5, "{errors:?}");
    }
}
