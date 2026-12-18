# Changelog

All notable changes to this project are listed here. Versions follow
[Semantic Versioning](https://semver.org/); before 1.0, a minor bump (0.x.0) may change save
files or balance.

## [Unreleased]

### Pacing
- **The sea runs at half the speed.** At 1x a tick now takes 8 seconds instead of 4, so a moon
  phase lasts 8 seconds, a season about 1 minute 45 seconds, and a year about 7 minutes. The
  order of moons and seasons, power durations, cooldowns, warnings, and Glory all count ticks,
  so they keep their balance and simply take twice as long on the clock. Use 3x, 10x, or 30x to
  skip quiet stretches.
- The season bar and the countdown rings round active powers now run down smoothly between
  ticks instead of jumping.

## [0.6.0] - 2026-12-18

Five new languages, and more fixes for phones: map layers show on Adreno phones, the codex
fits on a phone screen, and the god offering panel answers your taps.

### Languages
- The game now speaks **French, Bengali, Russian, Urdu, and Indonesian**, for 13 languages in
  all. Pick one in Settings. These are new translations that native speakers haven't reviewed
  yet, so some lines may read oddly.
- Urdu shows in Naskh style for now.

### Phones and tablets
- The codex fits on phone screens: on short screens the header and tabs take one line, the
  endgame cards fold to their title and progress, and everything below scrolls as one page.
- The codex keeps your place in its lists when you pick a species or a new one settles,
  instead of jumping back to the top.
- Map layers finally show on phones with Qualcomm Adreno graphics (such as the Galaxy S24
  Ultra), and they stay see-through. The same fix brings back flow arrows and other
  see-through effects on those phones.
- Scrolling a panel no longer zooms the sea when your finger lifts over another panel.

### Fixed
- The god offering panel's X and Offer buttons work while a god is plotting a meddle. Before,
  taps were often lost, mostly on phones and at fast game speeds. A successful offering now
  closes the panel.
- A challenge world's status line shows its progress numbers again instead of raw
  placeholders.

## [0.5.2] - 2026-12-17

A small patch for phones and for dead zone warnings: map layers draw on more phones, two
fingers spin the sea, and settings fit small screens.

### Phones and tablets
- Sliding two fingers sideways now spins the sea, like dragging with the right mouse button.
  Each two-finger gesture locks to one move (spin, tilt, or pinch zoom) once it starts, so
  pinching no longer tips or turns the camera by accident.
- The settings screen fits on phone screens: the page under the tabs scrolls, and on short
  screens the tabs sit in one row you can slide sideways.

### Fixed
- Map layers show their colours on phones whose graphics chip drew nothing for them (seen on a
  Galaxy S24 Ultra). The sea's haze now clears while a layer is on instead.
- Dragging a scrolling panel (like Triton's log) keeps scrolling it when the finger slides off
  the panel, instead of zooming the sea.
- Dead zones only form under a dying bloom with animals below it to suffocate, so you no
  longer get warnings (and hints to Stir the currents) over empty shallow corners or bare vent
  floors.
- Needs bubbles for twilight species no longer sit over shallow water they can't live in.

## [0.5.1] - 2026-12-17

A touch-screen patch: powers are easier to aim on phones and tablets, and the interface fits
on phone screens.

### Phones and tablets
- Using a power now takes two steps: tap the sea to **place** it, drag it into position, then
  press the check button (it shows the Glory cost) to cast. The X stops aiming. A click with a
  mouse still casts right away.
- The zone tooltip and outline no longer follow along while you pan, pinch, twist, or tilt
  the sea.
- Tapping a map layer in the Layers menu switches it on again. A tap on the top bar or a menu
  no longer also picks the zone of sea underneath it.
- The top bar fits on phone screens: it folds labels, chips, and buttons one step at a time
  as space runs out, down to a single speed button that cycles 1x, 3x, 10x, and 30x. Photo
  mode and Hide interface are also in the game menu now.
- On short screens the challenge card folds to its title and progress (tap to unfold), and
  the log filters fold into one chip, leaving room for the log.
- Needs bubbles and god labels no longer cover the top bar, and the game menu scrolls when
  the screen is too short for it.

### Fixed
- On wide desktop windows, the top bar no longer runs past the right edge.

## [0.5.0] - 2026-12-16

The sea now needs Poseidon: an untended sea stops gaining life, trouble comes with a warning,
and powers combine. Every power shows its work on the sea for as long as it lasts. Currents
carry heat, species arrive one by one, life finds new vents, and each species card says how
it's doing, in headcounts for animals. Android players get an APK with every release.

### The sea needs you
- Every power **tends** the zones it touches for 4 seasons, marked with gold edges on the map
  and a "Tended" chip on the zone card. New species only settle near tended water, so a sea
  left alone gains no new life.
- **Heat waves** are announced a season ahead, and stirring the currents now cools the surface.
- **Dead zones** can form in summer and autumn under the water with the most sinking debris.
  A pulsing pink ring warns of one a season ahead. Once it lands, animals below the surface
  slowly suffocate until something mixes the water: a stir, a tide, or a storm.
- **Combos:** stir during a spring tide for double the mixing (Tidal churn), seed into
  storm-churned water for extra iron and silica (Storm bloom), or stir across a whale song to
  make it last another season (Travelling song). Each one writes a line in the log.
- **Needs bubbles** float over the sea where species are scouting for a home: waiting for
  tended water, short of food, or on their way. Where a power would help, the bubble offers it.

### Powers you can see working
- A power stays on screen until it wears off: a tint over its area, a moving pattern that says
  what it does, and a countdown ring. Aeolus's winds draw drifting arrows.
- A label over the area shows how plankton or grazers there have changed since the power landed.
- Stir, Seed, Spring tide, and Aeolus briefly switch on the nutrient or iron map layer, unless
  you already have a layer on.
- Rest the cursor on a power (or press and hold it on a touch screen) for a tooltip with its
  cost, what it does, and what to aim it at.

### Ocean currents carry heat, and you can see them
- Currents now move warm and cold water, not just nutrients and plankton. The gyre carries warm
  water north up the east side and cool water south down the west, and the difference fades as
  the water trades heat with the air. Sea ice soaks up both.
- Storms, wind, tides, and Stir the currents bring cold water up from below, so a stirred patch
  cools for a while.
- Three new map layers: **Currents** (arrows drift with the current over water that is warmer
  or colder than usual), **Rising and sinking water**, and **Currents in 3D** (arrows travel
  through the whole water column, coloured by temperature). With reduced motion on, the arrows
  stand still.

### Species arrive and settle one by one
- New species no longer turn up, or settle in, all at once when a season ends. Each species is
  weighed every few seconds on its own beat, and settles a season at a time counted from the
  day it arrived.
- Each species has its own appetite: some come when their food is still thin, some wait for
  plenty. A richer patch draws a species in faster (up to twice as fast as a bare-enough one),
  and a lean spell sets it back by how lean it is.

### Life reaches new vents
- Vents, seeps, and whale falls that open far from existing life now get colonized. Microbes
  arrive within about a season, and animals follow tier by tier, a little later the farther
  they have to travel. Triton notes each move in the log ("found a new home").
- Vent heat no longer stacks. A zone takes the heat of its hottest vent instead of the sum, so
  a tight cluster of vents no longer cooks everything but archaea and Pompeii worms. Sulfide
  still adds up, so a cluster feeds more life than a lone vent.

### See why creatures thrive or crash
- The species drawer has a **How it's doing** card: which way the species is heading and how
  fast, the main thing holding it back, last season's growth against its losses (eaten by whom,
  old age, crowding, too cold, too warm, or suffocated), and a meter for each need (sunlight or
  chemicals, each nutrient or food, warmth, room, safety from eaters, and breeding season).
  Triton suggests a fix where he has one.
- Triton warns in the log when a settled species is on course to crash within a few seasons,
  and the crash entry now says why.
- A new **Good home** map layer shows where the picked species would do well right now.
- Zone cards say which species are growing or shrinking.
- **Animals are counted by head:** "Population 69k (needs 79k to stay)". Plants, plankton, and
  microbes show how much of the sea they cover instead ("2.7× the amount it needs to stay").

### See the picked species in the sea
- While a species card is open (or its Species or Good home map layer is on), its creatures
  glow teal, every other creature dims, and a ring marks each nearby zone where it lives, at the
  depth it is most common. Closing the card puts the sea back. The glow is steady with reduced
  motion, sky blue with the colour-safe palette, and the rest dims further with high contrast.
  Photo mode leaves it out.

### Gods and the poles
- Gods now visit lively water instead of empty ocean, and come more often to a busy sea.
- Selene's copepod prank is now a moonlight snub.
- Polar sea ice looks like real pack ice: thick, ragged floes with snow on top and open leads
  between them. Frozen zones say "Iced over".

### Smoother and lighter
- The game runs at 60 frames a second by default instead of as fast as the screen allows.
- **Save power when paused or in the background:** 30 fps while paused with no input, 20 while
  another window has focus, and 10 while minimized. Any input brings the full rate back at once.
- A new Graphics switch uses a laptop's power-saving graphics chip (after a restart).
- The season and moon label in the top bar keeps a fixed width, so the chips beside it no
  longer jump.

### Text
- Lists in the English text, species facts, and challenges now use the Oxford comma.
- The title screen has a shorter, livelier intro line in every language.

### Installing
- **Android:** every release now includes an APK for Android 12 and newer phones, tablets, and
  Chromebooks.
- On Windows, the game's .exe, its taskbar button, and its window now show the Sea Keeper
  trident instead of a blank icon.
- On Linux, docks and app switchers show the trident for the running game, and the icon comes
  in more sizes.

## [0.4.0] - 2026-12-15

A new place to start, the polar seas, plus four strange animals for the deep. Triton now
teaches new players, the sea has a soundtrack, all twelve gods visit (and get pranked), and
Olympus prints a newspaper about you. Share a sea with a friend by its code, or play today's
sea. Mods are in, and a Steam build is ready.

### Polar seas and the deep
- **Polar seas**, a new starting branch with its own food chain up to the top: ice algae,
  *Phaeocystis*, Arctic copepods, ice amphipods, Arctic clams, Arctic cod, ringed seals,
  belugas, narwhals, walruses, bowhead whales, polar bears and Greenland sharks. Orcas hunt
  belugas and narwhals too.
- Sea ice freezes over the coldest water and dims the light below it, winters bring polar
  night, and freezing water stirs nutrients up from below.
- A new endgame, **Crown of ice**: a bowhead whale, a polar bear and a narwhal or beluga.
  Plus three goals and three achievements.
- Four deep-water species for the open ocean's midnight zone: the bristlemouth (the most
  numerous vertebrate on Earth), the vampire squid, the anglerfish and the stoplight loosejaw.
