//! The server end to end over lsp-server's in-memory connection.

use super::serve;
use lsp_server::{Connection, Message, Notification, Request, RequestId};
use serde_json::{Value, json};
use std::time::Duration;

struct Client {
    conn: Connection,
    next_id: i32,
}

impl Client {
    fn start(init_capabilities: Value) -> (Client, std::thread::JoinHandle<()>) {
        Client::start_with(json!({ "capabilities": init_capabilities }))
    }

    fn start_with(init_params: Value) -> (Client, std::thread::JoinHandle<()>) {
        let (server, client) = Connection::memory();
        let handle = std::thread::spawn(move || serve(&server).expect("server"));
        let mut c = Client { conn: client, next_id: 0 };
        let init = c.request("initialize", init_params);
        assert!(init["capabilities"]["textDocumentSync"].is_object(), "{init}");
        c.notify("initialized", json!({}));
        (c, handle)
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.try_request(method, params).expect("a successful response")
    }

    /// The result, or the error code.
    fn try_request(&mut self, method: &str, params: Value) -> Result<Value, i32> {
        self.next_id += 1;
        let id = RequestId::from(self.next_id);
        self.conn.sender.send(Message::Request(Request::new(id.clone(), method.into(), params))).unwrap();
        loop {
            match self.recv() {
                Message::Response(r) if r.id == id => return r.response_result.map_err(|e| e.code),
                _ => continue,
            }
        }
    }

    fn notify(&self, method: &str, params: Value) {
        self.conn.sender.send(Message::Notification(Notification::new(method.into(), params))).unwrap();
    }

    fn recv(&self) -> Message {
        self.conn.receiver.recv_timeout(Duration::from_secs(5)).expect("a message from the server")
    }

    /// The next `publishDiagnostics` notification's params.
    fn diagnostics(&self) -> Value {
        loop {
            if let Message::Notification(n) = self.recv()
                && n.method == "textDocument/publishDiagnostics"
            {
                return n.params;
            }
        }
    }

    fn shutdown(mut self, handle: std::thread::JoinHandle<()>) {
        self.request("shutdown", Value::Null);
        self.notify("exit", Value::Null);
        handle.join().unwrap();
    }
}

const URI: &str = "file:///c%3A/res/client.lua";

#[test]
fn open_change_close_publish_diagnostics() {
    let (mut c, handle) = Client::start(json!({}));
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": "local 😀 = 1\nlocal x = 2\n" } }),
    );
    let d = c.diagnostics();
    assert_eq!(d["version"], 1);
    let first = &d["diagnostics"][0];
    assert_eq!(first["source"], "Lua Syntax Check.");
    assert_eq!(first["severity"], 1);
    assert!(first["code"].is_string(), "{first}");

    // Replace the emoji (2 UTF-16 units) with a name: the file becomes valid.
    c.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": URI, "version": 2 },
            "contentChanges": [{ "range": { "start": { "line": 0, "character": 6 }, "end": { "line": 0, "character": 8 } }, "text": "y" }]
        }),
    );
    let d = c.diagnostics();
    assert_eq!(d["version"], 2);
    // No syntax error left; the unused locals are lint hints.
    let found = d["diagnostics"].as_array().unwrap();
    assert!(found.iter().all(|x| x["source"] == "cfx-lua-ls" && x["code"] == "unused-local"), "{d}");

    // Unknown requests get an error, not silence.
    let unknown = c.try_request("textDocument/unknownThing", json!({}));
    assert_eq!(unknown, Err(lsp_server::ErrorCode::MethodNotFound as i32));

    c.notify("textDocument/didClose", json!({ "textDocument": { "uri": URI } }));
    let d = c.diagnostics();
    assert_eq!(d["diagnostics"], json!([]));
    c.shutdown(handle);
}

#[test]
fn utf8_positions_when_the_client_offers_them() {
    let (mut c, handle) = Client::start(json!({ "general": { "positionEncodings": ["utf-8", "utf-16"] } }));
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": "x = 'ç' + \n" } }),
    );
    let d = c.diagnostics();
    // The error sits after `+` at the end of line 0: byte column 10 (ç is 2 bytes).
    assert_eq!(d["diagnostics"][0]["range"]["start"]["character"], 10, "{d}");
    c.request("shutdown", Value::Null);
    c.notify("exit", Value::Null);
    handle.join().unwrap();
}

