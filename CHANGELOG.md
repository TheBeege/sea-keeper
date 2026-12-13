# Changelog

All notable changes to this project are listed here. Versions follow
[Semantic Versioning](https://semver.org/); before 1.0, a minor bump (0.x.0) may change save
files or balance.

## [Unreleased]

- Controller support. The left stick moves an on-screen cursor that works everywhere the
  mouse does (menus, drawer, codex, settings, aiming powers), A clicks, B goes back, Start
  opens the menu, the right stick pans the camera or scrolls a panel, and the triggers zoom.
  The D-pad turns and tilts, LB/RB step through your powers, and X, Y, Back, L3 and R3 center
  on the zone, open the drawer, pause, cycle overlays and change speed. Settings > Controls
  has a new Controller view to rebind any action to a button, set the cursor speed and swap
  the sticks.
- New keys you can bind: tilt the camera (T/G), step through powers (, and .), change speed
  (=), open the drawer (Tab) and the codex (K). Any key can now be cleared with the x next to
  it. A new default key that you already use for something else starts unbound instead of
  doubling up.
- Credits and about. A link under the title screen's buttons opens a page with the game's
  version, its creator, Bryan "Beege" Berry, and its MIT license, plus credits for the NOAA
  SanctSound hydrophone recordings, the Noto fonts and the bubble sound model, and every
  open-source Rust crate the game is built on, grouped by license. The full license texts ship
  in `assets/credits/THIRD_PARTY_LICENSES.md`; `tools/gen_credits.sh` (cargo-about) rebuilds
  both after a dependency changes, and a test fails if the list falls out of date.
- Greek (Ελληνικά), the eighth language, with the gods under their Greek names. All-caps
  labels drop Greek accents, as Greek typesetting does. The translation is waiting for a
  native speaker's review.
- Audio settings split into Master, Ambient sea (the water's hum and distant calls), Sea life
  (the sounds of settled species) and Sound effects, plus Mute in the background. Your old
  ambient volume carries over.
- A new Graphics settings page: a Low, Medium or High quality preset, render resolution
  (50-100%, drawn smaller and stretched while text stays sharp), smooth edges (MSAA), glow,
  marine snow and light shafts, creature draw distance, creatures per zone, distance haze,
  a frame rate limit, and a lower frame rate while the game is in the background. Everything
  applies at once. High is the game's existing look and stays the default.
- Photo mode. Press P or the new camera button in the top bar: the sea pauses, the interface
  hides and the camera flies free (WASD, R/F, right-drag to look, wheel to glide, Shift for
  speed). Click the sea to focus. A panel sets the filter (eight looks), depth of field, focus,
  water clarity, brightness, field of view, tilt and cutaway; H hides it. Take photo saves a PNG
  to `Pictures/Sea Keeper`, and Open folder shows it. F12 saves a screenshot at any time. Both
  keys can be rebound in Settings.
- Gods hold grudges. Every prank fills the victim's grudge meter, shown on the top bar's
  new Olympus group. A full meter means the god plots a meddle: Triton warns you (and Proteus
  sees it coming), the target is marked on the map, and a season later it lands on the
  pranksters' home. Meddles are harmless and often backfire: Zeus's lightning fertilizes the
  water, Hades drags scraps down to the seafloor scavengers, Helios warms and Demeter chills
  the surface, Selene stirs a spring tide, and Hephaestus's hammer can crack open a new vent.
  Tap a god for its offering panel: 25 Glory calms it and calls the meddle off.
- New challenges (Psst, Peace offering, Prank war) and achievements (Repeat offenders, The
  whole Book of Pranks, Nobody is safe, Payback, Peace offering).
- Fixed: clicking any button on the title screen crashed the game.
- Accessibility settings (Settings, Accessibility): a colour-blind safe palette for the map
  layers, the log's event colours and species states; captions for sounds and animal calls;
  reduce motion (the camera cuts instead of gliding and power ripples hold still); and a
  high-contrast interface.
- Crash logs: if the game ever crashes, it saves a plain-text report (what went wrong, the
  game's version, your system and graphics card) in a `crashes` folder next to your saves, and
  tells you where it is on the next launch so you can attach it to a bug report. Settings has
  a new Privacy page with a button that opens the folder.
- Optional crash reports and anonymous play statistics. The first time you start the game it
  asks whether to send crash reports and a few anonymous facts about how games go (which start
  you pick, when each tier arrives, which powers you use, where you stop). Both start off and
  nothing is sent unless you turn them on; you can change your mind on the Privacy page.
  No names, files, world names or anything you type are ever sent.
- Updates: the game now checks for a new version when it starts and shows a card on the
  title screen when there is one. Download it from there, and when it's ready choose Install
  and restart: the Windows installer, macOS app, Linux packages and archives each update in
  their own way, and every download is checked against its SHA-256 before anything is
  installed. Nothing downloads or installs until you say so. Turn checks off, or check now,
  in Settings > General, which also shows the version you have. Because 0.2.0 had no
  updater, getting 0.3.0 itself is still a manual download; updates after that come to you.
- Each release now lists `SHA256SUMS` for every download.
- World stats and history: a new screen (the chart button in the top bar, the in-game menu
  or the codex) with graphs of each tier's biomass over the years, each tier's species, Glory
  in hand and Glory earned per season, with a crosshair that reads off every value. Beside
  them, a timeline of the world's story: every first arrival and settling, new tiers,
  collapses and species dying out, returns, challenges, new powers, endgames, the first
  whale fall, heat waves and vents going cold. Click an entry to see that species or zone.
  The history is saved with the world (saves are now version 11; version 10 saves still load
  and start their history from that point). It is sampled once a season and thins itself
  out on very long games, so saves stay small.
- Worlds and saves. The title screen now has New game (name your sea, then choose where life
  begins), Continue (the newest save anywhere) and Worlds and saves (every world with its
  saves: load, rename, delete). Each world keeps its newest three autosaves, a quicksave
  (F5/F9) and any number of saves made from the new in-game menu (Esc or the top bar's menu
  button), which also has Settings and Save and quit to title. Your old autosave and
  quicksave move into a world automatically.
- Autosave runs on a timer you choose in Settings (off, or every 1, 2, 5, 10, 15 or 30
  minutes of play; 5 by default) instead of every season, and writes on the simulation
  thread so big maps don't stutter. If you had turned autosave off, it stays off.
- Key moments: when something big happens for the first time (the first arrival or first
  settling in a new tier, your first whale, an animal an endgame needs, your first whale fall,
  a challenge done, a new power), the game pauses and the camera flies there, with a card saying
  what happened. Each kind can be turned on or off, along with the camera flight, on the new
  Key moments page in Settings. "Every new species" is there too, off by default.
- Achievements: 33 of them, earned across every world you play (getting started, each tier
  of the food chain, each start, the naturalist counts, thriving seas, the four endgames and
  a handful of moments like the sea bunny or a whale fall). A toast and a log line mark each
  one; the Achievements screen opens from the main menu and the codex. They are saved in
  their own `achievements.ron` next to the settings, apart from world saves, with stable ids
  ready to mirror to Steam later.
- Olympus drops by. Zeus, Hades, Helios, Selene, Demeter and Hephaestus visit the sea when
  something they care about happens (storms, whale falls, summer, the full moon, winter, a
  cracking seafloor). If one of your settled creatures lives nearby, it schemes behind the
  god; tap it to give the okay, Poseidon whispers "psst", and the prank plays for a little
  Glory. Fourteen pranks, each built on a true animal fact, collected in a new Book of
  Pranks tab in the codex that carries over between games. Ask Proteus also foretells
  visitors. Placeholder art for now. Saves from earlier versions can't be loaded.
- The installed app and its files are now called Sea Keeper too (you are still Poseidon in
  the game). The Windows installer, macOS app (`Sea Keeper.app`) and Linux app menu entry say
  Sea Keeper, and the command is `sea-keeper`. Downloads are named `sea-keeper-<version>-…`.
  Installing replaces an older Poseidon install: the MSI upgrades it in place, and the `.deb`
  and `.rpm` replace the `poseidon` package.
- Settings and saves move from the old `poseidon` folder to a `sea-keeper` folder the first
  time you start the game, so nothing is lost. `SEA_KEEPER_*` environment variables replace
  `POSEIDON_*`; the old names still work.
- Seven new powers that unlock as the sea fills up: Halcyon days (winter storm shield),
  Spring tide (new or full moon only), Serpentine vent (weak but never dies), Shrug the shelf
  (an undersea mudslide that feeds the deep), Aeolus's winds (pick which half of the map
  upwells for a year), Triton's conch (reef song that draws founders twice as fast) and Ask
  Proteus (foretells next season). Raise the seabed now unlocks at tier 3.
- A moon phase clock in the top bar; Zeus's weather is rolled a season ahead.
- The animals the whole game builds toward: 16 tier 5 and 6 species. Giant squid, northern
  elephant seals, swordfish, mahi-mahi and California sea lions; then sperm whales, Cuvier's
  beaked whales, blue and humpback whales, common and bottlenose dolphins, shortfin makos,
  blue sharks, great whites, tiger sharks and orcas. Each has its own model and swimming
  style (whales and dolphins beat their flukes up and down), a true and silly codex fact, and
  translations in all seven languages.
- Big animals wait their turn: a tier 5 or 6 species only comes once a species of the tier
  below has settled somewhere. Whales, seals and deep squid dive to feed in deeper water.
- From tier 4 up, the codex shows each animal in every branch tab of its route.
- New sounds from NOAA hydrophones: dolphin whistles, sperm whale clicks, orca calls and
  (sped up 8x, as real ones are mostly too low to hear) blue whale calls. Sea lions and
  elephant seals bark. Whale songs now wait until whales actually live in your sea.
- Two new challenges: Big game (any tier 5) and Leviathan (any tier 6).
- Saves from earlier versions can't be loaded (save version 6).

## [0.2.0] - 2026-12-13

The game is now called **Sea Keeper**. You are still Poseidon, and the installed app and its
command are still named `poseidon`. This release brings a much bigger sea, a new look, new
sound, six new languages and proper installers. Saves from 0.1.0 still load.

### A much bigger sea
- New games use a 96x96 map by default, 16 times the old area. Pick a size on the new-game
  menu: Classic 24x24, Medium 48x48, Large 96x96 or Huge 128x128, each with recommended specs
  (estimates for now).
- Bigger maps get a winding coast and ridge, islands and seamounts, and more cold seeps.
  Storms stay the same size, so a big sea sees more of them, and Triton points them out.
- The simulation runs on its own thread and is faster, so big maps don't stutter.
  Creatures are drawn in full near the camera, and the camera can pull back to see the
  whole map.

### A new interface
- A main menu with a card for each starting place. Vents is marked as the place to start.
- A top bar with Glory (and income per season), the season, settled species, speed buttons
  and quick access to layers, cutaway, codex and settings.
- A power bar that shows each power's cost, the Glory it needs or its recharge time.
  Powers now work the moment you click. A tip by the cursor says what the power will do
  there, or why it can't.
- The next challenge, with a progress bar. Triton's log with a colour and icon for each kind
  of event, filters, and "Show me" buttons that jump to the spot.
- A side drawer for the picked zone (each depth layer, chemical and organism) and the picked
  species (status, what it eats and what eats it, where it lives, a population chart and a
  true fact).
- A codex laid out by tier that lights up what a species eats and what eats it.
- Triton gives five short tips in your first game. You can skip them.
- The first challenge no longer completes itself at the start. It now needs a second species
  to settle.

### New art
- Every species has its own animated model: fish swim, kelp sways, jellies pulse and crabs
  crawl. Anchovy, sardines and krill move in schools, and lanternfish glow.
- A sculpted seafloor with rocky slopes, boulders and cliffs. Sunlight ripples, light shafts,
  marine snow and a blue fade with depth. Vents smoke and seeps grow methane-ice mounds.

### New sound
- Game sounds are played on modeled ancient Greek instruments: lyre, krotala, kymbala,
  tympanon and Triton's conch.
- The sea starts quiet and fills with life as species settle: the crackle of snapping shrimp,
  fish choruses, busy vents, passing schools, otters cracking shells and seals calling.
  Whales pass in the distance once tier 3 animals settle. Animal sounds are real NOAA
  hydrophone recordings (public domain).

### Settings
- A settings screen (from the menu, the top bar or Esc) for volume (master, sea and effects),
  window mode and size, vsync, interface size, camera speeds and inverted drag, key bindings
  for every control, and seasonal autosave. Changes apply at once and are remembered.

### Languages
- Six new languages: Korean, Simplified Chinese, Spanish, Arabic (right to left), Brazilian
  Portuguese and Hindi. Pick one on the main menu; the game starts in your system language.
- The translations were machine-made and haven't been checked by native speakers yet.
  Corrections are welcome as GitHub issues.

### Installers
- An MSI installer for Windows, a DMG for macOS (Apple silicon and Intel), and .deb and .rpm
  packages for Linux, next to the usual archives. The game has an app icon and a Start menu
  or app menu entry.
- The installers aren't signed yet, so Windows and macOS warn on first launch. The download
  notes below say how to get past that.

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
