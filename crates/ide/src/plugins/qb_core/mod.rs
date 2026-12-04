//! The `qb-core` plugin: its locale and item calls.

mod lint;
mod items;
mod locale;

use crate::lint::{Linter, Severity};
use crate::plugin::{Plugin, Rule};
use crate::plugin::TranslationCall;
use crate::workspace::query::FileCx;
use crate::workspace::Workspace;
use std::any::Any;
use std::collections::HashSet;

pub(crate) struct QbCore;

impl Plugin for QbCore {
    fn name(&self) -> &'static str {
        "qb-core"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn item_methods(&self) -> &'static [&'static str] {
        &["AddItem", "RemoveItem", "GetItemByName", "HasItem"]
    }

    fn file_facts(&self, text: &str, root: &cfx_lua_syntax::SyntaxNode, out: &mut Vec<Box<dyn crate::plugin::FileFacts>>) {
        if let Some(f) = locale::Facts::read(text, root) {
            out.push(Box::new(f));
        }
    }

    fn item_facts(&self, text: &str, root: &cfx_lua_syntax::SyntaxNode, out: &mut Vec<Box<dyn crate::plugin::FileFacts>>) {
        if let Some(f) = items::Facts::read(text, root) {
            out.push(Box::new(f));
        }
    }

    fn item_lists<'a>(&self, ws: &'a crate::workspace::Workspace, out: &mut crate::workspace::items::ItemLists<'a>) {
        items::item_lists(ws, out);
    }

    fn rules(&self) -> &'static [Rule] {
        RULES
    }

    fn lint_node(&self, l: &mut Linter<'_>, n: &cfx_lua_syntax::SyntaxNode) {
        lint::node(l, n);
    }

    /// `Lang:t('key')`.
    fn translation(&self, ws: &Workspace, call: &TranslationCall<'_>, state: &mut Option<Box<dyn Any>>) -> Option<Option<(&'static str, String)>> {
        if !(call.method_call && call.method == Some("t") && call.name == "Lang") {
            return None;
        }
        let keys = state.get_or_insert_with(|| Box::new(locale::locale_keys(ws, call.res)));
        let Some(Some(keys)) = keys.downcast_ref::<Option<HashSet<String>>>() else { return Some(None) };
        let key = call.key;
        Some((!keys.contains(key)).then(|| {
            ("qb/missing-locale", format!("No `Locale:new` phrases of the resource have `{key}`: `Lang:t` prints a warning and returns the key itself."))
        }))
    }

    /// `qb/core-object-event`: `TriggerEvent('QBCore:GetObject', cb)` where
    /// nothing answers (qbx_core has no handler, qb-core has one).
    fn file_lints(&self, f: &FileCx<'_>, push: &mut dyn FnMut(&'static str, crate::TextRange, String)) {
        for n in crate::plugin::trigger_event_calls(f, "QBCore:GetObject") {
            f.q.reset_budget();
            let known = f.q.exports_raw("qb-core").is_some_and(|raw| raw.3);
            let handled = f.ws.handles_event("QBCore:GetObject") || f.overlay.events_handled.iter().any(|(e, _)| e == "QBCore:GetObject");
            if known && !handled {
                let provider = f.ws.provider_name("qb-core").unwrap_or_else(|| "qb-core".into());
                push(
                    "qb/core-object-event",
                    n.text_range(),
                    format!("No resource handles `QBCore:GetObject` (`qb-core` is `{provider}` here), so the callback never runs: use `exports['qb-core']:GetCoreObject()`."),
                );
            }
        }
    }
}

const RULES: &[Rule] = &[
    Rule { code: "qb/missing-locale", severity: Some(Severity::Warning), doc: "`Lang:t('key')` with a key none of the resource's `Locale:new` phrases has: qb-core prints a warning and returns the key itself." },
    Rule { code: "qb/unchecked-player", severity: Some(Severity::Information), doc: "A QBCore / Qbox player from `Functions.GetPlayer`, `GetPlayerByCitizenId` or the qbx_core exports, used before a nil check: both return `nil` for a player who is not loaded or has left." },
    Rule { code: "qb/core-object-event", severity: Some(Severity::Warning), doc: "`TriggerEvent('QBCore:GetObject', cb)` where the workspace's `qb-core` (qbx_core on Qbox) is fully known and no file handles the event: the callback never runs." },
];
