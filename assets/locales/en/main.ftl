# Poseidon: English (base language).
#
# Species names and facts, and Olympus's challenges, live in assets/data/*.ron in English.
# Other languages translate them here with these ids:
#   species-<id>, species-<id>-fact, goal-<id>-title, goal-<id>-text, goal-<id>-done

## Language picker

language-name = English

## Main menu

menu-title = POSEIDON
menu-intro = The sea is empty and Olympus is laughing. You can't command a single fish, but you can shake the seafloor, stir the currents and seed the water. Build the conditions, and life will come.
menu-controls =
    Right-drag rotate  |  wheel zoom  |  { $pan } pan  |  { $updown } up/down  |  { $turn } turn
    { $powers } powers  |  Esc cancel  |  { $pause } pause  |  { $speed } speed  |  { $overlay } overlay  |  { $slice } depth slice  |  { $saveload } save/load  |  { $mute } mute
menu-continue = Continue where you left off

## Starting branches (menu buttons)

start-vents = Vents
start-seeps = Cold seeps
start-open = Open ocean
start-kelp = Kelp forest
start-reef = Coral reef

## Map size (new-game menu)

map-size = Map size
map-size-classic = Classic
map-size-medium = Medium
map-size-large = Large
map-size-huge = Huge
map-specs = Recommended: { $cores }-core processor, { $ram } GB memory, { $gpu }.
map-gpu-integrated = integrated graphics
map-gpu-dedicated = GTX 1060, RX 580 or Apple M1 class graphics
map-specs-note = Estimates. Bigger maps mostly need a faster processor.

## Codex tabs (short)

tab-vents = Vents
tab-seeps = Seeps
tab-open = Open ocean
tab-kelp = Kelp
tab-reef = Reef

## Branch names inside sentences

branch-vents = vents
branch-seeps = cold seeps
branch-open = open ocean
branch-kelp = kelp forest
branch-reef = coral reef

## HUD

hud-challenges = Olympus's challenges
hud-feed = Triton's feed
hud-codex = Codex
btn-pause = Pause
btn-overlay = Overlay
btn-shallower = Shallower
btn-deeper = Deeper
speed-mult = { $mult }x
top-paused = PAUSED
top-status = Glory { $glory }   |   { $season }, year { $year }   |   { $speed }   |   Overlay: { $overlay }   |   View from: { $band }   |   Established { $settled }/{ $total }
top-aiming = Aiming { $power }: click a column (Esc cancels)

## Seasons

season-spring = Spring
season-summer = Summer
season-autumn = Autumn
season-winter = Winter

## Depth bands

band-sunlit = Sunlit
band-twilight = Twilight
band-midnight = Midnight
band-abyss = Abyss
band-seafloor = Seafloor
view-surface = surface
view-twilight = twilight
view-midnight = midnight
view-abyss = abyss

## Overlays

overlay-off = off
overlay-nitrate = nitrate
overlay-iron = iron
overlay-silica = silica
overlay-sulfide = sulfide
overlay-temperature = temperature
overlay-species = selected species

## Powers

power-earth-shake = Earth-shake
power-stir-currents = Stir the currents
power-seed-waters = Seed the waters
power-raise-seabed = Raise the seabed
power-button = { $key } { $name } ({ $cost } Glory)
power-button-cooldown =
    { $key } { $name } ({ $cost })
    { $weeks ->
        [one] ready in { $weeks } week
       *[other] ready in { $weeks } weeks
    }
power-help-earth-shake = Earth-shake: raise the seafloor and crack open a hydrothermal vent, or seal one by aiming at it. Vents feed chemosynthetic life for decades, then fade. Real vents cluster along mid-ocean ridges, so try near the ridge. Shake a pale mound on the western slope instead to wake a cold seep: slow methane that never runs out.
power-help-stir-currents = Stir the currents: boost upwelling in a 5x5 patch for two seasons. Cold, rich deep water rises to the light, and plankton follow. On the shallow coast it feeds the kelp.
power-help-seed-waters = Seed the waters: sprinkle iron and silica, like volcanic ash or desert dust, on a 3x3 patch. Diatoms need both, and iron is the missing ingredient in much of the real ocean.
power-help-raise-seabed = Raise the seabed: lift the seafloor to half its depth (neighbors by a quarter). Expensive, but it makes new shallows where kelp, coral and otters can move in. Shallow banks are some of the richest fishing grounds on Earth.

