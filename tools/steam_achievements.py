#!/usr/bin/env python3
"""Print the Steamworks achievement table from assets/data/achievements.ron.

Usage: python3 tools/steam_achievements.py          # print the Markdown table
       python3 tools/steam_achievements.py --write  # refresh the table in docs/steam.md
       python3 tools/steam_achievements.py --check  # exit 1 if docs/steam.md is out of date

The API name in Steamworks must be the achievement's id (crates/game/src/steam.rs uses it).
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
RON = ROOT / "assets/data/achievements.ron"
DOC = ROOT / "docs/steam.md"
START, END = "<!-- steam-achievements:start -->", "<!-- steam-achievements:end -->"

ENTRY = re.compile(
    r'\(id: "(?P<id>[^"]+)", title: "(?P<title>(?:[^"\\]|\\.)*)", text: "(?P<text>(?:[^"\\]|\\.)*)"'
    r"(?P<rest>[^\n]*)\),"
)


def table() -> str:
    rows = ["| API Name | Display name | Description |", "| --- | --- | --- |"]
    for line in RON.read_text(encoding="utf-8").splitlines():
        if line.strip().startswith("//"):
            continue
        m = ENTRY.search(line)
        if not m:
            continue
        hidden = " (hidden)" if "hidden: true" in m["rest"] else ""
        rows.append(f"| `{m['id']}` | {m['title']}{hidden} | {m['text']} |")
    return "\n".join(rows)


def main() -> int:
    new = table()
    if len(sys.argv) == 1:
        print(new)
        return 0
    doc = DOC.read_text(encoding="utf-8")
    before, rest = doc.split(START, 1)
    _, after = rest.split(END, 1)
    updated = f"{before}{START}\n{new}\n{END}{after}"
    if sys.argv[1] == "--check":
        if updated != doc:
            print("docs/steam.md achievement table is out of date: run tools/steam_achievements.py --write")
            return 1
        return 0
    DOC.write_text(updated, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
