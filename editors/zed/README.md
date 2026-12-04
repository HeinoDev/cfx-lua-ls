# CfxLua Language Server for Zed

Starts `cfx-lua-ls lsp` for Lua files in Zed.

## Install

1. Install Rust with rustup (Zed compiles the extension when it is installed).
2. In Zed, open the command palette and run `zed: install dev extension`.
3. Pick this folder, `editors/zed`.

The extension brings its own language, **CfxLua**, for `.lua` files (the Lua
extension's grammar and highlighting), so the Lua extension is not needed. When
the Lua extension is installed too, both claim `.lua`; pick one in your Zed
`settings.json` (the server runs with either):

```json
{
  "file_types": {
    "CfxLua": ["lua"]
  }
}
```

The server is found in this order:

1. `cfx-lua-ls` on your `PATH`.
2. The latest release from [GitHub Releases](https://github.com/TGIANN/cfx-lua-ls/releases), downloaded into Zed's extension folder.

Releases exist for Windows x64, Linux x64, and macOS on Apple silicon and Intel.

## Use it instead of lua-language-server

If Zed also runs `lua-language-server` for Lua, keep only this server by adding to your Zed `settings.json`:

```json
{
  "languages": {
    "Lua": {
      "language_servers": ["cfx-lua-ls", "!lua-language-server"]
    }
  }
}
```

Settings for the server go under `lsp`, using LuaLS's keys:

```json
{
  "lsp": {
    "cfx-lua-ls": {
      "settings": {
        "Lua": {
          "runtime": { "version": "Lua 5.4" }
        }
      }
    }
  }
}
```

## Build the extension

```sh
cd editors/zed
cargo build --release --target wasm32-wasip2
```