## Why a power failed

cant-do = Triton: Can't do that, lord. { $reason }.
err-not-enough-glory = Not enough Glory ({ $have } of { $need })
err-cooldown =
    { $ticks ->
        [one] Still recharging ({ $ticks } week left)
       *[other] Still recharging ({ $ticks } weeks left)
    }
err-out-of-bounds = That column is outside the map
err-no-sunlit-water = Seeding only works where there is sunlit water
err-already-shallow = The seabed here is already as high as Poseidon will raise it

## Olympus's challenges

goals-all-done = All challenges done. Olympus is out of ideas, and frankly a bit jealous.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = locked
state-eligible = could arrive
state-establishing = settling in
state-established = established
state-cooldown = left, may return
codex-entry = { $mark } T{ $tier } { $name }
info-species-header = { $name } (tier { $tier }, { $branch }): { $state }
info-biomass = Biomass { $biomass } (needs { $mvp } to stay)
info-scouts = Scouts: { $count } of { $needed } good seasons. Best patch has { $percent }% of the food they want.
info-settling = Settling in: { $count } of { $needed } seasons above { $mvp }.
info-eats = Eats: { $food }
info-eaten-by = Eaten by: { $eaters }
info-nobody-yet = nobody yet
info-lives-in = Lives in: { $bands }, { $low } to { $high } °C
info-on-vent = , on a vent
info-near-vent =
    { $zones ->
        [one] , within { $zones } zone of a vent
       *[other] , within { $zones } zones of a vent
    }
info-fact = Actually true: { $fact }
list-sep = ,{" "}
food-producer = { $energy } plus nutrients
food-symbiont = sulfide, through bacteria living inside it
energy-light = Light
energy-sulfide = Sulfide
energy-methane = Methane

## Zone inspector

zone-header = Zone ({ $x }, { $y }), depth { $depth } m
zone-active-vent = , ACTIVE VENT
zone-layer = { $band }: { $temp } °C, N { $n }, Fe { $fe }, Si { $si }, H2S { $h2s }{ $methane }. { $life }
zone-empty = empty
info-help =
    Hover a zone to inspect it, or pick a species below.

    Codex marks: # settled, + settling in, ? could arrive, x left (may return), . locked.

## Saves

save-done = Saved. Even gods like a checkpoint.
save-failed = Could not save: { $error }
load-done = Loaded. The sea remembers.
load-failed = Could not load: { $error }
load-none = No quicksave yet. Press { $key } to save.
welcome-back = Welcome back, Lord. The sea kept going without you, mostly.

## Triton's feed

