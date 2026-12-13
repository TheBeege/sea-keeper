# Changelog

All notable changes to this project are listed here. Versions follow
[Semantic Versioning](https://semver.org/); before 1.0, a minor bump (0.x.0) may change save
files or balance.

## [Unreleased]

- Seven new powers that unlock as the sea fills up: Halcyon days (winter storm shield),
  Spring tide (new or full moon only), Serpentine vent (weak but never dies), Shrug the shelf
  (an undersea mudslide that feeds the deep), Aeolus's winds (pick which half of the map
  upwells for a year), Triton's conch (reef song that draws founders twice as fast) and Ask
  Proteus (foretells next season). Raise the seabed now unlocks at tier 3.
- A moon phase clock in the top bar; Zeus's weather is rolled a season ahead.
- Saves from earlier versions can't be loaded (save version 6).
- Much bigger map: 96x96 zones by default (16 times the old area), with a map size picker
  on the new-game menu (Classic 24x24, Medium 48x48, Large 96x96, Huge 128x128) showing
  recommended specs for each. Bigger maps get a meandering coast and ridge, islands and
  seamounts, and more cold seeps. Storms stay the same size, so a big map sees more of them.
- The simulation runs on its own thread and its hot loops are faster (and use every core
  where results stay identical), so big maps don't stutter. Creatures are modeled only near
  the camera, the seafloor is built in chunks, and the camera can pull back to see the
  whole map.

- Procedural art pass: every species has its own low-poly model built in code, animated on
  the GPU (swimming, swaying, pulsing, crawling). Schools of anchovy, sardines and krill;
  glowing lanternfish, krill and vent mouths.
- A sculpted seafloor replaces the block pillars, with rocky slopes, boulders and layered
  cliffs at the map edge. Sunlight caustics, light shafts, marine snow, and a blue fade
  with depth. Vents get smoking chimneys; seeps get methane-ice mounds.
- Six new languages: Korean, Simplified Chinese, Spanish, Arabic (right to left), Brazilian
  Portuguese and Hindi. Pick one on the main menu; the game starts in the system language.
- Bundled Noto fonts, so accented Latin, Hangul, Chinese, Arabic and Devanagari all render.
- Installers: an MSI for Windows, a universal DMG for macOS, and .deb and .rpm packages for
  Linux, alongside the existing archives. The game has an app icon and a Start menu / app menu
  entry.
- The game finds its assets wherever an installer puts them (`POSEIDON_ASSETS_DIR` overrides).

## [0.1.0] - 2026-12-13

First playable build.

- Five starting branches: hydrothermal vents, cold seeps, open ocean, kelp forest, coral reef.
- 49 species from tier 1 producers to tier 4 predators. Species arrive when their food is
  plentiful, then must stay above a minimum viable population to settle.
- Four powers: Earth-shake, Stir the currents, Seed the waters, Raise the seabed.
- 17 of Olympus's challenges, which pay Glory.
- Seasons, storms and heat waves; a cool north and a warm south.
- Triton's feed, the codex of species facts, synthesized sound.
- Autosave every season, quicksave (F5) and quickload (F9).
