//! Weapon, component, ammo and pickup names the workspace's resources define:
//! the `<Name>` items of the `.meta` files their manifests list as weapon data
//! files (`WEAPONINFO_FILE`, `WEAPONCOMPONENTSINFO_FILE`, ...). Read on first
//! use, only when a name is in neither GTA V nor the cache.

use super::Workspace;
use cfx_lua_assets::game::WeaponKind;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

/// `data_file` types whose files define weapons, components, ammo or pickups.
fn is_weapon_type(ty: &str) -> bool {
    let t = ty.to_ascii_uppercase();
    ["WEAPON", "PICKUP", "AMMO", "LOADOUT"].iter().any(|w| t.contains(w))
}

/// The weapon-family names of a meta file's `<Name>` items, upper case.
pub(super) fn meta_names(text: &str, out: &mut HashSet<String>) {
    let mut rest = text;
    while let Some(i) = rest.find("<Name>") {
        rest = &rest[i + "<Name>".len()..];
        let Some(end) = rest.find('<') else { break };
        let name = rest[..end].trim();
        if WeaponKind::of(name).is_some() {
            out.insert(name.to_ascii_uppercase());
        }
        rest = &rest[end..];
    }
}

impl Workspace {
    /// The workspace's own weapon-family names (upper case).
    pub fn weapon_names(&self) -> Arc<HashSet<String>> {
        self.weapon_names
            .get_or_init(|| {
                let mut out = HashSet::new();
                for (_, root, data_files) in self.resource_data_files() {
                    let metas: Vec<&str> = data_files
                        .iter()
                        .filter(|(ty, _)| is_weapon_type(ty))
                        .map(|(_, p)| p.trim_start_matches("./"))
                        .collect();
                    if metas.is_empty() {
                        continue;
                    }
                    for rel in
                        super::resource_files(root).iter().filter(|f| metas.iter().any(|m| crate::manifest::glob(m, f)))
                    {
                        if let Ok(text) = std::fs::read_to_string(root.join(rel)) {
                            meta_names(&text, &mut out);
                        }
                    }
                }
                Arc::new(out)
            })
            .clone()
    }

    /// A `.meta` file created, changed or deleted: `true` when it is in a
    /// resource (its weapon names are read again on next use).
    pub fn update_meta(&mut self, path: &Path) -> bool {
        if self.resource_of(path).is_none() {
            return false;
        }
        self.weapon_names = Default::default();
        true
    }
}