opening-vents = Triton: Lord, the sea is empty and Olympus is laughing. At least the vent on the ridge is warm, and the bacteria have moved in.
opening-seeps = Triton: Lord, the sea is empty and Olympus is laughing. Down on the slope, natural gas is leaking out of the mud, and the microbes are eating it. Slow, steady, and it smells like rotten eggs. Home!
opening-open = Triton: Lord, the sea is empty and Olympus is laughing. A little sunlight, a few diatoms. It's a start.
opening-kelp = Triton: Lord, the sea is empty and Olympus is laughing. But the coast is cool and rocky, and the kelp has taken hold. Mind the urchins.
opening-reef = Triton: Lord, the sea is empty and Olympus is laughing. Down south the water is warm and clear, and the corals have moved in. Watch for heat waves, and for starfish with ambitions.
feed-season = { $season }, year { $year }. { $flavor }
flavor-spring = Persephone is back. Expect a plankton bloom.
flavor-summer = Summer. Helios is at full strength and the surface water goes still.
flavor-autumn = Persephone heads back down. The water starts to mix again.
flavor-winter = Winter. Demeter is sulking, storms are stirring the deep.
feed-arrived = Triton blows the conch: { $species } spotted! Keep them fed until they settle in.
feed-established = { $species } have made themselves at home. Olympus is mildly impressed.
feed-failed = The { $species } gave up and left. Something was missing: food, warmth, or room.
feed-collapsed = { $species } are crashing. Zeus is laughing so hard he dropped a thunderbolt.
feed-recolonizing = We've lost every last { $species }. They may come back if the food does.
feed-vent-opened = The earth shakes, and a new vent starts belching sulfide. Lovely.
feed-seep-woken = The slope shudders and the mud cracks. Natural gas starts to seep out, slowly, the way it will for thousands of years. Patience, Lord.
feed-vent-sealed = You sealed a vent. Its residents are not thrilled.
feed-vent-waning = Lord, a vent is wheezing. Shall we shake loose a fresh one nearby?
feed-vent-died = A vent has gone cold. Its tubeworms will not last long.
feed-storm = Your brother is throwing lightning at our plankton again. (A storm stirs the water.)
feed-heatwave = Helios is showing off. A marine heat wave this summer; the anchovies are sweating.
feed-goal-done = Challenge done: { $title } (+{ $reward } Glory). { $line }
feed-stir = The currents churn. Deep nutrients rise toward the light.
feed-seed = Iron and silica rain down. The diatoms send their thanks.
feed-raise = The seabed heaves upward. Somewhere a confused flatfish is suddenly in the sunshine.

## Settings screen

settings-title = Settings
settings-open = Settings
settings-done = Done
settings-reset-tab = Reset this page
settings-on = On
settings-off = Off
settings-tab-general = General
settings-tab-audio = Audio
settings-tab-display = Display
settings-tab-controls = Controls
settings-general-language = Language
settings-general-autosave = Autosave every season
settings-general-where = Settings are saved to:
settings-audio-master = Master volume
settings-audio-music = Ambient sea
settings-audio-effects = Sound effects
settings-audio-mute = Mute everything
settings-display-mode = Window mode
settings-display-windowed = Windowed
settings-display-borderless = Borderless fullscreen
settings-display-fullscreen = Fullscreen
settings-display-resolution = Window size
settings-display-resolution-note = Window size applies in windowed mode.
settings-display-vsync = Vertical sync
settings-display-ui-scale = Interface size
settings-camera-rotate = Camera turn speed
settings-camera-zoom = Camera zoom speed
settings-camera-pan = Camera pan speed
settings-camera-invert = Invert vertical drag
settings-controls-press = Press a key...
settings-controls-help =
    Click a key, then press the new one (Esc cancels). A key already in use swaps places.
    Fixed: right-drag rotate, wheel zoom, middle-drag pan, Shift+click keeps aiming, Esc cancels or opens settings.
action-pan-forward = Pan forward
action-pan-back = Pan back
action-pan-left = Pan left
action-pan-right = Pan right
action-rise = Camera up
action-sink = Camera down
action-turn-left = Turn left
action-turn-right = Turn right
action-center = Center on zone
action-power-1 = Earth-shake
action-power-2 = Stir the currents
action-power-3 = Seed the waters
action-power-4 = Raise the seabed
action-pause = Pause
action-speed-1 = Speed 1x
action-speed-3 = Speed 3x
action-speed-10 = Speed 10x
action-speed-30 = Speed 30x
action-overlay = Cycle overlay
action-shallower = View shallower
action-deeper = View deeper
action-quicksave = Quicksave
action-quickload = Quickload
action-mute = Mute
key-space = Space

## New powers: names, help, errors, feed lines

