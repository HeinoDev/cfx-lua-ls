//! The `common-setters` plugin: server money, item, weapon, job and permission
//! setters many frameworks share (`fivem/unchecked-net-arg` sinks, matched by
//! method name in any case).

use crate::plugin::Plugin;

pub(crate) struct CommonSetters;

impl Plugin for CommonSetters {
    fn name(&self) -> &'static str {
        "common-setters"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }
}
