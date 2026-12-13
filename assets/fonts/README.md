# UI fonts

Subsets of Google's Noto fonts, regular weight, made by `tools/subset_fonts.py` from the variable
fonts in [google/fonts](https://github.com/google/fonts/tree/main/ofl). They keep the characters the
translations and game data use, plus the basic block of each script.

| File | Covers |
| --- | --- |
| NotoSans-Regular.ttf | Latin (English, Spanish, Portuguese), punctuation, numbers |
| NotoSansArabic-Regular.ttf | Arabic |
| NotoSansDevanagari-Regular.ttf | Devanagari (Hindi) |
| NotoSansKR-Regular.ttf | Hangul (Korean) |
| NotoSansSC-Regular.ttf | Simplified Chinese |

Copyright 2012-2022 The Noto Project Authors. Licensed under the SIL Open Font License 1.1
(`OFL.txt`), which allows bundling and modifying them with the game. The subsets keep the original
font names, which the OFL permits for these fonts because Noto has no Reserved Font Name.

After changing any translation, rebuild them:

```sh
pip install fonttools
python3 tools/subset_fonts.py
cargo test -p sea-keeper   # fonts_cover_all_text fails if a character has no glyph
```