power-halcyon-days = Halcyon days
power-spring-tide = Spring tide
power-serpentine-vent = Serpentine vent
power-shrug-shelf = Shrug the shelf
power-aeolus-winds = Aeolus's winds
power-tritons-conch = Triton's conch
power-proteus = Ask Proteus
power-help-halcyon-days = Halcyon days (winter only): no storms in a 7x7 patch for a season. In the myth, Aeolus calmed the winds for 14 days around the winter solstice so his daughter Alcyone, turned into a kingfisher, could nest on the sea. Use it to shelter kelp and fragile newcomers.
power-help-spring-tide = Spring tide (new or full moon only): strong tidal mixing on the shallow shelf in a 7x7 patch for two weeks, and a little in deep water. At new and full moon the sun and moon pull in line, and the sun's tide, about half the moon's, adds to it. Watch the moon in the top bar.
power-help-serpentine-vent = Serpentine vent: open a cool, alkaline vent with no magma, where seawater reacts with mantle rock. It gives about a third of a black smoker's output, but it never dies. The real Lost City field has been venting for over 120,000 years, and its biggest chimney is named Poseidon.
power-help-shrug-shelf = Shrug the shelf: aim at a shelf edge to send an undersea mudslide downslope. Most of the detritus there, and half the seafloor life, pours into the deepest neighbor as food for scavengers. In 1929 one off Newfoundland ran at 60 to 100 km/h and snapped 12 transatlantic cables.
power-help-aeolus-winds = Aeolus's winds: click the half of the map that should upwell. For a year the wind pushes surface water offshore there, and deep, rich water rises to replace it, as off California and Peru. The other half gets less.
power-help-tritons-conch = Triton's conch: Triton plays the sound of a healthy reef over a 5x5 patch for two seasons. Founders count good seasons there twice as fast. Playing reef recordings over damaged reefs really did double the number of fish that arrived.
power-help-proteus = Ask Proteus: the old man of the sea, who herds Poseidon's seals, must tell the truth if you hold on through his shape-shifting. He foretells next season's storms and heat waves, vents about to die, and which founders are one good season away.
err-locked = That power isn't unlocked yet
err-wrong-season = That only works in { $season }
err-needs-spring-tide = That only works at new or full moon
err-no-slope = There's no deeper water next door for the mud to slide into
err-vent-here = There is already a vent here
moon-new = New moon (spring tide)
moon-waxing = Waxing moon
moon-full = Full moon (spring tide)
moon-waning = Waning moon
feed-halcyon = The wind drops. Somewhere a kingfisher builds a nest on the open sea, which is not how kingfishers work, but it is a myth.
feed-spring-tide = The sun and moon pull together. The tide floods the shelf and churns it from top to bottom.
feed-shrug = The shelf edge gives way. A river of mud thunders downslope, and the scavengers below set the table.
feed-aeolus = Aeolus opens his bag of winds. One coast will upwell all year; the other will sulk.
feed-conch = Triton blows the conch. It sounds like snapping shrimp and grumbling fish, which to a larva means home.
feed-power-unlocked = New power: { $name }. { $line }
unlock-line-raise = The seabed itself is yours to lift now.
unlock-line-halcyon = Aeolus is impressed you used three powers without breaking anything. He lends you calm winter seas.
unlock-line-spring-tide = Selene has noticed how much you stir. She will line up the moon for you.
unlock-line-serpentine = You've learned the slow way to make a vent: add seawater to mantle rock and wait.
unlock-line-shrug = Something down deep wants mud. You can oblige.
unlock-line-aeolus = Ten species settled. Aeolus will lend you the prevailing wind, a year at a time.
unlock-line-conch = Triton found a new conch. Giant triton shells make the best ones, and the snails eat crown-of-thorns starfish too.
unlock-line-proteus = Proteus has decided your sea is worth watching. Hold on tight and he'll tell you the future.
feed-prophecy = Proteus, after being a lion, a snake and a leopard: "{ $lines }"
prophecy-no-storms = No storms next season.
prophecy-storms =
    { $count ->
        [one] A storm next season.
       *[other] { $count } storms next season.
    }
prophecy-heatwave = A heat wave is coming.
prophecy-vents =
    { $count ->
        [one] One vent will die within two seasons.
       *[other] { $count } vents will die within two seasons.
    }
prophecy-arrivals = Almost here: { $species }.
action-power-5 = Halcyon days
action-power-6 = Spring tide
action-power-7 = Serpentine vent
action-power-8 = Shrug the shelf
action-power-9 = Aeolus's winds
action-power-10 = Triton's conch
action-power-11 = Ask Proteus
