//! The `ox_inventory` plugin: ox_inventory exports that take an item name.

mod items;

use crate::plugin::{FileFacts, Plugin};
use crate::workspace::Workspace;
use crate::workspace::items::ItemLists;

pub(crate) struct OxInventory;

impl Plugin for OxInventory {
    fn name(&self) -> &'static str {
        "ox_inventory"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }

    fn file_facts(&self, text: &str, root: &cfx_lua_syntax::SyntaxNode, out: &mut Vec<Box<dyn FileFacts>>) {
        if let Some(f) = items::Facts::read(text, root) {
            out.push(Box::new(f));
        }
    }

    fn item_lists<'a>(&self, ws: &'a Workspace, out: &mut ItemLists<'a>) {
        items::item_lists(ws, out);
    }
}