#[test]
fn escrow_documents_get_no_diagnostics() {
    let (c, handle) = Client::start(json!({}));
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": "FXAP\u{1}\u{7f}((((" } }),
    );
    assert_eq!(c.diagnostics()["diagnostics"], json!([]));
    c.shutdown(handle);
}

#[test]
fn document_symbols_nested_with_utf16_ranges() {
    let (mut c, handle) = Client::start(json!({}));
    let text = "local function f(a)\n    local s = 'ç'\nend\nlocal function\n";
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": text } }),
    );
    c.diagnostics();
    let syms = c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": URI } }));
    let f = &syms[0];
    assert_eq!(
        (f["name"].as_str(), f["kind"].as_u64(), f["detail"].as_str()),
        (Some("f"), Some(12), Some("function (a)"))
    );
    assert_eq!(
        f["selectionRange"],
        json!({ "start": { "line": 0, "character": 15 }, "end": { "line": 0, "character": 16 } })
    );
    let local = &f["children"][1];
    assert_eq!((local["name"].as_str(), local["detail"].as_str()), (Some("s"), Some("\"ç\"")));
    // `s = 'ç'` is 7 UTF-16 units (8 bytes) from column 10.
    assert_eq!(local["range"]["end"], json!({ "line": 1, "character": 17 }));
    // A nameless function gets a space, as in LuaLS.
    assert_eq!(syms[1]["name"], " ");

    // Not opened: null, not an error.
    let other =
        c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": "file:///c%3A/other.lua" } }));
    assert_eq!(other, Value::Null);
    c.shutdown(handle);
}

#[test]
fn document_symbols_at_the_nesting_limit() {
    // Tables, `if` blocks and functions each nest one symbol per level, up to the
    // parser's limit; converting and sending them must not overflow the stack.
    let (mut c, handle) = Client::start(json!({}));
    let texts = [
        format!("local t = {}{}", "{ a = ".repeat(250), "1 }".repeat(250)),
        format!("{}{}", "if x then
".repeat(250), "end
".repeat(250)),
        format!("f({}{})", "function() g(".repeat(250), ") end".repeat(250)),
    ];
    for (version, text) in texts.into_iter().enumerate() {
        c.notify(
            "textDocument/didOpen",
            json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": version, "text": text } }),
        );
        c.diagnostics();
        let syms = c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": URI } }));
        let mut depth = 0;
        let mut node = &syms[0];
        while let Some(child) = node["children"].get(0) {
            node = child;
            depth += 1;
        }
        assert!(depth >= 90, "case {version}: depth {depth}");
    }
    c.shutdown(handle);
}

#[test]
fn escrow_documents_get_no_symbols() {
    let (mut c, handle) = Client::start(json!({}));
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": "FXAP\u{1}local x = 1" } }),
    );
    c.diagnostics();
    assert_eq!(c.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": URI } })), Value::Null);
    c.shutdown(handle);
}

#[test]
fn folding_ranges_by_line() {
    let (mut c, handle) = Client::start(json!({}));
    let text = "local function f()\r\n    x()\r\nend\r\n--[[\r\nc\r\n]]\r\n";
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": text } }),
    );
    c.diagnostics();
    let folds = c.request("textDocument/foldingRange", json!({ "textDocument": { "uri": URI } }));
    assert_eq!(
        folds,
        json!([
            { "startLine": 0, "endLine": 1, "kind": "region" },
            { "startLine": 3, "endLine": 4, "kind": "comment" },
        ])
    );
    let other = c.request("textDocument/foldingRange", json!({ "textDocument": { "uri": "file:///c%3A/other.lua" } }));
    assert_eq!(other, Value::Null);
    c.shutdown(handle);
}

#[test]
fn selection_ranges_per_position() {
    let (mut c, handle) = Client::start(json!({}));
    let text = "local s = 'çx' .. y\n";
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": text } }),
    );
    c.diagnostics();
    let res = c.request(
        "textDocument/selectionRange",
        json!({ "textDocument": { "uri": URI }, "positions": [{ "line": 0, "character": 12 }, { "line": 0, "character": 18 }] }),
    );
    let ranges = |mut s: &Value| {
        let mut out = Vec::new();
        while !s.is_null() {
            out.push((s["range"]["start"]["character"].as_u64().unwrap(), s["range"]["end"]["character"].as_u64().unwrap()));
            s = &s["parent"];
        }
        out
    };
    // UTF-16 columns: `çx` inside the quotes, the string, `'çx' .. y`, the statement, the file.
    assert_eq!(ranges(&res[0]), [(11, 13), (10, 14), (10, 19), (0, 19), (0, 0)]);
    assert_eq!(ranges(&res[1])[0], (18, 19));
    c.shutdown(handle);
}

#[test]
fn semantic_tokens_full() {
    let (server, client) = Connection::memory();
    let handle = std::thread::spawn(move || serve(&server).expect("server"));
    let mut c = Client { conn: client, next_id: 0 };
    let init = c.request("initialize", json!({ "capabilities": {} }));
    let legend = &init["capabilities"]["semanticTokensProvider"]["legend"];
    assert_eq!(legend["tokenTypes"][15], "keyword");
    assert_eq!(legend["tokenModifiers"][0], "declaration");
    c.notify("initialized", json!({}));
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": 1, "text": "local x = 1\n  return x" } }),
    );
    c.diagnostics();
    let res = c.request("textDocument/semanticTokens/full", json!({ "textDocument": { "uri": URI } }));
    // local (keyword, declaration), x (variable, declaration), 1 (number, static), return (keyword).
    assert_eq!(res["data"], json!([0, 0, 5, 15, 1, 0, 6, 1, 8, 1, 0, 4, 1, 19, 8, 1, 2, 6, 15, 0]));
    c.shutdown(handle);
}

#[test]
fn selection_in_unterminated_strings() {
    // The contents step must not drop a closing delimiter that is not there: the
    // range would end inside `ç`.
    let (mut c, handle) = Client::start(json!({}));
    for (version, text) in ["x = 'ç", "x = `ç", "x = [[ç", r"x = 'a\'"].into_iter().enumerate() {
        c.notify(
            "textDocument/didOpen",
            json!({ "textDocument": { "uri": URI, "languageId": "lua", "version": version, "text": text } }),
        );
        c.diagnostics();
        let res = c.request(
            "textDocument/selectionRange",
            json!({ "textDocument": { "uri": URI }, "positions": [{ "line": 0, "character": 5 }] }),
        );
        assert!(res[0]["range"].is_object(), "{text:?}: {res}");
    }
    c.shutdown(handle);
}

#[test]
fn definition_references_highlight_rename() {
    let (mut c, handle) = Client::start(json!({}));
    open(&c, URI, "local x = 1\nx = x + 1\nprint(x)\n");
    let pos = |line: u32, character: u32| json!({ "textDocument": { "uri": URI }, "position": { "line": line, "character": character } });
    let range = |l: u32, s: u32, e: u32| json!({ "start": { "line": l, "character": s }, "end": { "line": l, "character": e } });
    let def = c.request("textDocument/definition", pos(2, 6));
    assert_eq!(def, json!([{ "uri": URI, "range": range(0, 6, 7) }, { "uri": URI, "range": range(1, 0, 1) }]));
    let mut refs = pos(2, 6);
    refs["context"] = json!({ "includeDeclaration": false });
    let refs = c.request("textDocument/references", refs);
    assert_eq!(refs.as_array().unwrap().len(), 2, "{refs}");
    let hl = c.request("textDocument/documentHighlight", pos(0, 6));
    assert_eq!(hl[0], json!({ "range": range(0, 6, 7), "kind": 3 }));
    assert_eq!(hl.as_array().unwrap().len(), 4);
    let prep = c.request("textDocument/prepareRename", pos(1, 4));
    assert_eq!(prep, range(1, 4, 5));
    let mut rename = pos(1, 4);
    rename["newName"] = json!("count");
    let edit = c.request("textDocument/rename", rename.clone());
    assert_eq!(edit["changes"][URI].as_array().unwrap().len(), 4);
    rename["newName"] = json!("end");
    assert_eq!(c.try_request("textDocument/rename", rename), Err(lsp_server::ErrorCode::RequestFailed as i32));
    // Keywords highlight their partners.
    open(&c, URI, "if a then\nelse\nend\n");
    let hl = c.request("textDocument/documentHighlight", pos(1, 1));
    assert_eq!(hl.as_array().unwrap().len(), 4, "{hl}");
    c.shutdown(handle);
}

fn open(c: &Client, uri: &str, text: &str) {
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": uri, "languageId": "lua", "version": 1, "text": text } }));
    c.diagnostics();
}

const OPTIONS: fn() -> Value = || json!({ "tabSize": 2, "insertSpaces": true });

