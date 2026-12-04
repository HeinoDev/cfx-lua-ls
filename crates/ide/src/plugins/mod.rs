//! The built-in plugins: one module per library, framework, core or inventory.
//! The core (everything outside this folder) knows FiveM and Lua only.

use crate::plugin::Plugin;

mod ox_lib;
mod ai_lib;
mod oxmysql;
mod es_extended;
mod qb_core;
mod qbx_core;
mod tgiann_core;
mod ox_inventory;
mod tgiann_inventory;
mod qb_inventory;
mod common_setters;

/// Every built-in plugin.
pub(crate) static ALL: &[&dyn Plugin] = &[
    &ox_lib::OxLib,
    &ai_lib::AiLib,
    &oxmysql::Oxmysql,
    &es_extended::EsExtended,
    &qb_core::QbCore,
    &qbx_core::QbxCore,
    &tgiann_core::TgiannCore,
    &ox_inventory::OxInventory,
    &tgiann_inventory::TgiannInventory,
    &qb_inventory::QbInventory,
    &common_setters::CommonSetters,
];
