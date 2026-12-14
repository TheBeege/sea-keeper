# Sea Keeper on Steam

How the Steam build differs, how to build and test it, and what to set up in Steamworks.
Store page text is in [steam-store-page.md](steam-store-page.md).

## What the Steam build does

The Steam build is the same game with the `steam` Cargo feature on and the `updater` feature
off:

```sh
cargo build --release -p sea-keeper --no-default-features --features steam
```

- **No in-game updater.** Steam updates the game. The updater code isn't even compiled in, and
  the build ships an `install-kind` file reading `steam` as a second lock.
- **Launches through Steam.** A release build with an app id compiled in that is started
  outside Steam (double-clicking the exe) asks Steam to start it and quits. Debug builds never
  do this.
- **Achievements.** Every achievement in `assets/data/achievements.ron` is mirrored to Steam
  with its `id` as the Steam API name. The local `achievements.ron` stays the source of truth:
  on every start the game pushes everything already earned, so Steam catches up on anything
  earned offline or before the Steam release.
- **Overlay pause.** Opening the Steam overlay (Shift+Tab) pauses the sea; closing it resumes,
  unless the player had already paused.
- **Language.** On first launch the game uses the language picked in the game's Steam
  properties if the game has it (Steam has no Hindi; Hindi players get their system language,
  or pick it in Settings). A language chosen in Settings always wins.
- Crash reports and play statistics work as in the other builds (still opt-in).
- If Steam isn't running, the game logs it and plays without Steam.

