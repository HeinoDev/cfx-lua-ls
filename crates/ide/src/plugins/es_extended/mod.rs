//! The `es_extended` (ESX) plugin: its imports, locale and usable items.

use crate::lint::Severity;
use crate::plugin::{Plugin, Rule};
use crate::plugin::TranslationCall;
use crate::workspace::query::FileCx;
use crate::workspace::Workspace;
use std::any::Any;
use std::collections::HashSet;
use crate::workspace::locale::{LangKeys, lacking_message};

mod locale;

pub(crate) struct EsExtended;

impl Plugin for EsExtended {
    fn name(&self) -> &'static str {
        "es_extended"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn item_methods(&self) -> &'static [&'static str] {
        &["addInventoryItem", "removeInventoryItem", "getInventoryItem", "canCarryItem", "hasItem"]
    }

    fn file_facts(&self, text: &str, root: &cfx_lua_syntax::SyntaxNode, out: &mut Vec<Box<dyn crate::plugin::FileFacts>>) {
        if let Some(f) = locale::Facts::read(text, root) {
            out.push(Box::new(f));
        }
    }

    fn rules(&self) -> &'static [Rule] {
        RULES
    }

    /// `_U('key')`, `_('key')`, `Translate('key')`, `TranslateCap('key')`.
    fn translation(&self, ws: &Workspace, call: &TranslationCall<'_>, state: &mut Option<Box<dyn Any>>) -> Option<Option<(&'static str, String)>> {
        if call.method_call || !matches!(call.name, "_U" | "_" | "Translate" | "TranslateCap") {
            return None;
        }
        let tables = state.get_or_insert_with(|| Box::new(locale::locale_keys(ws, call.res)));
        let Some(Some((keys, by_lang))) = tables.downcast_ref::<Option<(HashSet<String>, LangKeys)>>() else { return Some(None) };
        let key = call.key;
        Some(if keys.contains(key) {
            lacking_message(by_lang, key, "esx/incomplete-locale", &format!("`Translation [<lang>][{key}] does not exist`"))
        } else {
            Some(("esx/missing-locale", format!("No locale file of the resource has `{key}`: ESX shows `Translation [<lang>][{key}] does not exist`.")))
        })
    }

    /// `esx/shared-object-event`: ESX Legacy (1.12.4, 1.13.4) still answers
    /// the event from shared/main.lua, next to the export; 1.12.4 prints a
    /// warning on every use.
    fn file_lints(&self, f: &FileCx<'_>, push: &mut dyn FnMut(&'static str, crate::TextRange, String)) {
        for n in crate::plugin::trigger_event_calls(f, "esx:getSharedObject") {
            f.q.reset_budget();
            let exported = f.q.exports_raw("es_extended").is_some_and(|raw| raw.1.iter().any(|m| m.name == "getSharedObject"));
            if exported {
                push(
                    "esx/shared-object-event",
                    n.text_range(),
                    "ESX Legacy imports ESX with `exports.es_extended:getSharedObject()` or `@es_extended/imports.lua` in the manifest; the `esx:getSharedObject` event is kept for old scripts (1.12 prints a warning on every use).".to_string(),
                );
            }
        }
    }
}

const RULES: &[Rule] = &[
    Rule { code: "esx/missing-locale", severity: Some(Severity::Warning), doc: "`_U('key')` / `TranslateCap('key')` with a key none of the resource's ESX locale tables has: ESX shows `Translation [<lang>][key] does not exist`." },
    Rule { code: "esx/incomplete-locale", severity: Some(Severity::Hint), doc: "`_U('key')` with a key one ESX locale of the resource has and another lacks: with that language ESX shows `Translation [<lang>][key] does not exist`. Only keys the code asks for count." },
    Rule { code: "esx/shared-object-event", severity: Some(Severity::Information), doc: "`TriggerEvent('esx:getSharedObject', cb)` where the workspace's `es_extended` exports `getSharedObject`: ESX Legacy imports ESX with the export or `@es_extended/imports.lua`; the event is kept for old scripts and 1.12 prints a warning on every use." },
];
