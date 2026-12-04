//! The `qb-inventory` plugin: qb-inventory exports that take an item name.

use crate::plugin::Plugin;

pub(crate) struct QbInventory;

impl Plugin for QbInventory {
    fn name(&self) -> &'static str {
        "qb-inventory"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }
}
