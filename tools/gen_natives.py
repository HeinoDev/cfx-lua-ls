"""Writes the GTA V and CFX native definitions of the embedded library
(crates/ide/library/fivem/natives/GTAV/<NAMESPACE>.lua and CFX-NATIVE/CFX.lua)
from the data docs.fivem.net shows: https://static.cfx.re/natives/natives.json
and natives_cfx.json.

    python -I tools/gen_natives.py [folder holding the two json files] [output folder]

Without a json folder the files are downloaded. The output folder defaults to
crates/ide/library/fivem/natives. RDR3 natives are not written here.

How a native looks from Lua follows FiveM's own Lua codegen
(citizenfx/fivem ext/natives/codegen_out_lua.lua, codegen_types.lua):
  * names: lower case, `0x` -> `n_0x`, `_x` -> `X`, first letter upper;
  * a pointer argument is no parameter but an extra return value after the
    native's own result, unless it is the native's only pointer and its last
    argument (then it is both);
  * a `Hash` argument also takes a string (FiveM hashes it), a `char*` one is a
    string, `func` a function;
  * every alias is a global too, written as a `---@deprecated` assignment.
"""

import json
import re
import sys
import urllib.request
from pathlib import Path

BASE = "https://static.cfx.re/natives/"
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "ide" / "library" / "fivem" / "natives"
KEYWORDS = {
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
}
# codegen_types.lua: type -> nativeType.
FLOAT = {"float"}
BOOL = {"BOOL", "bool"}
STRING = {"char*", "const char*"}
VECTOR = {"Vector3"}


def load(folder, name):
    if folder:
        return json.loads((Path(folder) / name).read_text(encoding="utf-8"))
    with urllib.request.urlopen(BASE + name) as r:
        return json.loads(r.read().decode("utf-8"))


def lua_name(name):
    s = name.lower().replace("0x", "n_0x")
    s = re.sub(r"_([A-Za-z])", lambda m: m.group(1).upper(), s)
    return re.sub(r"([A-Za-z])(.+)", lambda m: m.group(1).upper() + m.group(2), s, count=1)


def arg_name(name):
    return name + "_" if name in KEYWORDS else name


def is_pointer(t):
    return t.endswith("*") and t not in STRING


def lua_type(t, param, name=""):
    """The Lua type of an argument (param) or a result of native type `t`."""
    base = t[:-1] if is_pointer(t) else t
    # A number given for a string is turned into one (`_ts`); server code passes
    # player sources as numbers.
    if param and t in STRING and name == "playerSrc":
        return "integer | string"
    if base in FLOAT:
        return "number"
    if base in BOOL:
        return "boolean"
    if t in STRING:
        return "string"
    if base in VECTOR:
        return "vector3"
    if base == "Hash":
        return "integer | string" if param else "integer"
    if base == "func":
        return "function"
    if base == "object":
        # Sent and returned as msgpack (`_obj`, `_ro`).
        return "table"
    if base == "Any":
        # An `Any*` result is a 64-bit pointer value (`_rl`).
        return "integer" if is_pointer(t) else "any"
    return "integer"


def signature(n):
    params = n.get("params") or []
    pointers = [p for p in params if is_pointer(p["type"])]
    single = len(pointers) == 1 and params and is_pointer(params[-1]["type"])
    args = [p for p in params if not is_pointer(p["type"]) or single]
    rets = []
    if n.get("results") and n["results"] != "void":
        rets.append(lua_type(n["results"], False))
    rets += [lua_type(p["type"], False) for p in pointers]
    return args, rets, bool(single)


def doc(n, ns, apiset):
    lines = [f"**`{ns}` `{apiset}`**  ", f"[Native Documentation](https://docs.fivem.net/natives/?_{n['hash']})  "]
    text = (n.get("description") or "").replace("\r\n", "\n").strip()
    lines += text.split("\n") if text else ["This native does not have an official description."]
    return ["---" + l for l in lines]


def render(n, ns, apiset):
    args, rets, single = signature(n)
    name = lua_name(n["name"])
    out = doc(n, ns, apiset)
    for p in args:
        # The single pointer is passed in as its start value (`_ii(x) --[[ may be optional ]]`).
        opt = "?" if single and p is args[-1] else ""
        out.append(f"---@param {arg_name(p['name'])}{opt} {lua_type(p['type'], True, p['name'])}")
    if rets:
        out.append("---@return " + ", ".join(rets))
    out.append(f"function {name}({', '.join(arg_name(p['name']) for p in args)}) end")
    aliases = [lua_name(a) for a in n.get("aliases") or []]
    aliases = [a for a in aliases if a != name]
    if aliases:
        out.append("")
        for a in aliases:
            out += ["---@deprecated", f"{a} = {name}"]
    return "\n".join(out)


def write(path, blocks):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("---@meta\n\n" + "\n\n".join(blocks) + "\n", encoding="utf-8", newline="\n")


def main():
    folder = sys.argv[1] if len(sys.argv) > 1 and sys.argv[1] != "-" else None
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else OUT
    gta = load(folder, "natives.json")
    cfx = load(folder, "natives_cfx.json")
    count = 0
    for ns, natives in sorted(gta.items()):
        blocks = []
        for n in sorted(natives.values(), key=lambda n: lua_name(n.get("name") or n["hash"])):
            n = dict(n, name=n.get("name") or n["hash"])
            blocks.append(render(n, ns, n.get("apiset") or "client"))
        write(out / "GTAV" / f"{ns}.lua", blocks)
        count += len(blocks)
    # CFX natives of RedM go with the RDR3 natives; LibertyM's are left out.
    cfx_all = sorted((n for ns in cfx.values() for n in ns.values()), key=lambda n: lua_name(n["name"]))
    blocks = [render(n, "CFX", n.get("apiset") or "shared") for n in cfx_all if n.get("game") not in ("rdr3", "ny")]
    write(out / "CFX-NATIVE" / "CFX.lua", blocks)
    redm = [render(n, "CFX", n.get("apiset") or "shared") for n in cfx_all if n.get("game") == "rdr3"]
    write(out / "RDR3" / "CFX.lua", redm)
    print(f"{out}: {count} GTA V natives, {len(blocks)} CFX natives, {len(redm)} CFX natives of RedM")
    if out == OUT:
        list_files()


def list_files():
    """Rewrites crates/ide/src/library/files.rs: the Lua library as it is, then
    every file under crates/ide/library/fivem, sorted (as tools/gen_library.lua)."""
    rs = ROOT / "crates" / "ide" / "src" / "library" / "files.rs"
    lines = rs.read_text(encoding="utf-8").splitlines()
    lua = [l for l in lines if l.strip().startswith('("lua54/')]
    lib = ROOT / "crates" / "ide" / "library"
    fivem = sorted(p.relative_to(lib).as_posix() for p in (lib / "fivem").rglob("*.lua"))
    body = lua + [f'    ("{r}", include_str!("../../library/{r}")),' for r in fivem]
    head = ["// Generated by tools/gen_library.lua and tools/gen_natives.py: the embedded library files.", "", "pub(super) const FILES: &[(&str, &str)] = &["]
    rs.write_text("\n".join(head + body + ["];"]) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