#[test]
fn formatting_the_whole_document() {
    let (mut c, handle) = Client::start(json!({}));
    open(&c, URI, "if a then\nb()\nend\n");
    let res = c.request("textDocument/formatting", json!({ "textDocument": { "uri": URI }, "options": OPTIONS() }));
    assert_eq!(
        res,
        json!([{ "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 3, "character": 0 } }, "newText": "if a then\n  b()\nend\n" }])
    );
    // Already formatted, escrow or broken: no edit.
    for text in ["local a = 1\n", "FXAP\u{1}local  a=1", "local  a = (\n"] {
        open(&c, URI, text);
        let res = c.request("textDocument/formatting", json!({ "textDocument": { "uri": URI }, "options": OPTIONS() }));
        assert_eq!(res, Value::Null, "{text:?}");
    }
    c.shutdown(handle);
}

#[test]
fn formatting_a_range() {
    let (mut c, handle) = Client::start(json!({}));
    open(&c, URI, "local  a=1\nlocal  b=2\nlocal  c=3");
    let range = |line: u32| json!({ "start": { "line": line, "character": 3 }, "end": { "line": line, "character": 5 } });
    let res = c.request(
        "textDocument/rangeFormatting",
        json!({ "textDocument": { "uri": URI }, "range": range(1), "options": OPTIONS() }),
    );
    assert_eq!(
        res,
        json!([{ "range": { "start": { "line": 1, "character": 0 }, "end": { "line": 2, "character": 0 } }, "newText": "local b = 2\n" }])
    );
    // The last line has no line break after it: the edit ends at the end of the text.
    let res = c.request(
        "textDocument/rangeFormatting",
        json!({ "textDocument": { "uri": URI }, "range": range(2), "options": OPTIONS() }),
    );
    assert_eq!(res[0]["range"]["end"], json!({ "line": 2, "character": 10 }), "{res}");
    c.shutdown(handle);
}

#[test]
fn format_settings_from_the_client() {
    let (mut c, handle) = Client::start(json!({}));
    open(&c, URI, "x = \"a\"\n");
    let format = |c: &mut Client| {
        c.request("textDocument/formatting", json!({ "textDocument": { "uri": URI }, "options": OPTIONS() }))
    };
    assert_eq!(format(&mut c), Value::Null);
    c.notify(
        "workspace/didChangeConfiguration",
        json!({ "settings": { "Lua": { "format": { "defaultConfig": { "quote_style": "single" } } } } }),
    );
    assert_eq!(format(&mut c)[0]["newText"], "x = 'a'\n");
    c.notify("workspace/didChangeConfiguration", json!({ "settings": { "Lua": { "format": { "enable": false } } } }));
    open(&c, URI, "x  =  1\n");
    assert_eq!(format(&mut c), Value::Null);
    c.shutdown(handle);
}

#[test]
fn editorconfig_up_to_the_workspace_folder() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-editorconfig-{}", std::process::id()));
    let res = root.join("res").join("sub");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(root.join(".editorconfig"), "[*.lua]\nquote_style = single\n").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("a.lua"));
    let workspace = to_uri(&root);
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": workspace, "name": "w" }] }));
    open(&c, &file, "x = \"a\"\n");
    let res_ = c.request("textDocument/formatting", json!({ "textDocument": { "uri": file }, "options": OPTIONS() }));
    assert_eq!(res_[0]["newText"], "x = 'a'\n", "{res_}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn hover_completion_signature_help() {
    let (mut c, handle) = Client::start(json!({}));
    open(&c, URI, "local p = GetEntityCoords(PlayerPedId())\nSetEntityCoords(p, \nlocal s = string.\n");
    let h = c.request("textDocument/hover", json!({ "textDocument": { "uri": URI }, "position": { "line": 0, "character": 14 } }));
    assert!(h["contents"]["value"].as_str().unwrap().contains("function GetEntityCoords("), "{h}");
    let list = c.request("textDocument/completion", json!({ "textDocument": { "uri": URI }, "position": { "line": 2, "character": 17 } }));
    let labels: Vec<&str> = list["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert!(labels.contains(&"format") && labels.contains(&"gsub"), "{labels:?}");
    let s = c.request("textDocument/signatureHelp", json!({ "textDocument": { "uri": URI }, "position": { "line": 1, "character": 19 } }));
    assert_eq!(s["activeParameter"], 1, "{s}");
    assert!(s["signatures"][0]["label"].as_str().unwrap().starts_with("SetEntityCoords("));
    c.shutdown(handle);
}

#[test]
fn inlay_hints_when_enabled() {
    let (mut c, handle) = Client::start(json!({ "workspace": { "inlayHint": { "refreshSupport": true } } }));
    open(&c, URI, "local c = GetEntityCoords(PlayerPedId())\nSetEntityCoords(1, 2.0, 3.0, 4.0)\n");
    let all = json!({ "textDocument": { "uri": URI }, "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 2, "character": 0 } } });
    assert_eq!(c.request("textDocument/inlayHint", all.clone()), json!([]));
    c.notify("workspace/didChangeConfiguration", json!({ "settings": { "Lua": { "hint": { "enable": true } } } }));
    // Turning hints on asks the client to fetch them again.
    loop {
        if let Message::Request(r) = c.recv() {
            assert_eq!(r.method, "workspace/inlayHint/refresh");
            break;
        }
    }
    let h = c.request("textDocument/inlayHint", all.clone());
    let labels: Vec<&str> = h.as_array().unwrap().iter().map(|x| x["label"].as_str().unwrap()).collect();
    assert_eq!(labels, [": vector3", "entity:", "entity:", "xPos:", "yPos:", "zPos:"], "{h}");
    assert_eq!(h[0]["position"], json!({ "line": 0, "character": 7 }), "{h}");
    c.notify("workspace/didChangeConfiguration", json!({ "settings": { "Lua": { "hint": { "enable": true, "paramName": "Disable" } } } }));
    let h = c.request("textDocument/inlayHint", all);
    assert_eq!(h.as_array().unwrap().len(), 1, "{h}");
    c.shutdown(handle);
}

#[test]
fn lint_over_resources_with_quick_fixes() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-lint-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(
        res.join("fxmanifest.lua"),
        "shared_script '@ox_lib/init.lua'\nshared_script 'config.lua'\nclient_script 'client.lua'\nserver_script 'server.lua'\n",
    )
    .unwrap();
    std::fs::write(res.join("config.lua"), "Config = {}\n").unwrap();
    std::fs::write(res.join("server.lua"), "ServerOnly = 1\n").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"diagnostics.globals\": [\"Known\"] }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "print(Config, Known, ServerOnly, lib)\nlocal ped = PlayerPedId()\nprint(ped)\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let d = c.diagnostics();
    let codes: Vec<(String, u64)> = d["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["code"].as_str().unwrap().to_string(), x["range"]["start"]["character"].as_u64().unwrap()))
        .collect();
    // `Config` is shared, `Known` is configured, `lib` comes from ox_lib; `ServerOnly` is
    // on the other side.
    assert_eq!(codes, [("undefined-global".to_string(), 21), ("ox/cache-ped".to_string(), 12)], "{d}");
    let actions = c.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": file }, "range": { "start": { "line": 1, "character": 14 }, "end": { "line": 1, "character": 14 } }, "context": { "diagnostics": [] } }),
    );
    assert_eq!(actions[0]["title"], "Use cache.ped", "{actions}");
    assert_eq!(actions[0]["edit"]["changes"][&file][0]["newText"], "cache.ped");
    assert_eq!(actions[1]["title"], "Disable ox/cache-ped for this line");
    assert_eq!(actions[1]["edit"]["changes"][&file][0]["newText"], "---@diagnostic disable-next-line: ox/cache-ped\n");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn event_names_across_resources() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-events-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\nserver_script 'server.lua'\n").unwrap();
    std::fs::write(res.join("server.lua"), "RegisterNetEvent('app:buy', function() end)\nRegisterNetEvent('app:sell', function() end)\n").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "TriggerServerEvent('app:b')\nTriggerServerEvent('app:sell')\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let items = c.request("textDocument/completion", json!({ "textDocument": { "uri": file }, "position": { "line": 0, "character": 25 } }));
    let items = items["items"].as_array().unwrap();
    assert_eq!(items[0]["label"], "app:buy", "{items:?}");
    assert!(items.iter().all(|i| i["label"] != "app:sell"), "{items:?}");
    // The edit replaces the whole string's content.
    assert_eq!(items[0]["textEdit"]["range"]["start"]["character"], 20);
    assert_eq!(items[0]["textEdit"]["range"]["end"]["character"], 25);
    let def = c.request("textDocument/definition", json!({ "textDocument": { "uri": file }, "position": { "line": 1, "character": 24 } }));
    let def = def.as_array().unwrap();
    assert_eq!(def.len(), 1, "{def:?}");
    assert!(def[0]["uri"].as_str().unwrap().ends_with("app/server.lua"), "{def:?}");
    assert_eq!(def[0]["range"]["start"]["line"], 1);
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

/// ai-lib's callbacks: names without the `aicore:cb:` prefix inside
/// `aiLib.triggerServerCallback('`, and the jump to `aiLib.onClientCallback`.
#[test]
fn ai_lib_callback_names() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-aicb-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\nserver_script 'server.lua'\n").unwrap();
    std::fs::write(res.join("server.lua"), "RegisterNetEvent('app:ev', function() end)\naiLib.onClientCallback('app:shop', function(src) end)\n").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "aiLib.triggerServerCallback('app:')\nTriggerServerEvent('app:')\nlocal r = aiLib.triggerServerCallback('app:shop', {})\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let labels = |line: u32, character: u32, c: &mut Client| -> Vec<String> {
        let items = c.request("textDocument/completion", json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }));
        items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(labels(0, 33, &mut c), ["app:shop"]);
    assert_eq!(labels(1, 24, &mut c), ["app:ev"]);
    let def = c.request("textDocument/definition", json!({ "textDocument": { "uri": file }, "position": { "line": 2, "character": 42 } }));
    let def = def.as_array().unwrap();
    assert_eq!(def.len(), 1, "{def:?}");
    assert!(def[0]["uri"].as_str().unwrap().ends_with("app/server.lua"), "{def:?}");
    assert_eq!(def[0]["range"]["start"]["line"], 1);
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

/// A TypeScript resource seen from Lua: its export completes with the
/// parameters and jumps into the `.ts` file, and its callback name completes
/// and jumps there too.
#[test]
fn typescript_exports_and_callbacks() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-ts-{}", std::process::id()));
    let core = root.join("core");
    std::fs::create_dir_all(core.join("resource/server")).unwrap();
    std::fs::write(core.join("fxmanifest.lua"), "server_script 'dist/server.js'
").unwrap();
    std::fs::write(core.join("tsconfig.json"), "{}").unwrap();
    let ts = "// money
registerExport(
  \"AddMoney\",
  (src: number, amount: number) => true,
);
onClientCallback(\"app:shop\", (source) => 1);
";
    std::fs::write(core.join("resource/server/money.ts"), ts).unwrap();
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'
server_script 'server.lua'
").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let server = to_uri(&res.join("server.lua"));
    let text = "exports.core:AddMoney(1, 2)
exports.core:
";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": server, "languageId": "lua", "version": 1, "text": text } }));
    let items = c.request("textDocument/completion", json!({ "textDocument": { "uri": server }, "position": { "line": 1, "character": 13 } }));
    let labels: Vec<&str> = items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert!(labels.contains(&"AddMoney") && labels.contains(&"addMoney"), "{labels:?}");
    let def = c.request("textDocument/definition", json!({ "textDocument": { "uri": server }, "position": { "line": 0, "character": 15 } }));
    let def = def.as_array().cloned().unwrap_or_else(|| vec![def.clone()]);
    assert!(def.iter().any(|d| d["uri"].as_str().unwrap().ends_with("resource/server/money.ts") && d["range"]["start"]["line"] == 2), "{def:?}");
    let client = to_uri(&res.join("client.lua"));
    let text = "aiLib.triggerServerCallback('app:')
local r = aiLib.triggerServerCallback('app:shop', {})
";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": client, "languageId": "lua", "version": 1, "text": text } }));
    let items = c.request("textDocument/completion", json!({ "textDocument": { "uri": client }, "position": { "line": 0, "character": 33 } }));
    let labels: Vec<&str> = items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["app:shop"]);
    let def = c.request("textDocument/definition", json!({ "textDocument": { "uri": client }, "position": { "line": 1, "character": 42 } }));
    let def = def.as_array().unwrap();
    assert!(def.iter().any(|d| d["uri"].as_str().unwrap().ends_with("money.ts") && d["range"]["start"]["line"] == 5), "{def:?}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn class_fields_and_names_across_files() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-typed-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "shared_script 'config.lua'\nclient_script 'client.lua'\n").unwrap();
    std::fs::write(res.join("config.lua"), "---@class AppConfig\n---@field speed number\nConfig = {}\n").unwrap();
    // On disk the client is empty: the open document's text is what counts.
    std::fs::write(res.join("client.lua"), "").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let config = to_uri(&res.join("config.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "---@type AppConfig\nlocal cfg = Config\nprint(cfg.speed)\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let _ = c.diagnostics();
    let at = |line: u32, character: u32| json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } });
    let mut refs = at(2, 11);
    refs["context"] = json!({ "includeDeclaration": true });
    let refs = c.request("textDocument/references", refs);
    let uris: Vec<&str> = refs.as_array().unwrap().iter().map(|l| l["uri"].as_str().unwrap()).collect();
    assert_eq!(uris.len(), 2, "{refs}");
    assert!(uris.contains(&config.as_str()) && uris.contains(&file.as_str()), "{refs}");
    let prep = c.request("textDocument/prepareRename", at(2, 11));
    assert_eq!(prep["start"]["character"], 10, "{prep}");
    let mut rename = at(2, 11);
    rename["newName"] = json!("pace");
    let edit = c.request("textDocument/rename", rename);
    assert_eq!(edit["changes"][&file][0]["range"]["start"]["character"], 10, "{edit}");
    assert_eq!(edit["changes"][&config][0]["range"]["start"]["line"], 1, "{edit}");
    // The class name, from its use in a doc comment.
    let mut rename = at(0, 12);
    rename["newName"] = json!("ClientConfig");
    let edit = c.request("textDocument/rename", rename);
    assert_eq!(edit["changes"][&config][0]["newText"], "ClientConfig", "{edit}");
    assert_eq!(edit["changes"][&file][0]["range"]["start"]["character"], 9, "{edit}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn table_returned_by_an_export_through_an_alias() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-expalias-{}", std::process::id()));
    let core = root.join("core");
    let app = root.join("app");
    std::fs::create_dir_all(&core).unwrap();
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(core.join("fxmanifest.lua"), "shared_script 'import.lua'\nclient_script 'client.lua'\nserver_script 'server.lua'\n").unwrap();
    std::fs::write(core.join("import.lua"), "Core = {}\nlocal function getCore()\n    return next(Core) and Core or nil\nend\nexports('getCore', getCore)\n").unwrap();
    std::fs::write(core.join("client.lua"), "---@param msg string\nCore.notif = function(msg) print(msg) end\n").unwrap();
    std::fs::write(core.join("server.lua"), "---@param src number\n---@param msg string\nCore.notif = function(src, msg) print(src, msg) end\n").unwrap();
    std::fs::write(app.join("fxmanifest.lua"), "dependency 'core'\nshared_script 'config.lua'\nclient_script 'client.lua'\nserver_script 'server.lua'\n").unwrap();
    std::fs::write(app.join("config.lua"), "CoreExports = exports['core']\n").unwrap();
    std::fs::write(app.join("client.lua"), "").unwrap();
    std::fs::write(app.join("server.lua"), "").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "Core = CoreExports:getCore()\nCore.notif('a')\nCore.\n";
    for (file, want) in [("client.lua", "msg: string"), ("server.lua", "src: number")] {
        let uri = to_uri(&app.join(file));
        c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": uri, "languageId": "lua", "version": 1, "text": text } }));
        let _ = c.diagnostics();
        let at = |line: u32, character: u32| json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": character } });
        // The hover shows the side's own function.
        let hover = c.request("textDocument/hover", at(1, 6));
        assert!(hover["contents"]["value"].as_str().unwrap_or("").contains(want), "{file}: {hover}");
        let list = c.request("textDocument/completion", at(2, 5));
        let items = list.get("items").unwrap_or(&list);
        assert!(items.as_array().unwrap().iter().any(|i| i["label"] == "notif"), "{file}: {list}");
    }
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn class_of_another_file_checks_tables_and_follows_its_edits() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-extcls-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(res.join("shared")).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "shared_script 'shared/type.lua'\nclient_script 'client.lua'\n").unwrap();
    let types = "---@class Opts\n---@field id integer\n---@field name string\n";
    std::fs::write(res.join("shared/type.lua"), types).unwrap();
    std::fs::write(res.join("client.lua"), "").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let types_uri = to_uri(&res.join("shared/type.lua"));
    let (c, handle) = Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let codes_of = |c: &Client, uri: &str| -> Vec<String> {
        loop {
            let d = c.diagnostics();
            if d["uri"] == uri {
                return d["diagnostics"].as_array().unwrap().iter().map(|x| x["code"].as_str().unwrap().to_string()).collect();
            }
        }
    };
    let text = "---@type Opts\nlocal o = { id = 1 }\nprint(o)\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    assert_eq!(codes_of(&c, &file), ["missing-fields"]);
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": types_uri, "languageId": "lua", "version": 1, "text": types } }));
    // `name` becomes optional in the other file: the client is checked again.
    c.notify(
        "textDocument/didChange",
        json!({ "textDocument": { "uri": types_uri, "version": 2 }, "contentChanges": [{ "text": "---@class Opts\n---@field id integer\n---@field name? string\n" }] }),
    );
    assert!(codes_of(&c, &file).is_empty());
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn overload_of_another_file_checks_calls_and_follows_its_edits() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-extcall-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_scripts { 'contract.lua', 'client.lua' }
").unwrap();
    let contract = "---@overload fun(action: 'open', id: integer)
