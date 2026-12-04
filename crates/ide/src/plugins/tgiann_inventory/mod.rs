//! The `tgiann-inventory` plugin: tgiann-inventory exports that take an item name.

mod items;

use crate::plugin::{FileFacts, Plugin};
use crate::workspace::Workspace;
use crate::workspace::items::{Item, ItemLists};

pub(crate) struct TgiannInventory;

impl Plugin for TgiannInventory {
    fn name(&self) -> &'static str {
        "tgiann-inventory"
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

    fn item_files(&self, resource: &str) -> &'static [&'static str] {
        if resource.eq_ignore_ascii_case("tgiann-inventory") { items::FILES } else { &[] }
    }

    fn read_item_file(&self, text: &str) -> Option<Vec<Item>> {
        items::json_items(text)
    }
}