- Real beluga and bowhead whale calls, recorded off Alaska, and two pieces of polar music.
- Big animals now wait for the tier below on their own route, so whales no longer turn up
  early because something settled on a different branch.

### Added

- **The Olympus Gazette.** Olympus's own newspaper reports on your sea once a year, never
  kindly: who moved in, who died out, which god got pranked most and who struck back, plus a
  quote of the year, the weather, Glory markets and the classifieds. An "Extra! Extra!" card
  offers each new issue (switch it off in Key moments); every past issue can be read again from
  the game menu or the World history screen. In all eight languages.
- **Daily and shared seas.** Every sea now has a 12-letter sea code. Play today's sea (the same
  for everyone, new each day at midnight UTC), or type or paste a friend's code to start the
  very same sea. These seas start without laurels and are scored on the Glory earned in their
  first 10 years. Copy a sea's code from Worlds and saves or the game menu.
  A sea made with mods that change the game's data gets four more characters, a fingerprint of
  that data, and typing a code warns you when your mods don't match the ones it was made with.
- A soundtrack, synthesized on the game's ancient Greek instruments: water organ chords, lyre
  and aulos, with a frame drum only when trouble comes. A title theme, two pieces for each
  biome in its own Greek mode, and two uneasy pieces for when species die out or a god meddles.
  Pieces are spaced out with long quiet gaps. New Music volume slider; captions mark the music.
