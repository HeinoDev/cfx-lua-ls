//! The `qbx_core` (Qbox) plugin: its core modules.

use crate::plugin::Plugin;

pub(crate) struct QbxCore;

impl Plugin for QbxCore {
    fn name(&self) -> &'static str {
        "qbx_core"
    }

    fn data(&self) -> &'static str {
        include_str!("plugin.json")
    }
}