The code is `crates/game/src/steam.rs`, plus `crates/game/build.rs` (Linux: find
`libsteam_api.so` next to the executable). The Rust binding is the
[`steamworks`](https://crates.io/crates/steamworks) crate, which bundles Valve's redistributable
Steam API libraries, so no Steamworks SDK download is needed.

## The app id

The app id comes from `SEA_KEEPER_STEAM_APP_ID` at build time; set at run time it overrides
the built-in one. CI reads it from the repository's Actions **variable** `STEAM_APP_ID`. It isn't
a secret: it's in the store page's address.

Without an app id the game asks Steam which app it is. For testing, either set
`SEA_KEEPER_STEAM_APP_ID`, or put a `steam_appid.txt` with the id in the working directory.
With the Steam client running and the game in your library, then:

```sh
SEA_KEEPER_STEAM_APP_ID=<app id> cargo run -p sea-keeper --no-default-features --features steam
```

The log says `Steam connected (app …)` or why it couldn't. Valve's test app 480 (Spacewar)
works for checking the overlay, but its achievements have other names.

## Depots and builds

The release workflow (`.github/workflows/release.yml`) has a `steam` job that builds one
folder per depot and keeps them as workflow artifacts:

| Artifact | Contents | Launch option (Steamworks > Installation > General) |
| --- | --- | --- |
| `steam-windows` | `sea-keeper.exe`, `steam_api64.dll`, `assets/`, docs | Executable `sea-keeper.exe`, OS Windows |
| `steam-macos` | `Sea Keeper.app` (universal: Apple silicon + Intel, `libsteam_api.dylib` inside) | Executable `Sea Keeper.app`, OS macOS |
| `steam-linux` | `sea-keeper`, `libsteam_api.so`, `assets/`, docs | Executable `sea-keeper`, OS Linux + SteamOS |

The Linux build is compiled inside Valve's Steam Runtime 3 "sniper" SDK container. In
Steamworks, set the Linux launch option's runtime to **Steam Linux Runtime 3.0 (sniper)**
(Installation > Linux Runtime), so it runs the same on every distro and on the Steam Deck.

### Uploading

The `steam-upload` job sends the three depots to Steam with
[game-ci/steam-deploy](https://github.com/game-ci/steam-deploy) and sets the build live on the
`beta` branch. It runs when a GitHub release is published, or from Actions > Release > Run
workflow with **steam_upload** ticked (pick the branch there too). It only runs once
`STEAM_APP_ID` exists. Setting a build live on the default branch, which is what players get,
stays a click in Steamworks (Builds page), on purpose.

It needs, in the repository's Settings > Secrets and variables > Actions:

| Name | Kind | What |
| --- | --- | --- |
| `STEAM_APP_ID` | variable | The game's app id |
| `STEAM_DEPOT_WINDOWS` | variable | Depot id for Windows (usually app id + 1) |
| `STEAM_DEPOT_MACOS` | variable | Depot id for macOS |
| `STEAM_DEPOT_LINUX` | variable | Depot id for Linux |
| `STEAM_USERNAME` | secret | A separate Steam account used only for uploading builds |
| `STEAM_CONFIG_VDF` | secret | That account's logged-in `config.vdf`, base64 |

For the builder account: make a new Steam account, add it in Steamworks (Users & Permissions)
with only "Edit App Metadata" and "Publish App Changes To Steam" for this app, turn on Steam
Guard by **email** (not the mobile app), then log in once with `steamcmd +login <name>`, enter
the emailed code, and run `base64 -w0 ~/Steam/config/config.vdf` (on macOS
`base64 -i ~/Library/Application\ Support/Steam/config/config.vdf`). The output is
`STEAM_CONFIG_VDF`. If uploads later fail on login, the saved login expired: repeat this.

## Steamworks settings

### Achievements

Steamworks > Stats & Achievements > Achievements: add one per row below. **API Name** must match
exactly; display name and description are the English text. None are hidden. Every achievement
needs two 256x256 icons (earned, and a grey "not yet" version). Then **Publish** the changes
(Publish tab), or the game can't unlock them. `python3 tools/steam_achievements.py` prints this
table again from `assets/data/achievements.ron`.

<!-- steam-achievements:start -->
| API Name | Display name | Description |
| --- | --- | --- |
| `first_settler` | Something stuck | Settle your first species. |
| `first_challenge` | Olympus takes note | Finish one of Olympus's challenges. |
| `first_power` | Wet trident | Use a power. |
| `all_powers` | Full arsenal | Unlock every power in one game. |
| `tier_2` | Grazers | Settle a tier 2 animal. |
| `tier_3` | Hunters | Settle a tier 3 predator. |
| `tier_4` | Big fish | Settle a tier 4 animal. |
| `tier_5` | Giants stir | Settle a tier 5 animal. |
| `tier_6` | Top of the chain | Settle a tier 6 animal. |
| `vents_tier_3` | Fire below | Reach tier 3 in a game started at the vents. |
| `seeps_tier_3` | Cold comfort | Reach tier 3 in a game started at the cold seeps. |
| `ocean_tier_3` | Blue yonder | Reach tier 3 in a game started in the open ocean. |
| `kelp_tier_3` | Forest keeper | Reach tier 3 in a game started in the kelp forest. |
| `reef_tier_3` | Reef builder | Reach tier 3 in a game started on the coral reef. |
| `polar_tier_3` | Thin ice | Reach tier 3 in a game started in the polar seas. |
| `whalefall_osedax` | Bone eaters | Settle Osedax worms in a game started on a whale fall. |
| `species_25` | Field notes | Settle 25 different species across all your games. |
| `species_all` | Complete codex | Settle every species at least once. |
| `settled_15` | Busy waters | Have 15 species settled at once. |
| `settled_30` | Teeming | Have 30 species settled at once. |
| `year_10` | A decade at sea | Reach year 10 in one world. |
| `year_50` | Half a century | Reach year 50 in one world. |
| `endgame_abyssal_hunter` | Lord of the deep | Win the Abyssal hunter endgame. |
| `endgame_ocean_giant` | Lord of the open sea | Win the Ocean giant endgame. |
| `endgame_coastal_ruler` | Lord of the coast | Win the Coastal ruler endgame. |
| `endgame_orca_capstone` | The orca's sea | Win the Wolves of the sea endgame. |
| `endgame_ice_crown` | Lord of the ice | Win the Crown of ice endgame. |
| `all_laurels` | Crowned in laurels | Win every endgame. |
| `sea_bunny` | Hop to it | Settle the sea bunny. |
| `narwhal` | Unicorn of the sea | Settle narwhals. |
| `whale_fall_seen` | A gift from above | See a whale carcass reach the seafloor. |
| `seep_woken` | Wake the seep | Wake a cold seep with Earth-shake. |
| `vents_5` | Ring of fire | Have five vents open at once. |
| `comeback` | Second chance | Have a species that died out come back and settle again. |
| `prophecy` | Hold him fast | Hear a prophecy from Proteus. |
| `all_challenges` | Olympus runs dry | Finish every challenge for your start in one game. |
| `first_prank` | Psst | Give a creature the okay to prank a god. |
| `pranks_ten` | Repeat offenders | Pull ten different pranks, across all games. |
| `pranks_all` | The whole Book of Pranks | Pull every prank in the Book of Pranks. |
| `prank_every_god` | Nobody is safe | Prank every god that can be pranked, across all games. |
| `meddled` | Payback | Let a god's grudge boil over into a meddle. |
| `offering` | Peace offering | Calm an angry god with an offering. |
<!-- steam-achievements:end -->

Translated names and descriptions are in `assets/locales/<code>/main.ftl` as
`ach-<id>-title` and `ach-<id>-text`; Steamworks takes them per language on the same page.

Never rename or reuse an achievement id: Steam keys players' unlocks on it.

### Steam Cloud (no code needed)

Turn on Steam Auto-Cloud (App Admin > Steam Cloud) with a byte quota of about 200 MB and
1,000 files, and these root paths, so settings, achievements and worlds follow the player:

| OS | Root | Subdirectory | Pattern |
| --- | --- | --- | --- |
| Windows | `WinAppDataRoaming` | `sea-keeper` | `*.ron`, recursive |
| Windows | `WinAppDataRoaming` | `sea-keeper/saves` | `*`, recursive |
| macOS | `MacAppSupport` | `sea-keeper` | `*.ron`, recursive |
| macOS | `MacAppSupport` | `sea-keeper/saves` | `*`, recursive |
| Linux | `LinuxXdgConfigHome` | `sea-keeper` | `*.ron`, recursive |
| Linux | `LinuxXdgDataHome` | `sea-keeper/saves` | `*`, recursive |

Saves are `.bin` files under `saves/`; crash logs (`crashes/`) aren't matched, and photos live in the Pictures folder, so neither syncs. On Windows and
macOS settings and saves share one folder; on Linux they're split between `~/.config` and
`~/.local/share`. Add root overrides if Steamworks asks for one set of paths per OS.

### Steam Deck

The game already plays with a controller (left stick moves a cursor, see the README), so it can
go in for Deck Verified once it's live. Set the default controller configuration to
**Gamepad** (Steam Input > Default configuration), and check that the text is readable at
1280x800 with interface size raised in Settings.

### Other store settings

- Supported languages: English, Korean, Simplified Chinese, Spanish (Spain and Latin America),
  Arabic, Portuguese (Brazil), Greek: interface and subtitles. Hindi isn't a Steam store
  language, so mention it in the description.
- Controller support: full.
- System requirements: see the store page draft.