- The rest of Olympus visits: Aeolus, Proteus, Athena, Hermes, Aphrodite and Apollo, each with
  pranks to fall for and a revenge of their own. Nineteen new pranks in all, every one on a true fact.
- Two new reef species, the snapping shrimp and the pearlfish.
- **Learn with Triton**: a guided practice sea on the title screen. Triton walks new players
  through the camera, the food chain in the Codex, using a power, letting time run, and
  helping the first newcomers settle, waiting for each step and making the button it talks
  about glow. Works with a controller, in all eight languages, can be left at any step, and is
  never saved. First-time players see it first.

- **Mods.** Drop a mod into the `mods` folder to change the game's data (species, goals,
  gods and pranks, achievements), add or override translations, or swap sounds and icons.
  The new Settings > Mods page turns them on and off and sets their order.
- The six new gods have their own icons.

### Phones and tablets
- Touch controls: tap to click, drag to pan, pinch to zoom, twist to turn. The game now
  builds for iPhone, iPad and Android. These builds aren't in the downloads yet.

### Steam
- Ready for Steam: a Steam build with Steam achievements (the same 42, and anything you
  already earned carries over), the Steam overlay pausing the sea while it's open, and the
  game language you picked in Steam. Steam keeps that build up to date, so it has no
  in-game updater. The other downloads don't change.

