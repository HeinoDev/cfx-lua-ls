//! Completion and hover for model, dict and clip names in native arguments
//! (`Lua.cfx.gameAssets`): the game's own names and the workspace's stream files.

use super::{Document, Server, convert};
use cfx_lua_assets::AssetType;
use cfx_lua_assets::game::game;
use cfx_lua_ide::assets::{AssetAt, AssetRole};

/// At most this many completion items; the client asks again as the user types.
const MAX: usize = 300;

/// Whether the stream file is FiveM Asset Escrow (reads its first 4 bytes).
fn encrypted(path: &std::path::Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"FXAP"
}

impl Server<'_> {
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
            AssetRole::Clip => lsp_types::CompletionItemKind::VALUE,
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
                let lock = if encrypted(&path) { " (encrypted)" } else { "" };
                lines.push(format!("- stream file of `{resource}`: `{file}`{lock}"));
            }
        };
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
            lines.push("- not in GTA V's list nor in a stream folder of the workspace".into());
        }
        Some(format!("{title} `{name}`\n\n{}", lines.join("\n")))
    }
}