---@param action 'close'
---@param id any
function Send(action, id) end
";
    std::fs::write(res.join("contract.lua"), contract).unwrap();
    std::fs::write(res.join("client.lua"), "").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let contract_uri = to_uri(&res.join("contract.lua"));
    let (c, handle) = Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let codes_of = |c: &Client, uri: &str| -> Vec<String> {
        loop {
            let d = c.diagnostics();
            if d["uri"] == uri {
                return d["diagnostics"].as_array().unwrap().iter().map(|x| x["code"].as_str().unwrap().to_string()).collect();
            }
        }
    };
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": "Send('open', 'x')
" } }));
    assert_eq!(codes_of(&c, &file), ["param-type-mismatch"]);
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": contract_uri, "languageId": "lua", "version": 1, "text": contract } }));
    // The overload takes a string id now: the client is checked again.
    c.notify(
        "textDocument/didChange",
        json!({ "textDocument": { "uri": contract_uri, "version": 2 }, "contentChanges": [{ "text": contract.replace("id: integer", "id: string") }] }),
    );
    assert!(codes_of(&c, &file).is_empty());
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn style_and_spell_checks_from_client_settings() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-style-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&root.join("client.lua"));
    let (mut c, handle) = Client::start_with(json!({
        "capabilities": {},
        "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }],
        "initializationOptions": { "spellAddWord": true },
    }));
    let any = json!({ "spell-check": "Any", "name-style-check": "Any", "codestyle-check": "Any" });
    c.notify("workspace/didChangeConfiguration", json!({ "settings": { "Lua": { "diagnostics": { "neededFileStatus": any } } } }));
    let text = "local playerNmae=1\nprint(playerNmae, \"abc\")\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let codes = |d: &Value| -> Vec<(String, String)> {
        d["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| (x["code"].as_str().unwrap().to_string(), x["message"].as_str().unwrap().to_string()))
            .collect()
    };
    let d = codes(&c.diagnostics());
    for code in ["name-style-check", "spell-check", "codestyle-check"] {
        assert!(d.iter().any(|(c, _)| c == code), "{code}: {d:?}");
    }
    assert!(!d.iter().any(|(_, m)| m.contains("should be")), "{d:?}");
    let actions = c.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": file }, "range": { "start": { "line": 0, "character": 13 }, "end": { "line": 0, "character": 13 } }, "context": { "diagnostics": [] } }),
    );
    let titles: Vec<&str> = actions.as_array().unwrap().iter().map(|a| a["title"].as_str().unwrap()).collect();
    assert!(titles.contains(&"Add 'Nmae' to workspace dict"), "{titles:?}");
    assert!(titles.contains(&"Name"), "{titles:?}");
    // codestyle-check follows an `.editorconfig` written after the file opened.
    std::fs::write(root.join(".editorconfig"), "root = true\n\n[*.lua]\nquote_style = single\n").unwrap();
    c.notify(
        "workspace/didChangeWatchedFiles",
        json!({ "changes": [{ "uri": to_uri(&root.join(".editorconfig")), "type": 1 }] }),
    );
    let d = codes(&c.diagnostics());
    assert!(d.iter().any(|(c, m)| c == "codestyle-check" && m.starts_with("\" should be '")), "{d:?}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn spell_add_word_only_for_clients_that_run_it() {
    let (mut c, handle) = Client::start(json!({}));
    c.notify(
        "workspace/didChangeConfiguration",
        json!({ "settings": { "Lua": { "diagnostics": { "neededFileStatus": { "spell-check": "Any" } } } } }),
    );
    open(&c, URI, "local playerNmae = 1\nprint(playerNmae)\n");
    let actions = c.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": URI }, "range": { "start": { "line": 0, "character": 13 }, "end": { "line": 0, "character": 13 } }, "context": { "diagnostics": [] } }),
    );
    let titles: Vec<&str> = actions.as_array().unwrap().iter().map(|a| a["title"].as_str().unwrap()).collect();
    assert!(titles.contains(&"Name") && !titles.iter().any(|t| t.starts_with("Add '")), "{titles:?}");
    c.shutdown(handle);
}

