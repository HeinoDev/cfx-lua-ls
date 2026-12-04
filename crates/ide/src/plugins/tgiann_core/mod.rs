//! The `tgiann-core` plugin: tgiann-core item calls.

use crate::plugin::{Plugin, TranslationCall};
use crate::workspace::Workspace;
use crate::workspace::locale::lacking_message;
use locale::OwnLang;
use std::any::Any;

mod locale;

pub(crate) struct TgiannCore;

impl Plugin for TgiannCore {
    fn name(&self) -> &'static str {
        "tgiann-core"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn file_facts(&self, text: &str, root: &cfx_lua_syntax::SyntaxNode, out: &mut Vec<Box<dyn crate::plugin::FileFacts>>) {
        if let Some(f) = locale::Facts::read(text, root) {
            out.push(Box::new(f));
        }
    }

    /// The resource's own `t('key')` (or a wrapper of it) over its
    /// `<config>.langs.<lang>` tables.
    fn translation(&self, ws: &Workspace, call: &TranslationCall<'_>, state: &mut Option<Box<dyn Any>>) -> Option<Option<(&'static str, String)>> {
        if call.method_call {
            return None;
        }
        let own = state.get_or_insert_with(|| Box::new(locale::own_lang(ws, call.res)));
        let own = own.downcast_ref::<Option<OwnLang>>()?.as_ref().filter(|own| own.takes_key(call.name, call.side))?;
        let key = call.key;
        Some(if own.keys.contains(key) {
            lacking_message(&own.by_lang, key, "fivem/incomplete-translation", &format!("`[{key}] Missing translation`"))
        } else {
            Some(("fivem/missing-translation", format!("No language table of the resource (`<config>.langs.<lang>`) has `{key}`.")))
        })
    }
}
