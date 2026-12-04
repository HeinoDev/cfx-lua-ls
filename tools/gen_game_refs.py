"""Writes crates/assets/data/refs.txt: labels and ids from the FiveM docs' game
references (github.com/citizenfx/fivem-docs, content/docs/game-references),
read at a pinned commit.

    python -I tools/gen_game_refs.py [commit]

The docs repository has no licence, so only facts are taken: names, numeric ids
and short in-game labels. Descriptions, images and page markup are left out;
hovers link to the pages and their images instead. Which weapon names exist
comes from the game files (tools/gen_game_names.ps1), not from these pages.

Output: `[section]` lines, then one tab-separated row per entry, key first.
"""

import html
import re
import sys
import urllib.request
from pathlib import Path

COMMIT = "4541c52ffb52ceed42f2fc49042f9ea39376c154"
OUT = Path(__file__).resolve().parent.parent / "crates" / "assets" / "data" / "refs.txt"
BS = chr(92)


def page(commit, name):
    url = f"https://raw.githubusercontent.com/citizenfx/fivem-docs/{commit}/content/docs/game-references/{name}.md"
    with urllib.request.urlopen(url) as r:
        return r.read().decode("utf-8")


def cell(text):
    """A markdown table cell as plain text: no escapes, backticks or tags."""
    text = re.sub(r"<[^>]+>", "", text).replace(BS, "").replace("`", "").replace("*", "")
    return html.unescape(text).strip()


def table_rows(text):
    """The cells of each markdown table row, header and rule rows left out."""
    for line in text.splitlines():
        if not line.startswith("|"):
            continue
        cells = [cell(c) for c in line.strip().strip("|").split("|")]
        if cells and not set(cells[0]) <= set("-: "):
            yield cells


def weapons(text):
    weapons, components = {}, {}
    for block in text.split('class="weapon-info"')[1:]:
        h = re.search(r"Hash:</strong>\s*([A-Za-z0-9_]+)", block)
        n = re.search(r"Name:</strong>\s*([^<]+)", block)
        if h and n:
            weapons[h.group(1).upper()] = n.group(1).strip()
        for m in re.finditer(r"<li title='([^']*)'>\s*([A-Za-z0-9_]+)\s*</li>", block):
            label = m.group(1).strip()
            components.setdefault(m.group(2).upper(), "" if label == "N/A" else label)
    return [("weapons", weapons), ("components", components)]


def controls(text):
    """Index -> INPUT name, keyboard and mouse key, pad button."""
    rows = {}
    for c in table_rows(text):
        if len(c) >= 4 and c[0].isdigit() and c[1].startswith("INPUT_"):
            rows[c[0]] = "\t".join(c[1:4])
    return [("controls", rows)]


def blips(text):
    """Sprite id -> name and image file; colour id -> name and colour."""
    sprites, colours = {}, {}
    for m in re.finditer(r'<img src="/blips/([^"]+)"[^>]*></div></div><span><strong>(\d+)</strong><br>([^<]+)</span>', text):
        sprites.setdefault(m.group(2), m.group(3).strip() + "\t" + m.group(1))
    for m in re.finditer(r'background-color: (#[0-9a-fA-F]{6})[^>]*></div><span><strong>(\d+)</strong><br>([^<]+)</span>', text):
        colours.setdefault(m.group(2), m.group(3).strip() + "\t" + m.group(1).lower())
    return [("blips", sprites), ("blip-colors", colours)]


def markers(text):
    rows = {}
    for m in re.finditer(r'<img src="/markers/([^"]+)"[^>]*><br><strong>(\d+)</strong><br>([^<]+)</span>', text):
        rows[m.group(2)] = m.group(3).strip() + "\t" + m.group(1)
    return [("markers", rows)]


def checkpoints(text):
    rows = {}
    for m in re.finditer(r'<img src="/checkpoints/([^"]+)"[^>]*><br><strong>(\d+)</strong>', text):
        rows.setdefault(m.group(2), "\t" + m.group(1))
    return [("checkpoints", rows)]


def hud_colors(text):
    rows = {}
    for m in re.finditer(r"<td>(\d+)</td>\s*<td>(HUD_COLOUR_[A-Z0-9_]+)</td>\s*<td><abbr title=\"(#[0-9a-fA-F]+)\">([^<]+)</abbr>", text):
        rows[m.group(1)] = m.group(2) + "\t" + m.group(3).lower() + "\t" + m.group(4)
    return [("hud-colors", rows)]


