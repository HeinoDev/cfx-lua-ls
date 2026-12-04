"""Writes crates/assets/data/refs.txt: labels and ids from the FiveM docs' game
references (github.com/citizenfx/fivem-docs, content/docs/game-references),
read at a pinned commit.

    python -I tools/gen_game_refs.py [commit]

The docs repository has no licence, so only facts are taken: names, numeric ids
and short in-game labels. Descriptions, images and page markup are left out;
hovers link to the page instead. Which names exist comes from the game files
(tools/gen_game_names.ps1), not from these pages.

Output: `[section]` lines, then one tab-separated row per entry.
"""

import re
import sys
import urllib.request
from pathlib import Path

COMMIT = "4541c52ffb52ceed42f2fc49042f9ea39376c154"
OUT = Path(__file__).resolve().parent.parent / "crates" / "assets" / "data" / "refs.txt"


def page(commit, name):
    url = f"https://raw.githubusercontent.com/citizenfx/fivem-docs/{commit}/content/docs/game-references/{name}.md"
    with urllib.request.urlopen(url) as r:
        return r.read().decode("utf-8")


def weapons(text):
    """`[weapons]` NAME<TAB>label and `[components]` NAME<TAB>label."""
    weapons, components = {}, {}
    for block in text.split('class="weapon-info"')[1:]:
        h = re.search(r"Hash:</strong>\s*([A-Za-z0-9_]+)", block)
        n = re.search(r"Name:</strong>\s*([^<]+)", block)
        if h and n:
            weapons[h.group(1).upper()] = n.group(1).strip()
        for m in re.finditer(r"<li title='([^']*)'>\s*([A-Za-z0-9_]+)\s*</li>", block):
            components.setdefault(m.group(2).upper(), m.group(1).strip())
    return [("weapons", weapons), ("components", components)]


def main():
    commit = sys.argv[1] if len(sys.argv) > 1 else COMMIT
    sections = []
    sections += weapons(page(commit, "weapon-models"))
    lines = [f"# tools/gen_game_refs.py, citizenfx/fivem-docs {commit}"]
    for name, rows in sections:
        lines.append(f"[{name}]")
        for key in sorted(rows):
            value = rows[key]
            lines.append(key + ("\t" + value if value else ""))
        print(f"{name}: {len(rows)}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