/// `Lua.workspace.library`: a resource outside the workspace gives hover and
/// completion; a workspace resource of the same name wins over its library copy.
#[test]
fn workspace_library_resources() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-library-{}", std::process::id()));
    let (ws, lib) = (root.join("ws"), root.join("lib"));
    for (dir, body) in [
        (ws.join("app"), None),
        (lib.join("mylib"), Some("---@param amount integer\nfunction mylib.pay(amount) end\n")),
        (lib.join("other"), Some("---@param label string\nfunction other.tag(label) end\n")),
        (ws.join("other"), Some("---@param id number\nfunction other.tag(id) end\n")),
    ] {
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(body) = body {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            std::fs::write(dir.join("fxmanifest.lua"), "shared_script 'init.lua'\n").unwrap();
            std::fs::write(dir.join("init.lua"), format!("{name} = {{}}\n{body}")).unwrap();
        }
    }
    std::fs::write(ws.join("app").join("fxmanifest.lua"), "shared_scripts { '@mylib/init.lua', '@other/init.lua' }\nclient_script 'client.lua'\n").unwrap();
    std::fs::write(ws.join("app").join("client.lua"), "").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&ws.join("app").join("client.lua"));
    let (mut c, handle) = Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&ws), "name": "w" }] }));
    open(&c, &file, "mylib.pay(1)\nother.tag(1)\nmylib.\n");
    let hover = |c: &mut Client, line: u32| {
        let h = c.request("textDocument/hover", json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": 7 } }));
        h["contents"]["value"].as_str().unwrap_or_default().to_string()
    };
    assert!(!hover(&mut c, 0).contains("amount"), "no library yet");
    c.notify("workspace/didChangeConfiguration", json!({ "settings": { "Lua": { "workspace": { "library": [lib.to_string_lossy()] } } } }));
    c.diagnostics();
    assert!(hover(&mut c, 0).contains("amount: integer"), "{}", hover(&mut c, 0));
    let list = c.request("textDocument/completion", json!({ "textDocument": { "uri": file }, "position": { "line": 2, "character": 6 } }));
    let labels: Vec<&str> = list["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert!(labels.contains(&"pay"), "{labels:?}");
    // `other` is in the workspace and the library: the workspace's copy is the one read.
    let h = hover(&mut c, 1);
    assert!(h.contains("id: number") && !h.contains("label"), "{h}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn game_asset_names_in_native_arguments() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-assets-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(res.join("stream/anims")).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\n").unwrap();
    std::fs::write(res.join("stream/my_prop.ydr"), b"FXAP\x01\x02").unwrap();
    std::fs::write(res.join("stream/anims/my@dict.ycd"), b"RSC7").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"cfx.gameAssets\": true }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = "RequestModel('my_p')\nRequestModel('adder')\nTaskPlayAnim(ped, 'cellphone@self', 'selfie_i')\nRequestAnimDict('my@dict')\nRequestModel('my_prop')\nprint('adder')\n";
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let complete = |c: &mut Client, line: u32, character: u32| {
        let r = c.request("textDocument/completion", json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }));
        r["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect::<Vec<_>>()
    };
    let hover = |c: &mut Client, line: u32, character: u32| {
        let r = c.request("textDocument/hover", json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }));
        r["contents"]["value"].as_str().unwrap_or_default().to_string()
    };
    // The workspace's stream file first.
    assert_eq!(complete(&mut c, 0, 18).first().map(String::as_str), Some("my_prop"));
    // The game's clips of the dict, with what was typed.
    let clips = complete(&mut c, 2, 45);
    assert!(clips.contains(&"selfie_in".to_string()) && clips.contains(&"selfie_in_from_text".to_string()), "{clips:?}");
    assert!(!clips.contains(&"selfie_out".to_string()), "{clips:?}");
    assert!(hover(&mut c, 1, 16).contains("GTA V model"));
    // `selfie_i` is only typed so far: the dict has no such clip.
    let h = hover(&mut c, 2, 42);
    assert!(h.contains("animation clip") && h.contains("has no clip"), "{h}");
    let h = hover(&mut c, 3, 20);
    assert!(h.contains("stream file of `app`: `my@dict.ycd`") && !h.contains("GTA V"), "{h}");
    assert!(hover(&mut c, 4, 17).contains("`my_prop.ydr` (encrypted)"));
    // Not a native argument: the usual hover, not the asset one.
    assert!(!hover(&mut c, 5, 9).contains("model"));
    // A stream file added on disk, reported by the file watcher.
    std::fs::write(res.join("stream/my_prop2.ydr"), b"RSC7").unwrap();
    c.notify("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": to_uri(&res.join("stream/my_prop2.ydr")), "type": 1 }] }));
    assert!(complete(&mut c, 0, 18).contains(&"my_prop2".to_string()));
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn game_asset_names_checked() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-asset-lint-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(res.join("stream")).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\n").unwrap();
    // A stream dict that cannot be read replaces the game's: nothing is said.
    std::fs::write(res.join("stream/cellphone@self.ycd"), b"FXAP\x01").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"cfx.gameAssets\": true }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (c, handle) = Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = [
        "TaskPlayAnim(ped, 'amb@prop_human_bum_bin@idle_b', 'exit', 4.0)",
        "TaskPlayAnim(ped, 'amb@prop_human_bum_bin@idle_a', 'idle_x', 4.0)",
        "RemoveAnimDict('apickup_object')",
        "RequestModel('prop_cs_burgr_01')",
        "TaskPlayAnim(ped, 'cellphone@self', 'nope', 4.0)",
        "TaskPlayAnim(ped, 'amb@prop_human_bum_bin@idle_a', 'idle_a', 4.0)",
        "RequestModel('my_server_only_model')",
        "",
    ]
    .join("\n");
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let d = c.diagnostics();
    let found: Vec<(String, u64, String)> = d["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["code"].as_str().unwrap().contains("unknown-"))
        .map(|x| (x["code"].as_str().unwrap().to_string(), x["range"]["start"]["line"].as_u64().unwrap(), x["message"].as_str().unwrap().to_string()))
        .collect();
    let lines: Vec<(&str, u64)> = found.iter().map(|(c, l, _)| (c.as_str(), *l)).collect();
    assert_eq!(
        lines,
        [("fivem/unknown-anim-clip", 0), ("fivem/unknown-anim-clip", 1), ("fivem/unknown-anim-dict", 2), ("fivem/unknown-model", 3)],
        "{found:?}"
    );
    assert!(found[0].2.contains("`amb@prop_human_bum_bin@exit` has it."), "{}", found[0].2);
    assert!(found[1].2.contains("Did you mean `idle_a`?"), "{}", found[1].2);
    assert!(found[2].2.contains("Did you mean `pickup_object`?"), "{}", found[2].2);
    assert!(found[3].2.contains("Did you mean `prop_cs_burger_01`?"), "{}", found[3].2);
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn model_names_in_backticks_comparisons_and_fields() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-model-lint-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(res.join("stream")).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\n").unwrap();
    std::fs::write(res.join("stream/my_addon_car.yft"), b"RSC7").unwrap();
    let redm = root.join("redm");
    std::fs::create_dir_all(&redm).unwrap();
    std::fs::write(redm.join("fxmanifest.lua"), "game 'rdr3'\nclient_script 'client.lua'\n").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"cfx.gameAssets\": true }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = [
        "CreateVehicle(`adderr`, 0, 0, 0, 0, true, false)",
        "if GetEntityModel(v) == joaat('flatbedd') then end",
        "local cars = { { model = `my_addon_carr` }, { model = 'my_addon_carr' } }",
        "ESX.Game.SpawnVehicle('adderr', c, h)",
        "IsVehicleModel(v, `adderr`)",
        "CreateVehicle(`my_addon_car`, 0, 0, 0, 0, true, false)",
        "CreateObject(-1216765807, 0, 0, 0)",
        "RequestModel(`my_add",
    ]
    .join("\n");
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let d = c.diagnostics();
    let found: Vec<(u64, String)> = d["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["code"] == "fivem/unknown-model")
        .map(|x| (x["range"]["start"]["line"].as_u64().unwrap(), x["message"].as_str().unwrap().to_string()))
        .collect();
    let lines: Vec<u64> = found.iter().map(|(l, _)| *l).collect();
    // Not reported: the comparison and `IsVehicleModel` (asking about a model
    // the server lacks is correct code), the plain string field (it may name a
    // phone) and the existing stream model.
    assert_eq!(lines, [0, 2, 3], "{found:?}");
    assert!(found[0].1.contains("Did you mean `adder`?"), "{}", found[0].1);
    assert!(found[1].1.contains("Did you mean `my_addon_car`?"), "{}", found[1].1);
    let mut request = |method: &str, line: u64, character: u64| {
        c.request(
            method,
            json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }),
        )
    };
    let labels = |r: &serde_json::Value| -> Vec<String> {
        r["items"]
            .as_array()
            .map(|a| a.iter().map(|i| i["label"].as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    };
    // A number in a model position names the model with that hash.
    let h = request("textDocument/hover", 6, 16);
    assert!(h["contents"]["value"].as_str().unwrap().contains("`adder`"), "{h}");
    // An unknown plain string in a field says nothing; a stream model says where it is.
    let h = request("textDocument/hover", 2, 66);
    assert!(h.is_null() || !h["contents"]["value"].as_str().unwrap_or("").contains("not in GTA V"), "{h}");
    let h = request("textDocument/hover", 5, 18);
    assert!(h["contents"]["value"].as_str().unwrap().contains("stream file of `app`"), "{h}");
    // Completion in a closed backtick, in one being typed, and in a plain field.
    assert!(labels(&request("textDocument/completion", 0, 16)).contains(&"adder".to_string()));
    assert!(labels(&request("textDocument/completion", 7, 20)).contains(&"my_addon_car".to_string()));
    assert!(labels(&request("textDocument/completion", 2, 60)).contains(&"my_addon_car".to_string()));
    // A RedM resource is not checked against GTA V's names.
    let redm_file = to_uri(&redm.join("client.lua"));
    let redm_text = "CreateVehicle(`adderr`, 0, 0, 0, 0, true, false)\n";
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": redm_file, "languageId": "lua", "version": 1, "text": redm_text } }),
    );
    let d = loop {
        let d = c.diagnostics();
        if d["uri"] == redm_file {
            break d;
        }
    };
    assert!(d["diagnostics"].as_array().unwrap().iter().all(|x| x["code"] != "fivem/unknown-model"), "{d}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn item_names_hover_completion_and_list_changes() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-items-{}", std::process::id()));
    let inv = root.join("tgiann-inventory");
    std::fs::create_dir_all(inv.join("data")).unwrap();
    std::fs::write(inv.join("fxmanifest.lua"), "server_script 'x.lua'\n").unwrap();
    let json = inv.join("data/items.json");
    std::fs::write(&json, r#"{ "records": { "bread": { "label": { "en": "Bread" }, "weight": 200 } } }"#).unwrap();
    let res = root.join("shop");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "server_script 'server.lua'\n").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("server.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = [
        "tgiCore.addItem(xPlayer, 'bread', 1)",
        "tgiCore.addItem(xPlayer, 'water', 1)",
        "tgiCore.removeItem(xPlayer, 'bre",
    ]
    .join("\n");
    c.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }),
    );
    let lines = |d: &serde_json::Value| -> Vec<u64> {
        d["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["code"] == "fivem/unknown-item")
            .map(|x| x["range"]["start"]["line"].as_u64().unwrap())
            .collect()
    };
    assert_eq!(lines(&c.diagnostics()), [1]);
    let mut request = |method: &str, line: u64, character: u64| {
        c.request(
            method,
            json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }),
        )
    };
    let h = request("textDocument/hover", 0, 28);
    let h = h["contents"]["value"].as_str().unwrap();
    assert!(h.contains("Bread") && h.contains("weight 200") && h.contains("tgiann-inventory/data/items.json"), "{h}");
    let h = request("textDocument/hover", 1, 28);
    assert!(h["contents"]["value"].as_str().unwrap().contains("in no item list"), "{h}");
    let r = request("textDocument/completion", 2, 32);
    let labels: Vec<&str> = r["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["bread"], "{r}");
    // The list gains the item on disk: the finding goes.
    std::fs::write(&json, r#"{ "records": { "bread": {}, "water": {} } }"#).unwrap();
    c.notify("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": to_uri(&json), "type": 2 }] }));
    let d = loop {
        let d = c.diagnostics();
        if d["uri"] == file {
            break d;
        }
    };
    assert!(lines(&d).is_empty(), "{d}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn weapon_names_hover_completion_and_metas() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-weapons-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(res.join("meta")).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\ndata_file 'WEAPONINFO_FILE' 'meta/weapons.meta'\n").unwrap();
    std::fs::write(res.join("meta/weapons.meta"), "<Item><Name>WEAPON_MYGUN</Name></Item>").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"cfx.gameAssets\": true }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = [
        "GiveWeaponToPed(ped, `WEAPON_PISTOL`, 1)",
        "if GetSelectedPedWeapon(ped) == -1569615261 then end",
        "local cfg = { weapon = 'WEAPON_CARBINERIFLE' }",
        "GiveWeaponToPed(ped, `WEAPON_MYGUN`, 1)",
        "GiveWeaponToPed(ped, `weapon_pist",
    ]
    .join("\n");
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let mut request = |method: &str, line: u64, character: u64| {
        c.request(method, json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }))
    };
    let value = |r: serde_json::Value| r["contents"]["value"].as_str().unwrap_or_default().to_string();
    let h = value(request("textDocument/hover", 0, 26));
    assert!(h.contains("weapon `WEAPON_PISTOL`") && h.contains("Pistol") && h.contains("453432689"), "{h}");
    let h = value(request("textDocument/hover", 1, 38));
    assert!(h.contains("`WEAPON_UNARMED`"), "{h}");
    let h = value(request("textDocument/hover", 2, 30));
    assert!(h.contains("Carbine Rifle"), "{h}");
    let h = value(request("textDocument/hover", 3, 26));
    assert!(h.contains("weapon meta of the workspace"), "{h}");
    let r = request("textDocument/completion", 4, 33);
    let labels: Vec<String> = r["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect();
    assert!(labels.contains(&"WEAPON_PISTOL".to_string()) && labels.contains(&"WEAPON_PISTOL_MK2".to_string()), "{labels:?}");
    assert!(!labels.iter().any(|l| l.starts_with("COMPONENT_")), "{labels:?}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn game_references_hover_and_completion() {
    let root = std::env::temp_dir().join(format!("cfx-lua-ls-refs-{}", std::process::id()));
    let res = root.join("app");
    std::fs::create_dir_all(&res).unwrap();
    std::fs::write(res.join("fxmanifest.lua"), "client_script 'client.lua'\n").unwrap();
    std::fs::write(root.join(".luarc.json"), "{ \"cfx.gameAssets\": true }").unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").replace(' ', "%20");
        if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
    };
    let file = to_uri(&res.join("client.lua"));
    let (mut c, handle) =
        Client::start_with(json!({ "capabilities": {}, "workspaceFolders": [{ "uri": to_uri(&root), "name": "w" }] }));
    let text = [
        "if IsControlJustPressed(0, 38) then end",
        "SetBlipSprite(blip, 280)",
        "SetVehRadioStation(veh, 'RADIO_02_POP')",
        "BeginTextCommandDisplayHelp('STRING') AddTextComponentSubstringPlayerName('Press ~INPUT_CONTEXT~ to ~r~open')",
        "RegisterKeyMapping('open', 'Open', 'keyboard', 'F5')",
        "SetBlipColour(blip, ",
        "local s = '~INPUT_CONT'",
        "data_file 'HANDLING_FILE' 'handling.meta'",
        "IsControlPressed(0, 0x26)",
    ]
    .join("\n");
    c.notify("textDocument/didOpen", json!({ "textDocument": { "uri": file, "languageId": "lua", "version": 1, "text": text } }));
    let mut request = |method: &str, line: u64, character: u64| {
        c.request(method, json!({ "textDocument": { "uri": file }, "position": { "line": line, "character": character } }))
    };
    let value = |r: serde_json::Value| r["contents"]["value"].as_str().unwrap_or_default().to_string();
    let h = value(request("textDocument/hover", 0, 28));
    assert!(h.contains("INPUT_PICKUP") && h.contains("keyboard and mouse: E"), "{h}");
    let h = value(request("textDocument/hover", 1, 21));
    assert!(h.contains("blip sprite `280`") && h.contains("https://docs.fivem.net/blips/"), "{h}");
    let h = value(request("textDocument/hover", 2, 30));
    assert!(h.contains("Non-Stop-Pop FM"), "{h}");
    let h = value(request("textDocument/hover", 3, 82));
    assert!(h.contains("~INPUT_CONTEXT~") && h.contains("control 51"), "{h}");
    let h = value(request("textDocument/hover", 3, 102));
    assert!(h.contains("HUD_COLOUR_RED"), "{h}");
    let h = value(request("textDocument/hover", 4, 48));
    assert!(h.contains("key `F5`"), "{h}");
    let r = request("textDocument/completion", 5, 20);
    let labels: Vec<String> = r["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect();
    assert!(labels.first().map(String::as_str) == Some("White") && labels.contains(&"Red".to_string()), "{labels:?}");
    let r = request("textDocument/completion", 6, 22);
    let labels: Vec<String> = r["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect();
    assert!(labels.contains(&"INPUT_CONTEXT".to_string()), "{labels:?}");
    let h = value(request("textDocument/hover", 7, 14));
    assert!(h.contains("data file type `HANDLING_FILE`") && h.contains("CHandlingDataMgr"), "{h}");
    let h = value(request("textDocument/hover", 8, 22));
    assert!(h.contains("INPUT_PICKUP"), "{h}");
    c.shutdown(handle);
    std::fs::remove_dir_all(&root).unwrap();
}
