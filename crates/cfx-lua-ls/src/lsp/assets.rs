//! Completion and hover for model, dict and clip names in native arguments
//! (`Lua.cfx.gameAssets`): the game's own names and the workspace's stream files.

use super::{Document, Server, convert};
use cfx_lua_assets::AssetType;
use cfx_lua_assets::game::{WeaponKind, game};
use cfx_lua_ide::assets::{AssetAt, AssetRole, FormatCode, RefKind};
use cfx_lua_ide::items::ItemAt;
use cfx_lua_ide::lint::Severity;

/// At most this many completion items; the client asks again as the user types.
const MAX: usize = 300;

impl Server<'_> {
    /// GTA V's model and animation names apply to the file: on in the
    /// settings and not a RedM resource.
    pub(super) fn game_assets(&self, uri: &lsp_types::Uri) -> bool {
        self.diagnostics.lint.game_assets
            && super::format::file_path(uri).is_none_or(|p| self.ws.info(&p).game != cfx_lua_ide::library::Game::Rdr3)
    }

    pub(super) fn asset_completion(&self, doc: &Document, a: &AssetAt, offset: cfx_lua_ide::TextSize) -> lsp_types::CompletionResponse {
        if let AssetRole::Ref(kind) = a.role {
            return self.reference_completion(doc, a, kind, offset);
        }
        let typed = doc.text[usize::from(a.content.start())..usize::from(offset)].to_ascii_lowercase();
        let matches = |n: &str| n.contains(&typed);
        // (name, detail), workspace names first.
        let mut items: Vec<(String, String)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        match a.role {
            AssetRole::Model | AssetRole::Dict => {
                let dicts = a.role == AssetRole::Dict;
                let mut stream: Vec<(&str, usize)> = self.ws.stream_names(dicts).into_iter().filter(|(n, _)| matches(n)).collect();
                stream.sort();
                for (n, count) in stream {
                    seen.insert(n.to_string());
                    items.push((n.to_string(), if count == 1 { "stream file".into() } else { format!("{count} stream files") }));
                }
                let g = game();
                if dicts {
                    for d in g.dicts().filter(|d| matches(d.name) && !seen.contains(d.name)) {
                        items.push((d.name.to_string(), format!("GTA V, {} clips", d.clips().count())));
                    }
                } else {
                    for m in g.models().filter(|m| matches(m) && !seen.contains(*m)) {
                        items.push((m.to_string(), "GTA V".into()));
                    }
                }
            }
            AssetRole::Weapon(kind) => {
                let g = game();
                let own = self.ws.weapon_names();
                let mut own: Vec<&String> = own
                    .iter()
                    .filter(|n| WeaponKind::of(n) == Some(kind) && matches(&n.to_ascii_lowercase()))
                    .collect();
                own.sort();
                for n in own {
                    if g.weapon(n).is_none() {
                        items.push((n.clone(), "weapon meta of the workspace".into()));
                    }
                }
                for w in g.weapons().filter(|w| WeaponKind::of(w) == Some(kind) && matches(&w.to_ascii_lowercase())) {
                    items.push((w.to_string(), g.weapon_label(w).unwrap_or("GTA V").to_string()));
                }
            }
            AssetRole::Ref(_) => {}
            AssetRole::Clip => {
                if let Some(list) = a.dict.as_deref().and_then(|d| cfx_lua_ide::assets::dict_clips(&self.ws, d)) {
                    for (n, secs) in list.clips.iter().filter(|(n, _)| matches(n)) {
                        items.push((n.clone(), secs.map_or_else(String::new, |s| format!("{s:.2} s"))));
                    }
                }
            }
        }
        // Names that start with what was typed first, then the rest.
        items.sort_by_key(|(n, _)| !n.starts_with(&typed));
        let incomplete = items.len() > MAX;
        let range = convert::range(&doc.index, a.content, self.encoding);
        let kind = match a.role {
            AssetRole::Model => lsp_types::CompletionItemKind::FILE,
            AssetRole::Dict => lsp_types::CompletionItemKind::FOLDER,
            AssetRole::Clip | AssetRole::Weapon(_) | AssetRole::Ref(_) => lsp_types::CompletionItemKind::VALUE,
        };
        let items = items
            .into_iter()
            .take(MAX)
            .enumerate()
            .map(|(i, (n, detail))| lsp_types::CompletionItem {
                label: n.clone(),
                kind: Some(kind),
                detail: Some(detail),
                filter_text: Some(n.clone()),
                sort_text: Some(format!("{i:05}")),
                text_edit: Some(lsp_types::CompletionTextEdit::Edit(lsp_types::TextEdit { range, new_text: n })),
                ..Default::default()
            })
            .collect();
        lsp_types::CompletionResponse::List(lsp_types::CompletionList { is_incomplete: incomplete, items })
    }

    /// Markdown for the name under the cursor: where it comes from.
    pub(super) fn asset_hover(&self, a: &AssetAt) -> Option<String> {
        let name = &a.name;
        if name.is_empty() {
            return None;
        }
        let g = game();
        let mut lines = Vec::new();
        let stream_lines = |want_dicts: bool, lines: &mut Vec<String>| {
            for (path, resource, ty) in self.ws.stream_files(name) {
                if (ty == AssetType::Ycd) != want_dicts {
                    continue;
                }
                let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                let about = if cfx_lua_ide::assets::is_encrypted(&path) {
                    " (encrypted)".to_string()
                } else if let Some(d) = cfx_lua_ide::assets::stream_drawable(&path, ty) {
                    format!(": {}", cfx_lua_ide::assets::drawable_summary(&d))
                } else {
                    String::new()
                };
                lines.push(format!("- stream file of `{resource}`: `{file}`{about}"));
            }
        };
        if let AssetRole::Weapon(kind) = a.role {
            return self.weapon_hover(a, kind);
        }
        if let AssetRole::Ref(kind) = a.role {
            return self.reference_hover(a, kind);
        }
        if let Some(hash) = a.hash {
            // A number: the names with that hash.
            let names = cfx_lua_ide::assets::models_by_hash(&self.ws, hash);
            if names.is_empty() {
                return g
                    .has_model_hash(hash)
                    .then(|| format!("model hash `{hash:#010x}`\n\n- GTA V model (its name is not known)"));
            }
            for n in &names {
                lines.push(format!("- `{n}`"));
            }
            return Some(format!("model hash `{hash:#010x}`\n\n{}", lines.join("\n")));
        }
        let title = match a.role {
            AssetRole::Model => {
                if g.has_model(name) {
                    lines.push("- GTA V model".into());
                }
                stream_lines(false, &mut lines);
                "model"
            }
            AssetRole::Dict => {
                if let Some(d) = g.dict(name) {
                    lines.push(format!("- GTA V, {} clips", d.clips().count()));
                }
                stream_lines(true, &mut lines);
                if let Some(list) = cfx_lua_ide::assets::dict_clips(&self.ws, name).filter(|l| l.stream) {
                    lines.push(format!("- the stream files hold {} clips", list.clips.len()));
                }
                "animation dictionary"
            }
            AssetRole::Weapon(_) | AssetRole::Ref(_) => return None,
            AssetRole::Clip => {
                let dict = a.dict.as_deref()?;
                let list = cfx_lua_ide::assets::dict_clips(&self.ws, dict)?;
                let from = if list.stream { "the stream file" } else { "GTA V" };
                match list.seconds(name) {
                    Some(Some(secs)) => lines.push(format!("- `{dict}` ({from}), {secs:.2} s")),
                    Some(None) => lines.push(format!("- `{dict}` ({from})")),
                    None if list.complete => lines.push(format!("- `{dict}` ({from}) has no clip with this name")),
                    None => return None,
                }
                "animation clip"
            }
        };
        if lines.is_empty() {
            // A plain string in a `model = '...'` field may name something else.
            if !a.checked {
                return None;
            }
            lines.push("- not in GTA V's list nor in a stream folder of the workspace".into());
        }
        Some(format!("{title} `{name}`\n\n{}", lines.join("\n")))
    }

    /// Markdown for a game reference: what the id or name stands for, with the
    /// docs' picture where the page has one.
    fn reference_hover(&self, a: &AssetAt, kind: RefKind) -> Option<String> {
        let g = game();
        let docs =
            format!("[FiveM docs: {}](https://docs.fivem.net/docs/game-references/{}/)", kind.noun(), kind.page());
        let image = |folder: &str, file: &str| format!("![{file}](https://docs.fivem.net/{folder}/{file})");
        let name = a.name.as_str();
        let section = match (kind, a.dict.as_deref()) {
            (RefKind::Key, Some(mapper)) => format!("keys:{}", mapper.to_ascii_uppercase()),
            (RefKind::Key, None) => return None,
            _ => kind.section().to_string(),
        };
        let row = match kind {
            RefKind::RadioIndex => g
                .references(&section)
                .iter()
                .find(|(_, v)| v.rsplit('\t').next() == Some(name))
                .map(|(k, v)| format!("{k}\t{v}")),
            RefKind::Zone => g.reference(&section, name).map(str::to_string),
            _ => g.reference(&section, &name.to_ascii_uppercase()).map(str::to_string),
        };
        let Some(row) = row else {
            if kind == RefKind::Control {
                return Some(format!("control `{name}`\n\n- no control has this index\n- {docs}"));
            }
            // The name is the file's own text: only a plain one goes into markdown.
            let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            return (a.checked && plain).then(|| format!("{} `{name}`\n\n- not in the FiveM docs' list\n- {docs}", kind.noun()));
        };
        let cols: Vec<&str> = row.split('\t').collect();
        let col = |i: usize| cols.get(i).copied().filter(|c| !c.is_empty());
        let mut lines: Vec<String> = Vec::new();
        match kind {
            RefKind::Control => {
                lines.push(format!("- `{}`", col(0)?));
                if let Some(k) = col(1) {
                    lines.push(format!("- keyboard and mouse: {k}"));
                }
                if let Some(p) = col(2) {
                    lines.push(format!("- pad: {p}"));
                }
            }
            RefKind::BlipSprite | RefKind::Marker | RefKind::VehicleColour => {
                lines.push(format!("- {}", col(0)?));
                let folder = match kind {
                    RefKind::BlipSprite => "blips",
                    RefKind::Marker => "markers",
                    _ => "vehicle-colors",
                };
                if let Some(file) = col(1) {
                    lines.push(String::new());
                    lines.push(image(folder, file));
                    lines.push(String::new());
                }
            }
            RefKind::Checkpoint => {
                if let Some(file) = col(1) {
                    lines.push(image("checkpoints", file));
                    lines.push(String::new());
                }
            }
            RefKind::BlipColour => lines.push(format!("- {} (`{}`)", col(0)?, col(1).unwrap_or_default())),
            RefKind::HudColour => lines.push(format!("- `{}`: {}", col(0)?, col(2).unwrap_or_default())),
            RefKind::GamerTag | RefKind::Zone | RefKind::Key => lines.push(format!("- {}", col(0)?)),
            RefKind::ProfileSetting => lines.push(format!("- {}: {}", col(0).unwrap_or_default(), col(1)?)),
            RefKind::RadioStation => lines.push(format!("- {} (index {})", col(0)?, col(1).unwrap_or_default())),
            RefKind::RadioIndex => lines.push(format!("- `{}`: {}", col(0)?, col(1).unwrap_or_default())),
            RefKind::KeyMapper => {}
            RefKind::DataFile => {
                if let Some(t) = col(0) {
                    lines.push(format!("- file: {t}"));
                }
                if let Some(r) = col(1) {
                    lines.push(format!("- root element: `{r}`"));
                }
            }
        }
        lines.push(format!("- {docs}"));
        Some(format!("{} `{name}`\n\n{}", kind.noun(), lines.join("\n")))
    }

    /// The ids or names of a game reference: an id is inserted as its number,
    /// shown and filtered by its name too.
    fn reference_completion(
        &self,
        doc: &Document,
        a: &AssetAt,
        kind: RefKind,
        offset: cfx_lua_ide::TextSize,
    ) -> lsp_types::CompletionResponse {
        let g = game();
        let typed = doc.text[usize::from(a.content.start())..usize::from(offset)].to_ascii_lowercase();
        let section = match (kind, a.dict.as_deref()) {
            (RefKind::Key, Some(mapper)) => format!("keys:{}", mapper.to_ascii_uppercase()),
            _ => kind.section().to_string(),
        };
        // (label, detail, inserted text)
        let mut items: Vec<(String, String, String)> = Vec::new();
        for (key, value) in g.references(&section) {
            let first = value.split('\t').next().unwrap_or_default();
            let item = match kind {
                RefKind::RadioIndex => {
                    let index = value.rsplit('\t').next().unwrap_or_default().to_string();
                    (key.to_string(), first.to_string(), index)
                }
                k if k.numeric() => {
                    let label = if first.is_empty() { key.to_string() } else { first.to_string() };
                    (label, key.to_string(), key.to_string())
                }
                RefKind::KeyMapper => (key.to_ascii_lowercase(), String::new(), key.to_ascii_lowercase()),
                _ => (key.to_string(), first.to_string(), key.to_string()),
            };
            let hay = format!("{} {} {}", item.2, item.0, item.1).to_ascii_lowercase();
            if hay.contains(&typed) {
                items.push(item);
            }
        }
        if kind.numeric() {
            items.sort_by_key(|(_, _, n)| n.parse::<u32>().unwrap_or(u32::MAX));
        }
        let incomplete = items.len() > MAX;
        let range = convert::range(&doc.index, a.content, self.encoding);
        let items = items
            .into_iter()
            .take(MAX)
            .enumerate()
            .map(|(i, (label, detail, insert))| lsp_types::CompletionItem {
                filter_text: Some(format!("{insert} {label}")),
                label,
                kind: Some(lsp_types::CompletionItemKind::ENUM_MEMBER),
                detail: Some(detail),
                sort_text: Some(format!("{i:05}")),
                text_edit: Some(lsp_types::CompletionTextEdit::Edit(lsp_types::TextEdit { range, new_text: insert })),
                ..Default::default()
            })
            .collect();
        lsp_types::CompletionResponse::List(lsp_types::CompletionList { is_incomplete: incomplete, items })
    }

    /// A HUD colour by name or index: (index, name, `rgba(...)`).
    fn hud_colour(by_name: Option<&str>, by_index: Option<&str>) -> Option<(&'static str, &'static str, &'static str)> {
        let rows = game().references("hud-colors");
        let (index, row) = match (by_name, by_index) {
            (_, Some(i)) => rows.iter().find(|(k, _)| *k == i)?,
            (Some(n), None) => rows.iter().find(|(_, v)| v.split('\t').next() == Some(n))?,
            _ => return None,
        };
        let mut cols = row.split('\t');
        let name = cols.next()?;
        Some((index, name, cols.nth(1).unwrap_or_default()))
    }

    /// Markdown for a `~...~` text formatting code.
    pub(super) fn format_hover(&self, f: &FormatCode) -> Option<String> {
        let g = game();
        let code = f.code.as_str();
        let colour = |(i, n, rgba): (&str, &str, &str)| format!("HUD colour `{n}` ({i}): {rgba}");
        let body = if code.starts_with("INPUT_") && !code.starts_with("INPUTGROUP_") {
            let (index, row) = g.references("controls").iter().find(|(_, v)| v.split('\t').next() == Some(code))?;
            let cols: Vec<&str> = row.split('\t').collect();
            let key = cols.get(1).copied().unwrap_or("-");
            let pad = cols.get(2).copied().unwrap_or("-");
            format!("the key of control {index}: keyboard and mouse {key}, pad {pad}")
        } else if code.starts_with("INPUTGROUP_") {
            "the keys of an input group".to_string()
        } else if let Some(rest) = code.strip_prefix("HC_") {
            let hud = if rest.bytes().all(|b| b.is_ascii_digit()) {
                Self::hud_colour(None, Some(rest))
            } else {
                Self::hud_colour(Some(&format!("HUD_COLOUR_{rest}")), None)
            };
            colour(hud?)
        } else if code.starts_with("HUD_COLOUR_") {
            colour(Self::hud_colour(Some(code), None)?)
        } else if let Some(name) = g.reference("text-colors", code) {
            match Self::hud_colour(Some(name), None) {
                Some(hud) => colour(hud),
                None => format!("HUD colour `{name}`"),
            }
        } else if code.starts_with("BLIP_") {
            "the icon of a blip".to_string()
        } else {
            let numbered = |prefix: &str| {
                code.strip_prefix(prefix).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            };
            match code {
                "n" => "a line break".to_string(),
                "nrt" => "a line break without the space above".to_string(),
                "s" => "back to the colour of the context".to_string(),
                "h" | "bold" => "bold on or off".to_string(),
                "italic" => "italic on or off".to_string(),
                "ws" | "wanted_star" => "a wanted star".to_string(),
                "a" => "a text component (`AddTextComponentSubstring...`)".to_string(),
                "1" => "a number component (`AddTextComponentInteger`)".to_string(),
                "z" => "at the start of a subtitle: hidden when subtitles are off".to_string(),
                "EX_R*" => "the Rockstar logo".to_string(),
                _ if numbered("a_") => "a text component, by its position".to_string(),
                _ if numbered("1_") => "a number component, by its position".to_string(),
                _ => return None,
            }
        };
        let docs = "[FiveM docs: text formatting](https://docs.fivem.net/docs/game-references/text-formatting/)";
        Some(format!("formatting code `~{code}~`\n\n- {body}\n- {docs}"))
    }

    /// Control and HUD colour names after a `~` in a string.
    pub(super) fn format_completion(
        &self,
        doc: &Document,
        f: &FormatCode,
        offset: cfx_lua_ide::TextSize,
    ) -> Option<lsp_types::CompletionResponse> {
        let typed = doc.text[usize::from(f.content.start())..usize::from(offset)].to_ascii_uppercase();
        if typed.is_empty() {
            return None;
        }
        let g = game();
        let mut items: Vec<(&str, String)> = Vec::new();
        for (index, row) in g.references("controls") {
            let mut cols = row.split('\t');
            let name = cols.next().unwrap_or_default();
            if name.contains(&typed) {
                items.push((name, format!("{index}: {}", cols.next().unwrap_or_default())));
            }
        }
        for (index, row) in g.references("hud-colors") {
            let name = row.split('\t').next().unwrap_or_default();
            if name.contains(&typed) {
                items.push((name, format!("HUD colour {index}")));
            }
        }
        if items.is_empty() {
            return None;
        }
        items.sort_by_key(|(n, _)| !n.starts_with(&typed));
        let end = if f.closed { f.content.end() } else { offset };
        let range = convert::range(&doc.index, cfx_lua_ide::TextRange::new(f.content.start(), end), self.encoding);
        let incomplete = items.len() > MAX;
        let items = items
            .into_iter()
            .take(MAX)
            .enumerate()
            .map(|(i, (name, detail))| lsp_types::CompletionItem {
                label: name.to_string(),
                kind: Some(lsp_types::CompletionItemKind::ENUM_MEMBER),
                detail: Some(detail),
                filter_text: Some(name.to_string()),
                sort_text: Some(format!("{i:05}")),
                text_edit: Some(lsp_types::CompletionTextEdit::Edit(lsp_types::TextEdit {
                    range,
                    new_text: if f.closed { name.to_string() } else { format!("{name}~") },
                })),
                ..Default::default()
            })
            .collect();
        Some(lsp_types::CompletionResponse::List(lsp_types::CompletionList { is_incomplete: incomplete, items }))
    }

    /// A weapon, component, ammo or pickup name or hash: its label and hash.
    fn weapon_hover(&self, a: &AssetAt, kind: WeaponKind) -> Option<String> {
        let g = game();
        let noun = kind.noun();
        let hash_line = |h: u32| format!("- hash `{}` (`{h:#010x}`)", h as i32);
        if let Some(hash) = a.hash {
            let own = self.ws.weapon_names();
            let name = g
                .weapon_by_hash(hash)
                .map(str::to_string)
                .or_else(|| own.iter().find(|n| cfx_lua_assets::game::joaat(n) == hash).cloned())?;
            let label = g.weapon_label(&name).map(|l| format!(" ({l})")).unwrap_or_default();
            return Some(format!("{noun} hash `{}`\n\n- `{name}`{label}", a.name));
        }
        let name = &a.name;
        let mut lines = Vec::new();
        if let Some(game_name) = g.weapon(name) {
            match g.weapon_label(game_name) {
                Some(label) => lines.push(format!("- GTA V: {label}")),
                None => lines.push("- GTA V".to_string()),
            }
        } else if self.ws.weapon_names().contains(&name.to_ascii_uppercase()) {
            lines.push("- weapon meta of the workspace".to_string());
        } else if a.checked {
            lines.push("- not in GTA V's weapon files nor in a weapon meta of the workspace".to_string());
        } else {
            return None;
        }
        lines.push(hash_line(cfx_lua_assets::game::joaat(name)));
        if matches!(kind, WeaponKind::Weapon | WeaponKind::Component) && g.weapon(name).is_some() {
            lines.push(
                "- [FiveM docs: weapon models](https://docs.fivem.net/docs/game-references/weapon-models/)".to_string(),
            );
        }
        Some(format!("{noun} `{name}`\n\n{}", lines.join("\n")))
    }

    /// The item name of an inventory call under the cursor.
    pub(super) fn item_at(
        &self,
        doc: &Document,
        path: Option<&std::path::Path>,
        offset: cfx_lua_ide::TextSize,
    ) -> Option<ItemAt> {
        let path = path?;
        let side = self.ws.info(path).side;
        cfx_lua_ide::items::item_at(&self.ws, path, doc.parse.as_ref()?, doc.names()?, &doc.text, side, offset)
    }

    /// Markdown for an item name: its label and weight and the list it is in.
    pub(super) fn item_hover(&self, it: &ItemAt) -> Option<String> {
        let index = self.ws.item_index()?;
        let name = &it.name;
        let Some((item, from)) = index.items.get(&name.to_lowercase()) else {
            return Some(format!("item `{name}`\n\n- in no item list of the workspace"));
        };
        let mut lines = Vec::new();
        if let Some(label) = &item.label {
            lines.push(format!("- {label}"));
        }
        if let Some(w) = item.weight {
            lines.push(format!("- weight {w}"));
        }
        lines.push(format!("- `{from}`"));
        Some(format!("item `{name}`\n\n{}", lines.join("\n")))
    }

    /// The workspace's items whose name holds what was typed.
    pub(super) fn item_completion(
        &self,
        doc: &Document,
        it: &ItemAt,
        offset: cfx_lua_ide::TextSize,
    ) -> Option<lsp_types::CompletionResponse> {
        let index = self.ws.item_index()?;
        let typed = doc.text[usize::from(it.content.start())..usize::from(offset)].to_lowercase();
        let mut items: Vec<(&str, Option<&str>)> = index
            .items
            .iter()
            .filter(|(k, _)| k.contains(&typed))
            .map(|(_, (item, _))| (item.name.as_str(), item.label.as_deref()))
            .collect();
        items.sort_by(|a, b| {
            (!a.0.to_lowercase().starts_with(&typed), a.0).cmp(&(!b.0.to_lowercase().starts_with(&typed), b.0))
        });
        let incomplete = items.len() > MAX;
        let range = convert::range(&doc.index, it.content, self.encoding);
        let items = items
            .into_iter()
            .take(MAX)
            .enumerate()
            .map(|(i, (n, label))| lsp_types::CompletionItem {
                label: n.to_string(),
                kind: Some(lsp_types::CompletionItemKind::VALUE),
                detail: label.map(str::to_string),
                filter_text: Some(n.to_string()),
                sort_text: Some(format!("{i:05}")),
                text_edit: Some(lsp_types::CompletionTextEdit::Edit(lsp_types::TextEdit {
                    range,
                    new_text: n.to_string(),
                })),
                ..Default::default()
            })
            .collect();
        Some(lsp_types::CompletionResponse::List(lsp_types::CompletionList { is_incomplete: incomplete, items }))
    }

    /// Runs the stream audit, publishes its findings on the stream files (the
    /// Problems panel) in place of the last run's, and answers with a summary.
    pub(super) fn stream_audit(&mut self) -> Result<serde_json::Value, super::Error> {
        use lsp_types::notification::{Notification as _, PublishDiagnostics};
        let report = cfx_lua_ide::stream_audit::audit(&self.ws);
        let mut by_file: std::collections::BTreeMap<String, (lsp_types::Uri, Vec<lsp_types::Diagnostic>)> = Default::default();
        for f in &report.findings {
            let Some(uri) = super::format::file_uri(&f.path) else { continue };
            let severity = match f.severity {
                Severity::Error => lsp_types::DiagnosticSeverity::ERROR,
                Severity::Warning => lsp_types::DiagnosticSeverity::WARNING,
                Severity::Information => lsp_types::DiagnosticSeverity::INFORMATION,
                Severity::Hint => lsp_types::DiagnosticSeverity::HINT,
            };
            by_file.entry(uri.as_str().to_string()).or_insert_with(|| (uri, Vec::new())).1.push(lsp_types::Diagnostic {
                severity: Some(severity),
                code: Some(lsp_types::NumberOrString::String(f.code.into())),
                source: Some(super::LINT_SOURCE.into()),
                message: f.message.clone(),
                ..Default::default()
            });
        }
        let now: Vec<lsp_types::Uri> = by_file.values().map(|(u, _)| u.clone()).collect();
        let cleared: Vec<lsp_types::Uri> = self.audited.iter().filter(|u| !now.contains(u)).cloned().collect();
        let empty = cleared.into_iter().map(|u| (u, Vec::new()));
        for (uri, diagnostics) in by_file.into_values().chain(empty) {
            let params = lsp_types::PublishDiagnosticsParams { uri, diagnostics, version: None };
            self.connection.sender.send(lsp_server::Message::Notification(lsp_server::Notification::new(PublishDiagnostics::METHOD.into(), params)))?;
        }
        self.audited = now;
        let count = |s: Severity| report.findings.iter().filter(|f| f.severity == s).count();
        Ok(serde_json::json!({
            "files": report.files,
            "encrypted": report.encrypted,
            "errors": count(Severity::Error),
            "warnings": count(Severity::Warning),
            "information": count(Severity::Information),
        }))
    }
}
