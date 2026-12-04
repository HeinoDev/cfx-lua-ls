//! The game's own model, animation and weapon names (GTA V Legacy and
//! Enhanced), made by `tools/gen_game_names.ps1` and inflated on first use, and
//! the labels and ids of the FiveM docs' game references
//! (`tools/gen_game_refs.py`).

use std::sync::OnceLock;

static MODELS: &[u8] = include_bytes!("../data/models.deflate");
static ARCHETYPES: &[u8] = include_bytes!("../data/archetypes.deflate");
static ANIMS: &[u8] = include_bytes!("../data/anims.deflate");
static WEAPONS: &[u8] = include_bytes!("../data/weapons.deflate");
static REFS: &str = include_str!("../data/refs.txt");

/// What a weapon-family name is, by its prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeaponKind {
    /// `WEAPON_`, `VEHICLE_WEAPON_`, `GADGET_`
    Weapon,
    /// `COMPONENT_`
    Component,
    /// `AMMO_`
    Ammo,
    /// `PICKUP_`
    Pickup,
}

impl WeaponKind {
    /// The kind a name's prefix gives (any case).
    pub fn of(name: &str) -> Option<WeaponKind> {
        let starts = |p: &str| name.len() > p.len() && name.as_bytes()[..p.len()].eq_ignore_ascii_case(p.as_bytes());
        if starts("WEAPON_") || starts("VEHICLE_WEAPON_") || starts("GADGET_") {
            Some(WeaponKind::Weapon)
        } else if starts("COMPONENT_") {
            Some(WeaponKind::Component)
        } else if starts("AMMO_") {
            Some(WeaponKind::Ammo)
        } else if starts("PICKUP_") {
            Some(WeaponKind::Pickup)
        } else {
            None
        }
    }

    pub fn noun(self) -> &'static str {
        match self {
            WeaponKind::Weapon => "weapon",
            WeaponKind::Component => "weapon component",
            WeaponKind::Ammo => "ammo type",
            WeaponKind::Pickup => "pickup",
        }
    }
}

/// GTA's name hash (Jenkins one-at-a-time over the lower-case bytes), what
/// `joaat` / `GetHashKey` return as an unsigned number.
pub fn joaat(name: &str) -> u32 {
    let mut h: u32 = 0;
    for b in name.bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Sorted lines of one inflated list, kept as one string.
struct Lines {
    text: Box<str>,
    spans: Vec<(u32, u32)>,
}

impl Lines {
    fn inflate(data: &[u8]) -> Lines {
        let bytes = miniz_oxide::inflate::decompress_to_vec(data).unwrap_or_default();
        let text: Box<str> = String::from_utf8(bytes).unwrap_or_default().into_boxed_str();
        let mut spans = Vec::new();
        let mut start = 0;
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                if i > start {
                    spans.push((start as u32, i as u32));
                }
                start = i + 1;
            }
        }
        Lines { text, spans }
    }

    fn line(&self, i: usize) -> &str {
        let (s, e) = self.spans[i];
        &self.text[s as usize..e as usize]
    }

    fn iter(&self) -> impl Iterator<Item = &str> {
        (0..self.spans.len()).map(|i| self.line(i))
    }

    /// The line whose key (the text before the first tab) is `key`.
    fn find(&self, key: &str) -> Option<&str> {
        let i = self
            .spans
            .binary_search_by(|&(s, e)| self.text[s as usize..e as usize].split('\t').next().unwrap_or_default().cmp(key))
            .ok()?;
        Some(self.line(i))
    }
}

pub struct Game {
    models: Lines,
    archetypes: Vec<u32>,
    anims: Lines,
    /// Upper case, sorted.
    weapons: Lines,
    /// (hash, line of `weapons`), sorted.
    weapon_hashes: Vec<(u32, u32)>,
    /// `[section]` of refs.txt with its (key, value) rows sorted by key.
    refs: Vec<(&'static str, Vec<(&'static str, &'static str)>)>,
}

/// One animation dictionary of the game.
#[derive(Clone, Copy)]
pub struct Dict<'a> {
    pub name: &'a str,
    line: &'a str,
}

