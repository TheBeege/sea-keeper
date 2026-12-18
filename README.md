# Sea Keeper

An ocean ecosystem sim. You are Poseidon. You can't command a single fish, but you can shake the
seafloor, stir the currents and seed the water. Build the conditions, and life will come.

Scientifically accurate, mildly ridiculous. Rust + Bevy 0.20 (wgpu: Vulkan, Metal, DX12, WebGPU).

![screenshot](docs/art-vents.png)

## Install

Each [release](https://github.com/TheBeege/sea-keeper/releases) has:

- **Windows:** `sea-keeper-<version>-windows-x64.msi`, or a `.zip` to run without installing.
- **macOS:** `sea-keeper-<version>-macos-universal.dmg` (Apple silicon and Intel), or `.tar.gz`
  archives per chip.
- **Linux:** `sea-keeper_<version>-1_amd64.deb` (Debian, Ubuntu), `sea-keeper-<version>-1.x86_64.rpm`
  (Fedora, openSUSE), or a `.tar.gz` for any distro with glibc 2.35+. Needs Vulkan drivers.

The installers aren't code-signed yet, so Windows SmartScreen asks you to confirm ("More info",
then "Run anyway"), and macOS blocks the first launch until you choose "Open Anyway" in
System Settings > Privacy & Security. The release workflow is ready to sign them once the
signing accounts exist: see [docs/code-signing.md](docs/code-signing.md).

The game looks for its `assets` folder next to the executable, in `../Resources/assets` (macOS
app), in `../share/sea-keeper/assets` (Linux packages), or in the working directory.
`SEA_KEEPER_ASSETS_DIR` overrides all of these. Saves go to the user data folder
(`SEA_KEEPER_SAVE_DIR` overrides).

## Run

```sh
cargo run --release -p sea-keeper        # the game
cargo test --release -p sim            # sim tests
cargo run --release -p sim-cli -- --years 30 --start vents --check   # headless balance check
```

Linux needs: `libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config`.

## Languages

English, 한국어 (Korean), 简体中文 (Simplified Chinese), Español, العربية (Arabic), Português
(Brazilian), हिन्दी (Hindi), Ελληνικά (Greek), Français (French), বাংলা (Bengali), Русский (Russian),
اردو (Urdu), and Bahasa Indonesia (Indonesian). Pick one with the buttons at the bottom of the main menu or on the
General page of Settings; the choice is saved in `settings.ron`. On first run the game follows the
system language, and `SEA_KEEPER_LANG=ko` overrides both.