## [0.3.0] - 2026-12-13

The whole food chain is here: whales, dolphins, great whites and orcas, four endgames to win,
and whale falls. The gods visit and play pranks back, there are achievements, photo mode,
controller support, world stats and an eighth language. From this version on, **the game
updates itself**: 0.3.0 is the last one you need to download by hand.

The software is now called Sea Keeper everywhere (you are still Poseidon in the game): the
Windows installer, `Sea Keeper.app`, the Linux menu entry, and the `sea-keeper` command.
Installing replaces an older Poseidon install, and your settings move to a new `sea-keeper`
folder the first time you start the game.

### The top of the food chain
- 16 tier 5 and 6 species: giant squid, northern elephant seals, swordfish, mahi-mahi and
  California sea lions; then sperm whales, Cuvier's beaked whales, blue and humpback whales,
  common and bottlenose dolphins, shortfin makos, blue sharks, great whites, tiger sharks and
  orcas. Each has its own model and swimming style (whales and dolphins beat their flukes up
  and down) and a true, silly codex fact. Whales, seals and deep squid dive to feed.
- Big animals wait their turn: a tier 5 or 6 species only comes once a species of the tier
  below has settled somewhere.
- Four endgames, each won by having certain apex animals settled at once: Abyssal hunter,
  Ocean giant, Coastal ruler and, hardest, Wolves of the sea. Winning one pays Glory with a
  word from Zeus, and the game carries on. The codex tracks all four.
- Whale falls: whales that die sink and feed the seafloor for years, from scavengers to a
  bone reef.
- A new start, the whale fall, unlocks once a whale has settled in any game. It opens on a
  carcass on the abyssal plain with six new species, from bone-eating Osedax worms to the
  sleeper shark.
- Laurels: every endgame you've ever won adds starting Glory to new games.
- The sea bunny (*Jorunna parva*) and the reef sponges it eats join the reef, in white,
  yellow, orange and a rare green.
- From tier 4 up, the codex shows each animal in every branch tab of its route.

### Powers and balance
- Seven new powers that unlock as the sea fills up: Halcyon days (winter storm shield),
  Spring tide (new or full moon only), Serpentine vent (weak but never dies), Shrug the shelf
  (an undersea mudslide that feeds the deep), Aeolus's winds (pick which half of the map
  upwells for a year), Triton's conch (reef song that draws founders twice as fast) and Ask
  Proteus (foretells next season). Raise the seabed now unlocks at tier 3.
- Each start has its own challenges, so kelp, reef, seep and open ocean players no longer get
  stuck behind vent goals. Met challenges count even before they're shown.
- Playing well now matters: tier 3 comes sooner when you tend your sea and later when you
  don't. Vent life no longer collapses every few years.
- New challenges: Big game (any tier 5), Leviathan (any tier 6), Psst, Peace offering and
  Prank war.
