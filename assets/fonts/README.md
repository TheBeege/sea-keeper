# UI fonts

Google's Noto fonts with their full character sets, flattened to the regular weight by
`tools/subset_fonts.py` from the variable fonts in
[google/fonts](https://github.com/google/fonts/tree/main/ofl). Every character is kept so players
can type any name (Korean and Chinese through an IME). About 17 MB together, most of it the Korean
(6 MB) and Chinese (10 MB) fonts.

| File | Covers |
| --- | --- |
| NotoSans-Regular.ttf | Latin (English, Spanish, Portuguese, French, Indonesian), Greek, Cyrillic (Russian), punctuation, numbers |
| NotoSansArabic-Regular.ttf | Arabic script (Arabic, and Urdu in Naskh style) |
| NotoSansDevanagari-Regular.ttf | Devanagari (Hindi) |
| NotoSansBengali-Regular.ttf | Bengali |
| NotoSansKR-Regular.ttf | Hangul (Korean) |
| NotoSansSC-Regular.ttf | Simplified Chinese |

Copyright 2012-2022 The Noto Project Authors. Licensed under the SIL Open Font License 1.1
(`OFL.txt`), which allows bundling and modifying them with the game. The flattened fonts keep the
original font names, which the OFL permits for these fonts because Noto has no Reserved Font Name.

They don't need rebuilding when translations change. To update them from upstream:

```sh
pip install fonttools
python3 tools/subset_fonts.py
cargo test -p sea-keeper   # fonts_cover_all_text fails if a character has no glyph
```
