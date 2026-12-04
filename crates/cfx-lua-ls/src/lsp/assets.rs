//! Completion and hover for model, dict and clip names in native arguments
//! (`Lua.cfx.gameAssets`): the game's own names and the workspace's stream files.

use super::{Document, Server, convert};
use cfx_lua_assets::AssetType;
use cfx_lua_assets::game::{WeaponKind, game};
use cfx_lua_ide::assets::{AssetAt, AssetRole};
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
            AssetRole::Clip | AssetRole::Weapon(_) => lsp_types::CompletionItemKind::VALUE,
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
            AssetRole::Weapon(_) => return None,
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