Text lives in [Fluent](https://projectfluent.org/) files in `assets/locales/<code>/main.ftl`, with
English as the base and fallback. Species names and facts and Olympus's challenges stay in English
in `assets/data/*.ron` and are translated in Fluent as `species-<id>`, `species-<id>-fact` and
`goal-<id>-title`/`-text`/`-done`. Bevy's text stack (Parley) shapes Arabic and Urdu right to left with
joined letters, and Hindi and Bengali with proper conjuncts; the bundled Noto fonts in `assets/fonts`
are the full character sets (built by `tools/subset_fonts.py`, see `assets/fonts/README.md`), so
any text, including names typed through an IME, has glyphs. `cargo test -p sea-keeper` checks that
every language has every message and that the fonts have a glyph for every character.

### Why these languages

The game ships in the top ten languages by total speakers (native and second-language speakers
together), plus Korean, because the developer lives in Korea, and Greek, because the game is
built on Greek mythology. The two sources we checked disagree on one place:
Encyclopædia Britannica's list of the most spoken languages (based on older Ethnologue figures)
has Russian in its top ten, while
[Ethnologue 2026](https://en.wikipedia.org/wiki/List_of_languages_by_total_number_of_speakers)
has Indonesian in its place and Russian at eleventh. So the game covers both lists: English, Mandarin Chinese,
Hindi, Spanish, Arabic, French, Bengali, Portuguese, Indonesian, Urdu, and Russian. Every
translation besides English was written by Claude and is waiting for review by native speakers.

## Controls

Right-drag rotate, wheel zoom, WASD pan, R/F up/down, Q/E turn, T/G tilt, middle-drag pan, C center on zone.
1-4 pick a power (, and . step through them), left-click a zone to use it (Shift keeps aiming), Esc cancels.
Space pause, 8/9/0/- = 1x/3x/10x/30x (= steps through them), O cycles overlays, [ ] depth slice,
Tab opens or closes the drawer, K the codex, F5/F9 quicksave/load, M mute.
Esc (when not aiming) opens the game menu: resume, save, load one of this world's saves,
Settings (where every key above can be rebound or cleared), or save and quit to the title screen.

### Controller

Any controller the system sees works at once, menus included. The left stick moves a cursor
that acts as the mouse (push it into a screen edge to pan), A clicks, B goes back and Start
opens the menu. The right stick pans the camera, or scrolls the panel under the cursor, and
LT/RT zoom. By default the D-pad turns and tilts, LB/RB step through the powers, X centers
on the zone, Y opens the drawer, Back pauses, L3 cycles overlays and R3 changes speed. Every
one of those, and any other action, can be rebound on Settings > Controls > Controller,
which also has cursor speed and a stick swap.

## Photo mode

P (or the camera button in the top bar) pauses the sea, hides the interface and gives you a free
camera: WASD to fly, R/F up and down, Shift to go faster, right-drag to look around, the wheel to
glide forward. Click the sea to focus there. The panel at the bottom sets a filter (natural,
vivid, warm, cool, noir, faded, abyss, glow), depth of field, focus, water clarity (fog),
brightness, field of view, tilt and the cutaway. H (the hide-HUD key) hides the panel; Space, Enter or Take photo
saves a PNG; Esc or Leave puts the camera back where it was. F12 takes a photo at any time,
interface and all.

Photos are saved as `sea-keeper-0001.png` and up in `Pictures/Sea Keeper` (your Pictures folder
on Windows, macOS and Linux; `SEA_KEEPER_PHOTO_DIR` overrides it). Open folder in the panel
shows them.

## Settings

Settings (title screen, or the game menu) has volume for master, the ambient sea and sound effects;
window mode (windowed, borderless, fullscreen), window size, vsync and interface size; camera
turn/zoom/pan speed and inverted drag; key bindings; and how often to autosave (off, or every 1 to 30 minutes of play; 5 by default). Opening it
pauses the sim. Changes apply at once and are saved to `settings.ron` in your config folder
(`~/.config/sea-keeper` on Linux, `~/Library/Application Support/sea-keeper` on macOS,
`%APPDATA%\sea-keeper` on Windows; `SEA_KEEPER_CONFIG_DIR` overrides it).

## Mods

Mods add species, challenges, god pranks and translations, change the game's numbers, or replace
sounds and icons. Each mod is a folder with a `mod.ron` in the `mods` folder next to
`settings.ron` (`SEA_KEEPER_MODS_DIR` overrides it). Settings > Mods lists them, switches them on
and off, sets their load order, and opens the folder; changes apply on the next start. See
[docs/modding](docs/modding/README.md) for the format and an example mod.

## Updates

From 0.3.0 the game looks for a newer release when it starts (Settings > General has "Check
for updates" to turn that off, and "Check now"). It reads `latest.json` from the newest
GitHub release, which the Release workflow writes with each file's size and SHA-256. A newer
version shows a card on the title screen; nothing downloads until you pick Download, and
nothing installs until you pick Install and restart. Downloads go to your cache folder and are
thrown away unless the size and checksum match.

How it installs depends on how you installed the game (an `install-kind` file in the assets
folder, written by the packaging, says which):

- **Windows installer:** runs the new `.msi` (Windows asks for permission), then restarts.
- **macOS app:** swaps in the app from the new `.dmg`, then restarts. If the app runs from
  the disk image or from Downloads without being moved, it opens the new disk image for you
  to drag over instead.
- **Linux `.deb`/`.rpm`:** asks for your password through `pkexec` and installs with
  `apt-get`, `dnf`, `zypper` or `rpm`. Without `pkexec` it shows the command to run.
- **Archives (`.zip`, `.tar.gz`):** swaps the new files into the game's folder, then restarts.
- **Built from source:** points you at the releases page.

Store builds turn updates off: build with `--no-default-features` (drops the `updater`
feature and all its network code) or ship an `install-kind` file reading `steam`. The Steam
build is `--no-default-features --features steam`; see [docs/steam.md](docs/steam.md).
`SEA_KEEPER_NO_UPDATES=1` also turns checks off. For testing, `SEA_KEEPER_UPDATE_URL` points at
another `latest.json` (its files sit next to it; plain `http://` only on localhost) and
`SEA_KEEPER_INSTALL_KIND` overrides the install kind.

## Worlds and saves

Each new game is a world, named on the New game page. A world keeps its saves: autosaves
(the newest three, on the interval set in Settings and on quitting to the title), one
quicksave (F5, loaded with F9) and as many saves from the game menu as you like. The title
screen's Continue loads the newest save in any world; Worlds and saves lists every world to
load, rename or delete. Saves live in `saves/worlds/<world>/` in your data folder
(`~/.local/share/sea-keeper` on Linux; `SEA_KEEPER_SAVE_DIR` overrides `saves/`). An
`autosave.bin` or `quicksave.bin` from before worlds existed is moved into a world the first
time the game starts.

## Crash logs and privacy

If the game crashes, it saves a crash log in a `crashes` folder next to your saves; please
attach it to a bug report. Sending crash reports and anonymous play statistics is optional and
off until you say yes; see [docs/crash-reports-and-analytics.md](docs/crash-reports-and-analytics.md)
for exactly what is sent and how a build is set up to send it.

## Stats and history

The chart button in the top bar (also in the in-game menu and the codex) opens the world's
history: biomass over time for each tier and each tier's species, Glory in hand and earned
per season, and a timeline of the world's big moments. The history is kept by the sim
(`crates/sim/src/history.rs`), sampled once a season, and saved with the world.

## Layout

- `crates/sim`: headless, deterministic simulation (no Bevy). Population dynamics, nutrients,
  vents, seasons, arrival/establishment rules, Glory, powers, saves.
- `crates/sim-cli`: runs the sim for N years, prints stats, CSV, balance checks.
- `crates/game`: the Bevy client (camera, rendering, UI, Triton's feed).
- `assets/locales/*/main.ftl`: all player-facing text, one folder per language.
- `packaging/`: installer files (WiX for the MSI, the macOS app bundle and DMG script, the
  Linux desktop entry) and the app icon from `tools/gen_icon.py`. The `.deb` and `.rpm` are
  described in `crates/game/Cargo.toml`.
- `assets/data/*.ron`: all species and tuning data. `species.mvp.ron` is generated by
  `tools/gen_species.py`.

## MVP status

Five starting branches (hydrothermal vents, cold seeps, open ocean, kelp forest, coral reef),
tiers T0-T4, 49 species, 4 powers (earth-shake, stir currents, seed the waters, and the costly
raise the seabed), 17 of Olympus's challenges
(optional goals that pay Glory), sound that grows with the reef (Greek instruments and real
hydrophone recordings), and worlds with any number of saves (see below). The map runs from a cool north (kelp) to a warm south (coral), with a mid-ocean ridge
for vents in between. It is 96x96 zones by default; the new-game menu offers 24x24 (the
classic map the balance checks run on), 48x48, 96x96 and 128x128. Run
`cargo run --release -p sim --example bench_map -- DATA_DIR` to time a tick on any size.

Pacing at 1x (one tick = 8 s, one season = 104 s, a year about 7 minutes): first settlers after
about 8 minutes, first tier-2 species around 20 minutes, first tier-3 species after 70-120 minutes
(the reef is the hardest branch), tier 4 (Humboldt squid, bluefin tuna, leatherback turtle,
grenadier, harbor seal, blacktip reef shark) after several hours of tending. The 3x, 10x and 30x
speeds are there to skip the quiet stretches. The real-time pace is one number,
`seconds_per_tick` in `assets/data/world.ron`; the balance counts ticks and seasons.
Founders judge the best local patch (5x5 zones), and higher tiers need longer runs of
good seasons (3/3/6/32/40). All of it is tunable in `assets/data/world.ron`.

Tending pays off:
- Diatoms grow fast but need rich water, so stirring and seeding a patch tips it from
  coccolithophores to diatoms, which feeds krill and fish.
- The kelp coast lives on coastal upwelling. Left alone, urchins graze it into an urchin barren;
  keep it fed until otters or sheephead arrive and the trophic cascade holds the urchins down.
- Reefs are warm, clear and touchy: heat waves bleach the shallowest, hottest corals, and
  crown-of-thorns starfish boom and bust until giant tritons or humphead wrasse arrive.
- Cold seeps on the western slope leak methane forever but slowly. They sleep until you
  earth-shake one (or start there); methane-eating archaea then make the sulfide that feeds
  seep tubeworms and clams, while seep mussels eat the methane directly.
- Raise the seabed (150 Glory) lifts a zone to half its depth: new shallows for kelp and coral,
  and somewhere to spend late-game Glory.
- Without a player the sea settles about 18-22 of 49 species; with steady tending about 31-38.

## Art

Everything you see is built in code at startup; there are no model or texture files.
`crates/game/src/art/` holds a small mesh builder, body plans (fish, crabs, stars, shells,
jellies, worms) and one recipe per species in `species.rs`. A single material, `SeaMaterial`
(`art/sea.wesl`), animates creatures on the GPU (swimming waves, swaying kelp and plumes,
pulsing jellies, waving arms, falling marine snow), adds bioluminescent glow, sunlight
caustics, and a blue fade with depth. The seafloor is one faceted heightfield that keeps each
zone's sim depth as a plateau.

| | |
|---|---|
| ![seeps](docs/art-seeps.png) | ![ocean](docs/art-ocean.png) |
| ![gallery](docs/art-gallery-1.png) | ![gallery](docs/art-gallery-2.png) |

For art work, the game can render screenshots on its own:

```sh
SEA_KEEPER_START=vents SEA_KEEPER_GALLERY=1 SEA_KEEPER_HIDE_UI=1 \
  SEA_KEEPER_SHOT="gallery.png@400,-3,0,0,0.5,40" cargo run --release -p sea-keeper
```

See `crates/game/src/devshot.rs` for the other switches (`SEA_KEEPER_SEASONS`,
`SEA_KEEPER_SHOWCASE`, `SEA_KEEPER_FOCUS_SPECIES`, several shots in one run).

## Download

Builds for Windows, macOS (Apple silicon and Intel) and Linux are on the
[Releases page](https://github.com/TheBeege/sea-keeper/releases). Unpack and run `sea-keeper`,
keeping the `assets` folder next to it. Saves go to your user data folder
(`~/.local/share/sea-keeper/saves` on Linux, `~/Library/Application Support/sea-keeper/saves` on
macOS, `%APPDATA%\sea-keeper\saves` on Windows).

Each release also has `SHA256SUMS`; check a download with
`sha256sum -c SHA256SUMS --ignore-missing`.

Before 0.3.0 the game was installed as Poseidon (`poseidon`). Installing Sea Keeper replaces
it (the MSI upgrades it in place; the `.deb` and `.rpm` replace the `poseidon` package), and on
first launch the game moves settings and saves from the old `poseidon` folders to the new
`sea-keeper` ones. The old `POSEIDON_*` environment variables still work.

## Releasing

1. Bump `version` in the root `Cargo.toml` (all crates share it) and run `cargo check` so
   `Cargo.lock` follows.
2. Move the notes under `## [Unreleased]` in `CHANGELOG.md` to a new `## [x.y.z] - date` section.
3. Commit and push, then on GitHub choose Releases, Draft a new release, create the tag
   `vX.Y.Z` on `main`, and publish.

The Release workflow then checks that the tag matches the version, builds every platform,
attaches the downloads plus `SHA256SUMS` and `latest.json` (the updater's manifest, from
`tools/release_manifest.py`), and adds the changelog section to the release notes. Players on
0.3.0 or later are offered the release as soon as it is published, so publish only builds
you're happy to ship.

Instead of step 3, you can run Actions > Release > Run workflow on `main` with "publish"
ticked. It creates the tag and the release itself, so a Claude session can start it.

## Contributing

Run `cargo fmt`, `cargo clippy` and `cargo test -p sim` before opening a PR. Balance changes go in
`assets/data/*.ron`; check them with `sim-cli --check` (see Run above).

## License

Licensed under the [MIT License](LICENSE).
