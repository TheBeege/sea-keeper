#!/usr/bin/env python3
"""Build the bundled UI fonts in assets/fonts from Google's Noto fonts.

Each font is the full character set of its Noto source, flattened to the regular weight (the
variable weight and width axes are dropped, which roughly halves the size) with hinting removed.
Every character is kept so players can type any name, including Korean and Chinese through an
IME, so the fonts no longer need rebuilding when translations change. Rerun only to update them
from upstream:

    pip install fonttools
    python3 tools/subset_fonts.py

`cargo test -p sea-keeper` fails (fonts_cover_all_text) if a character has no glyph.
The fonts are under the SIL Open Font License; see assets/fonts/OFL.txt.
"""

import argparse
import pathlib
import urllib.request

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "fonts"
BASE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"

# (output file, source path in google/fonts, ranges; ranges are unused now that every character
# is kept, but say which script each font is for)
LATIN = [(0x20, 0x7E), (0xA0, 0x24F), (0x2000, 0x206F), (0x20A0, 0x20BF), (0x2100, 0x214F),
         (0x2190, 0x21FF), (0x2212, 0x2212)]
FONTS = [
    ("NotoSans-Regular.ttf", "notosans/NotoSans%5Bwdth,wght%5D.ttf", LATIN),
    ("NotoSansArabic-Regular.ttf", "notosansarabic/NotoSansArabic%5Bwdth,wght%5D.ttf",
     [(0x600, 0x6FF), (0x750, 0x77F), (0xFD3E, 0xFD3F), (0x200C, 0x200F)]),
    ("NotoSansDevanagari-Regular.ttf",
     "notosansdevanagari/NotoSansDevanagari%5Bwdth,wght%5D.ttf",
     [(0x900, 0x97F), (0xA8E0, 0xA8FF), (0x200C, 0x200D)]),
    ("NotoSansBengali-Regular.ttf", "notosansbengali/NotoSansBengali%5Bwdth,wght%5D.ttf",
     [(0x980, 0x9FF), (0x200C, 0x200D)]),
    ("NotoSansKR-Regular.ttf", "notosanskr/NotoSansKR%5Bwght%5D.ttf",
     [(0x3000, 0x303F), (0xFF01, 0xFF5E)]),
    ("NotoSansSC-Regular.ttf", "notosanssc/NotoSansSC%5Bwght%5D.ttf",
     [(0x3000, 0x303F), (0xFF01, 0xFF5E)]),
]


def used_chars():
    chars = set()
    for folder, pattern in [("assets/locales", "**/*.ftl"), ("assets/data", "*.ron")]:
        for path in sorted((ROOT / folder).glob(pattern)):
            chars |= set(path.read_text(encoding="utf-8"))
    # Language names in the picker live in the Rust source.
    chars |= set((ROOT / "crates/game/src/i18n.rs").read_text(encoding="utf-8"))
    return {ord(c) for c in chars if ord(c) >= 0x20}


def fetch(src, cache):
    cache.mkdir(parents=True, exist_ok=True)
    path = cache / pathlib.Path(src).name.replace("%5B", "[").replace("%5D", "]")
    if not path.exists():
        print(f"downloading {src}")
        urllib.request.urlretrieve(BASE + src, path)
    return path


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cache", default="/tmp/sea-keeper-font-cache",
                    help="where to keep the downloaded full fonts")
    args = ap.parse_args()
    cache = pathlib.Path(args.cache)
    used = used_chars()
    OUT.mkdir(parents=True, exist_ok=True)
    for out_name, src, ranges in FONTS:
        font = TTFont(fetch(src, cache))
        if "fvar" in font:
            axes = {a.axisTag: a.defaultValue for a in font["fvar"].axes}
            axes["wght"] = 400
            if "wdth" in axes:
                axes["wdth"] = 100
            font = instancer.instantiateVariableFont(font, axes, updateFontNames=True)
        cmap = font.getBestCmap()
        # Every character the font has: players can type any name (IME included).
        keep = set(cmap)
        opts = subset.Options()
        opts.layout_features = ["*"]
        opts.name_IDs = ["*"]
        opts.name_languages = ["*"]
        opts.notdef_outline = True
        opts.glyph_names = False
        opts.hinting = False
        sub = subset.Subsetter(opts)
        sub.populate(unicodes=keep)
        sub.subset(font)
        out = OUT / out_name
        font.save(out)
        print(f"{out_name}: {len(keep)} characters, {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