def vehicle_colors(text):
    rows = {}
    for m in re.finditer(r'<img src="/vehicle-colors/([^"]+)"[^>]*><br><strong>Index: (\d+)</strong><br>([^<]+)</span>', text):
        rows[m.group(2)] = m.group(3).strip() + "\t" + m.group(1)
    return [("vehicle-colors", rows)]


def gamer_tags(text):
    rows = {c[0]: c[1] for c in table_rows(text) if len(c) >= 2 and c[0].isdigit() and c[1]}
    return [("gamer-tags", rows)]


def profile_settings(text):
    rows = {}
    for c in table_rows(text):
        if len(c) >= 3 and c[0].isdigit() and c[2]:
            rows[c[0]] = c[1] + "\t" + c[2]
    return [("profile-settings", rows)]


def radio_stations(text):
    """Station name -> label (the index column changes with the game build)."""
    rows = {}
    for c in table_rows(text):
        if len(c) >= 3 and c[0].isdigit() and c[2].startswith("RADIO_"):
            rows[c[2]] = c[1]
    return [("radio-stations", rows)]


def zones(text):
    """Short zone name (what GET_NAME_OF_ZONE returns) -> full name."""
    rows = {}
    for c in table_rows(text):
        if len(c) >= 4 and c[0].isdigit() and c[2]:
            rows.setdefault(c[2], c[3])
    return [("zones", rows)]


def data_files(text):
    """data_file type -> file type and root element."""
    rows = {}
    for c in table_rows(text):
        if len(c) >= 3 and re.fullmatch(r"[A-Z0-9_]+", c[0]):
            rows[c[0]] = "\t".join("" if v == "N/A" else v for v in c[1:3])
    return [("data-files", rows)]


def text_colors(text):
    """`~r~`-style colour codes -> the HUD colour they stand for."""
    rows = {}
    for row in re.findall(r"<tr>(.*?)</tr>", text, re.S):
        tds = re.findall(r"<td>(.*?)</td>", row, re.S)
        if len(tds) >= 3:
            code = re.sub(r"<[^>]+>", "", tds[0]).strip()
            colour = re.match(r"\s*(?:<a [^>]*>)?(HUD_COLOUR_[A-Z0-9_]+)", tds[2] if code == "" else tds[1])
            if re.fullmatch(r"~[a-z]~", code) and colour:
                rows[code.strip("~")] = colour.group(1)
    return [("text-colors", rows)]


def key_mappers(commit):
    """Input mapper ids and each one's parameter (key) names."""
    index = page(commit, "input-mapper-parameter-ids/_index")
    mappers = {}
    sections = []
    for c in table_rows(index):
        m = re.match(r"\[([A-Z0-9_]+)\]", c[0])
        if not m and re.fullmatch(r"[A-Z0-9_]+", c[0]):
            m = re.match(r"([A-Z0-9_]+)", c[0])
        if m:
            mappers[m.group(1)] = ""
    for name in sorted(mappers):
        text = page(commit, "input-mapper-parameter-ids/" + name.lower())
        keys = {}
        for c in table_rows(text):
            if len(c) >= 2 and re.fullmatch(r"[A-Za-z0-9_]+", c[0]) and c[0] != "Input":
                keys.setdefault(c[0].upper(), c[1])
        sections.append(("keys:" + name, keys))
    return [("key-mappers", mappers)] + sections


def main():
    commit = sys.argv[1] if len(sys.argv) > 1 else COMMIT
    sections = []
    sections += weapons(page(commit, "weapon-models"))
    sections += controls(page(commit, "controls"))
    sections += blips(page(commit, "blips"))
    sections += markers(page(commit, "markers"))
    sections += checkpoints(page(commit, "checkpoints"))
    sections += hud_colors(page(commit, "hud-colors"))
    sections += vehicle_colors(page(commit, "vehicle-references/vehicle-colors"))
    sections += gamer_tags(page(commit, "gamer-tags"))
    sections += profile_settings(page(commit, "profile-settings"))
    sections += radio_stations(page(commit, "radiostations"))
    sections += zones(page(commit, "zones"))
    sections += data_files(page(commit, "data-files"))
    sections += text_colors(page(commit, "text-formatting"))
    sections += key_mappers(commit)
    lines = [f"# tools/gen_game_refs.py, citizenfx/fivem-docs {commit}"]
    for name, rows in sections:
        lines.append(f"[{name}]")
        for key in sorted(rows):
            value = rows[key].replace("\n", " ")
            lines.append(key + ("\t" + value if value else ""))
        print(f"{name}: {len(rows)}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