impl<'a> Dict<'a> {
    /// Each clip with its length in seconds.
    pub fn clips(&self) -> impl Iterator<Item = (&'a str, f32)> + use<'a> {
        self.line.split('\t').skip(1).filter_map(|c| {
            let (name, secs) = c.rsplit_once(':')?;
            (name != "*").then(|| (name, secs.parse().unwrap_or(0.0)))
        })
    }

    /// Every clip of the dict has a name in the list (some are kept by hash
    /// only, marked `*` by the generator): only then can a name be missing.
    pub fn complete(&self) -> bool {
        !self.line.split('\t').skip(1).any(|c| c.starts_with("*:"))
    }

    /// The length of a clip in seconds, when the dict has it.
    pub fn clip(&self, name: &str) -> Option<f32> {
        let name = name.to_ascii_lowercase();
        self.clips().find(|(n, _)| *n == name).map(|(_, s)| s)
    }
}

/// The embedded lists, inflated on first call.
pub fn game() -> &'static Game {
    static GAME: OnceLock<Game> = OnceLock::new();
    GAME.get_or_init(|| {
        let archetypes = Lines::inflate(ARCHETYPES);
        let mut hashes: Vec<u32> = archetypes.iter().filter_map(|h| u32::from_str_radix(h, 16).ok()).collect();
        hashes.sort_unstable();
        let weapons = Lines::inflate(WEAPONS);
        let mut weapon_hashes: Vec<(u32, u32)> =
            weapons.iter().enumerate().map(|(i, w)| (joaat(w), i as u32)).collect();
        weapon_hashes.sort_unstable();
        Game {
            models: Lines::inflate(MODELS),
            archetypes: hashes,
            anims: Lines::inflate(ANIMS),
            weapons,
            weapon_hashes,
            refs: parse_refs(REFS),
        }
    })
}

impl Game {
    /// Model names (lower case, sorted).
    pub fn models(&self) -> impl Iterator<Item = &str> {
        self.models.iter()
    }

    /// The game has a model with this name: a model file of that name, or an
    /// archetype with its hash (most archetype names are known by hash only).
    pub fn has_model(&self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        self.models.find(&lower).is_some() || self.has_model_hash(joaat(&lower))
    }

    pub fn has_model_hash(&self, hash: u32) -> bool {
        self.archetypes.binary_search(&hash).is_ok()
    }

    /// Animation dictionaries (sorted by name).
    pub fn dicts(&self) -> impl Iterator<Item = Dict<'_>> {
        self.anims.iter().map(|line| Dict { name: line.split('\t').next().unwrap_or_default(), line })
    }

    pub fn dict(&self, name: &str) -> Option<Dict<'_>> {
        let line = self.anims.find(&name.to_ascii_lowercase())?;
        Some(Dict { name: line.split('\t').next().unwrap_or_default(), line })
    }
}

/// `[section]` lines and tab-separated rows; `#` lines are comments.
fn parse_refs(text: &'static str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let mut out: Vec<(&'static str, Vec<(&'static str, &'static str)>)> = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push((name, Vec::new()));
        } else if let Some((_, rows)) = out.last_mut() {
            rows.push(line.split_once('\t').unwrap_or((line, "")));
        }
    }
    for (_, rows) in &mut out {
        rows.sort_unstable_by_key(|r| r.0);
    }
    out
}

impl Game {
    /// Weapon, vehicle weapon, gadget, component, ammo and pickup names (upper
    /// case, sorted).
    pub fn weapons(&self) -> impl Iterator<Item = &str> {
        self.weapons.iter()
    }

    /// The game's spelling of a weapon-family name given in any case.
    pub fn weapon(&self, name: &str) -> Option<&str> {
        self.weapons.find(&name.to_ascii_uppercase())
    }

    pub fn weapon_by_hash(&self, hash: u32) -> Option<&str> {
        let i = self.weapon_hashes.binary_search_by_key(&hash, |(h, _)| *h).ok()?;
        Some(self.weapons.line(self.weapon_hashes[i].1 as usize))
    }

    /// The in-game label of a weapon or component (FiveM docs).
    pub fn weapon_label(&self, name: &str) -> Option<&'static str> {
        let section = match WeaponKind::of(name)? {
            WeaponKind::Component => "components",
            _ => "weapons",
        };
        self.reference(section, &name.to_ascii_uppercase()).filter(|v| !v.is_empty())
    }

    /// The rows of a section of the docs' references.
    pub fn references(&self, section: &str) -> &[(&'static str, &'static str)] {
        self.refs.iter().find(|(n, _)| *n == section).map_or(&[], |(_, rows)| rows.as_slice())
    }

    /// A row's value by its key.
    pub fn reference(&self, section: &str, key: &str) -> Option<&'static str> {
        let rows = self.references(section);
        rows.binary_search_by_key(&key, |r| r.0).ok().map(|i| rows[i].1)
    }
}