- A moon phase clock in the top bar; Zeus's weather is rolled a season ahead.

### Olympus drops by
- Zeus, Hades, Helios, Selene, Demeter and Hephaestus visit when something they care about
  happens. A settled creature nearby may scheme behind the god; give the okay and the prank
  plays for a little Glory. Fourteen pranks, each built on a true animal fact, collect in a
  new Book of Pranks in the codex. Ask Proteus also foretells visitors.
- Gods hold grudges. Each prank fills the victim's meter on the new Olympus group in the top
  bar. A full meter means a meddle a season later on the pranksters' home: harmless, and often
  helpful (Zeus's lightning fertilizes the water, Hephaestus's hammer can crack open a new
  vent). Tap a god and offer 25 Glory to call it off.

### Worlds, saves and achievements
- The title screen has New game (name your sea, then choose where life begins), Continue and
  Worlds and saves (load, rename and delete). Each world keeps its newest three autosaves, a
  quicksave (F5/F9) and any saves you make from the new in-game menu (Esc).
- Autosave runs on a timer you choose (off, or every 1 to 30 minutes; 5 by default) and no
  longer stutters on big maps.
- 33 achievements, earned across every world, with a toast when you get one and their own
  screen from the main menu and the codex.
- Key moments: the first time something big happens (a new tier, your first whale, a whale
  fall, a challenge, a new power), the game pauses and the camera flies there. Each kind can
  be turned off in Settings.
- World stats and history: graphs of each tier's biomass, species and Glory over the years,
  beside a timeline of the world's story. Click an entry to jump to that species or zone.

### Photo mode
- Press P or the camera button: the sea pauses, the interface hides and the camera flies
  free. Eight filters, depth of field, water clarity, field of view and more. Photos save to
  `Pictures/Sea Keeper`. F12 takes a screenshot at any time.
- Hide the HUD any time with the eye button or H.

### The map and the interface
- A Sunlight map layer that shows how much light reaches each depth, and weather-map colours
  (blue to red) for every layer.
- Text is a little bigger everywhere.
- The power bar stays on one row: once the cards stop fitting, it switches to tiles with
  a name plate above them.
- The interface fits small screens: the title screen scrolls, the top bar drops labels before
  buttons, and Triton's log folds away like the drawer.

### Controls
- Controller support. The left stick moves a cursor that works everywhere the mouse does,
  A clicks, B goes back, Start opens the menu, the right stick pans or scrolls and the
  triggers zoom. Rebind any button in Settings > Controls.
- New keys you can bind: tilt the camera (T/G), step through powers (, and .), change speed
  (=), open the drawer (Tab) and the codex (K). Any key can be cleared.

### Settings and accessibility
- Accessibility: a colour-blind safe palette, captions for sounds and animal calls, reduced
  motion and a high-contrast interface.
- Audio channels: Master, Ambient sea, Sea life and Sound effects, plus mute in the
  background.
- A Graphics page with Low, Medium and High presets, render resolution, smooth edges, glow,
  marine snow, light shafts, draw distance, haze and a frame rate limit.
- Greek (Ελληνικά), the eighth language, with the gods under their Greek names. It awaits a
  native speaker's review.
- Credits and about, from the title screen: the game's version, its creator, the NOAA
  hydrophone recordings, the fonts and every open-source library it's built on.

### Sound
- New NOAA hydrophone recordings: dolphin whistles, sperm whale clicks, orca calls and blue
  whale calls (sped up 8x so you can hear them). Sea lions and elephant seals bark. Whale songs
  wait until whales actually live in your sea.

### Updates, crashes and privacy
- The game checks for new versions at start and offers them on the title screen. Nothing
  downloads or installs until you say so, and every download is checked against its SHA-256.
  Turn checks off in Settings > General.
- If the game crashes it saves a plain-text report in a `crashes` folder next to your saves
  and tells you where on the next launch.
- Optional crash reports and anonymous play statistics. The game asks once; both start off
  and nothing is sent unless you turn them on. Change your mind on the Privacy page.
- Each release lists `SHA256SUMS` for every download.

### Fixed
- Clicking a button on the title screen could crash the game.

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
