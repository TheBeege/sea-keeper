# Sea Keeper: English (base language).
#
# Species names and facts, and Olympus's challenges, live in assets/data/*.ron in English.
# Other languages translate them here with these ids:
#   species-<id>, species-<id>-fact, goal-<id>-title, goal-<id>-text, goal-<id>-done

## Language picker

language-name = English

## Main menu

menu-kicker = POSEIDON
menu-title = SEA KEEPER
menu-choose = Choose where life begins
menu-suggested = Start here
branch-blurb-vents = Hot, black smoke on a mid-ocean ridge. Bacteria eat the sulfide, and tubeworms farm the bacteria.
branch-blurb-open = Sunlit blue water and drifting plankton. Stir up the deep and feed the bloom.
branch-blurb-kelp = A cool, rocky coast with an underwater forest. Keep the urchins in check.
branch-blurb-seeps = Natural gas leaks out of the mud on a slope. Slow, steady, and very smelly.
branch-blurb-reef = Warm, clear, and crowded. Corals build the city, and heat waves knock it down.
branch-energy = Runs on: { $energy }
branch-energy-vents = sulfide from the vents
branch-energy-open = sunlight
branch-energy-kelp = sunlight and upwelling
branch-energy-seeps = methane from the mud
branch-energy-reef = sunlight and warm water
difficulty-gentle = Gentle start
difficulty-steady = Steady
difficulty-hard = Tricky
menu-intro = The sea is empty, and Olympus is laughing. Let's fix both.
menu-controls =
    Right-drag rotate  |  wheel zoom  |  { $pan } pan  |  { $updown } up/down  |  { $turn } turn
    { $powers } powers  |  Esc cancel  |  { $pause } pause  |  { $speed } speed  |  { $overlay } overlay  |  { $slice } depth slice  |  { $saveload } save/load  |  { $mute } mute
menu-continue = Continue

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
map-gpu-dedicated = GTX 1060, RX 580, or Apple M1 class graphics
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

hud-codex = Codex
speed-mult = { $mult }x
top-glory = { $glory } Glory
top-glory-income = +{ $income } a season
top-season = { $season }, year { $year }
top-settled = { $count } species settled
top-settled-sub = { $arriving } settling in, { $could } could arrive
btn-layers = Layers
btn-cutaway = Cutaway
btn-cutaway-to = Cut to { $band }
power-cost = { $cost } Glory
power-needs = Needs { $cost } Glory
power-recharging =
    { $seasons ->
        [one] Back in { $seasons } season
       *[other] Back in { $seasons } seasons
    }
aim-title = { $power }
aim-click = Click to use it here (-{ $cost } Glory)
aim-cancel = Esc cancels. Hold Shift to keep aiming.
aim-place-touch = Drag the area to move it, then tap the check to use it here.
power-tip-click = Click to aim it, then click the sea.
power-tip-tap = Tap to aim it, tap the sea to place it, and tap the check to use it.
aim-look-earth-shake = Look for: the ridge down the middle, or a pale mound on the western slope.
aim-look-stir-currents = Look for: deep water next to shallow, sunlit water.
aim-look-seed-waters = Look for: sunlit water short on iron or silica (Layers shows it).
aim-look-raise-seabed = Look for: deep water you would like to turn into shallows.
cant-do-title = Can't do that, lord
hover-zone = Zone { $x }, { $y }
hover-zone-sub = { $depth } m deep, { $count } species living here
hover-click = Click to see this zone
legend-where = Showing the { $band } layer
legend-low = low
legend-high = high
legend-dark = dark
legend-full-sun = full sun
legend-light-note = Log scale. Algae need about 1% of surface sunlight.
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

layer-off = No layer
layer-nitrate = Nitrate (N)
layer-iron = Iron (Fe)
layer-silica = Silica (Si)
layer-sulfide = Sulfide (H2S)
layer-temperature = Temperature
layer-light = Sunlight
layer-species = Where the picked species lives

## Powers

power-earth-shake = Earth-shake
power-stir-currents = Stir the currents
power-seed-waters = Seed the waters
power-raise-seabed = Raise the seabed
power-help-earth-shake = Earth-shake: raise the seafloor and crack open a hydrothermal vent, or seal one by aiming at it. Vents feed chemosynthetic life for decades, then fade. Real vents cluster along mid-ocean ridges, so try near the ridge. Shake a pale mound on the western slope instead to wake a cold seep: slow methane that never runs out.
power-help-stir-currents = Stir the currents: boost upwelling in a 5x5 patch for two seasons. Cold, rich deep water rises to the light, and plankton follow. On the shallow coast it feeds the kelp.
power-help-seed-waters = Seed the waters: sprinkle iron and silica, like volcanic ash or desert dust, on a 3x3 patch. Diatoms need both, and iron is the missing ingredient in much of the real ocean.
power-help-raise-seabed = Raise the seabed: lift the seafloor to half its depth (neighbors by a quarter). Expensive, but it makes new shallows where kelp, coral, and otters can move in. Shallow banks are some of the richest fishing grounds on Earth.

## Why a power failed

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

challenge-next = Next challenge
challenge-progress = { $have } of { $need }
challenge-reward = +{ $reward } Glory
challenge-more =
    { $count ->
        [one] { $count } more challenge waiting
       *[other] { $count } more challenges waiting
    }
goals-all-done = All challenges done. Olympus is out of ideas, and frankly a bit jealous.
goal-line = * { $title } (+{ $reward }): { $text }

## Codex and species page

state-locked = locked
state-eligible = could arrive
state-establishing = settling in
state-established = established
state-cooldown = left, may return
info-nobody-yet = nobody yet
info-lives-in = Lives in: { $bands }, { $low } to { $high } °C
info-on-vent = , on a vent
info-near-vent =
    { $zones ->
        [one] , within { $zones } zone of a vent
       *[other] , within { $zones } zones of a vent
    }
list-sep = ,{" "}
tier-chip = T{ $tier }
type-producer = Sunlight producer
type-chemo = Chemosynthetic
type-symbiont = Symbiont host
type-grazer = Grazer
type-scavenger = Scavenger
type-predator = Predator
food-detritus = detritus (marine snow)
food-sulfide = sulfide
sp-scouting = Scouting: { $count } of { $needed } good seasons in a row
sp-settling = Settling in: { $count } of { $needed } seasons above { $mvp }
sp-settling-cover = Settling in: { $count } of { $needed } seasons with enough to stay
sp-cooldown =
    { $seasons ->
        [one] Gone for now. May try again in { $seasons } season.
       *[other] Gone for now. May try again in { $seasons } seasons.
    }
sp-locked = Its food has to settle in first.
sp-locked-tier = Big animals only come to a sea where a tier { $tier } species has already settled.
sp-population = Population { $count } (needs { $mvp } to stay)
sp-cover = { $times }× the amount it needs to stay
sp-food = Food:
sp-food-plenty = plenty ({ $percent }%)
sp-food-some = some ({ $percent }%)
sp-food-scarce = scarce ({ $percent }%)
sp-eats = Eats
sp-energy = { $energy } plus nutrients
sp-eaten-by = Eaten by
sp-history = Population, recent seasons
sp-fact = Actually true
sp-show-map = Show where it lives
codex-title = Codex
codex-sub = Every species in this sea, by tier. Pick one to see what it eats and what eats it.
codex-close = Close
codex-count = { $settled }/{ $total }
codex-eats = food of the picked one
codex-eaten-by = eats the picked one
codex-pick = Pick a species to see its details.
codex-details = Details in the side panel
drawer-zone = Zone
drawer-species = Species
drawer-pick-zone = Click a zone in the sea to see its water and life.
drawer-pick-species = Pick a species from a zone, the log, or the codex.
food-symbiont = sulfide, through bacteria living inside it
energy-light = Light
energy-sulfide = Sulfide
energy-methane = Methane

## Zone inspector

zone-empty = empty
zone-title = Zone { $x }, { $y }
zone-depth = { $depth } m deep
zone-chip-vent = Active vent
zone-chip-ice = Iced over
zone-chip-seep = Seep
zone-chip-seep-dormant = Dormant seep
zone-life-count = { $count } species
zone-temp = { $temp } °C
zone-light = { $percent }% light
zone-light-dark = no light
zone-water = Water
zone-life = Life
zone-count = animals
zone-cover = cover
chem-nitrate = Nitrate
chem-iron = Iron
chem-silica = Silica
chem-sulfide = Sulfide
chem-methane = Methane
level-trace = trace
level-low = low
level-medium = medium
level-rich = rich
level-plenty = plenty
## Saves

save-done = Saved. Even gods like a checkpoint.
save-failed = Could not save: { $error }
load-done = Loaded. The sea remembers.
load-failed = Could not load: { $error }
load-failed-mods = Could not load: { $error }. This world was made with these mods: { $wanted }. Loaded now: { $loaded }. Turn the same mods on in Settings, Mods, then restart.
load-none = No quicksave yet. Press { $key } to save.
welcome-back = Welcome back, Lord. The sea kept going without you, mostly.

## Triton's feed

opening-vents = Triton: Lord, the sea is empty and Olympus is laughing. At least the vent on the ridge is warm, and the bacteria have moved in.
opening-seeps = Triton: Lord, the sea is empty and Olympus is laughing. Down on the slope, natural gas is leaking out of the mud, and the microbes are eating it. Slow, steady, and it smells like rotten eggs. Home!
opening-open = Triton: Lord, the sea is empty and Olympus is laughing. A little sunlight, a few diatoms. It's a start.
opening-kelp = Triton: Lord, the sea is empty and Olympus is laughing. But the coast is cool and rocky, and the kelp has taken hold. Mind the urchins.
opening-reef = Triton: Lord, the sea is empty and Olympus is laughing. Down south the water is warm and clear, and the corals have moved in. Watch for heat waves, and for starfish with ambitions.
log-title = Triton's log
log-empty = Nothing here yet.
log-note = Triton
log-filter-all = All
log-filter-life = Life
log-filter-earth = Earth
log-filter-seasons = Seasons
log-filter-olympus = Olympus
log-filter-trouble = Trouble
log-when = { $season }, Y{ $year }
log-show-me = Show me
log-about = Species
log-season = { $season } begins
log-arrived = { $species } spotted
log-spread = { $species } found a new home
log-established = { $species } settled
log-failed = { $species } left
log-collapsed = { $species } crashing
log-recolonizing = { $species } gone
log-vent-opened = New vent
log-seep-woken = Seep awake
log-vent-sealed = Vent sealed
log-vent-waning = Vent fading
log-vent-died = Vent gone cold
log-storm = Storm
log-heatwave = Heat wave
log-goal = Challenge done: { $title } (+{ $reward })
log-stir = Currents stirred
log-seed = Waters seeded
log-raise = Seabed raised
guide-step = Triton's tips, { $n } of { $total }
guide-next = Next
guide-finish = Done
guide-skip = Skip the tips
guide-welcome-title = Welcome, Poseidon
guide-welcome-vents = Your sea starts at a warm vent on the ridge, where bacteria live on sulfide. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.
guide-welcome-open = Your sea starts in sunlit open water with a few diatoms. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.
guide-welcome-kelp = Your sea starts on a cool rocky coast where kelp has taken hold. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.
guide-welcome-seeps = Your sea starts on a slope where gas seeps from the mud and microbes eat it. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.
guide-welcome-reef = Your sea starts in warm southern water where corals have moved in. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.
guide-power-title = Use a power
guide-power = Pick a power in the bar below (or press its number key), then click the sea. The tip by your cursor says what it will do there and what it costs.
guide-speed-title = Let time run
guide-speed = Life moves in seasons. Speed time up to 3x or more with the buttons at the top right.
guide-scout-title = See who could come
guide-scout = Open the Codex, or click a species in the side panel, to see what food it needs before it will move in.
guide-done-title = The sea is yours
guide-done = Follow the next challenge at the top left. Triton's log tells you what happened, and Show me takes you there.
flavor-spring = Persephone is back. Expect a plankton bloom.
flavor-summer = Summer. Helios is at full strength and the surface water goes still.
flavor-autumn = Persephone heads back down. The water starts to mix again.
flavor-winter = Winter. Demeter is sulking, storms are stirring the deep.
feed-arrived = Triton blows the conch: { $species } spotted! Keep them fed until they settle in.
feed-spread = Carried on the deep currents, { $species } found a new home.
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
settings-general-autosave = Autosave
settings-general-where = Settings are saved to:
settings-audio-master = Master volume
settings-audio-music = Music
settings-audio-ambience = Ambient sea
settings-audio-effects = Sound effects
settings-audio-mute = Mute everything
settings-audio-life = Sea life
settings-audio-background = Mute in the background
settings-audio-note = Ambient sea is the hum of the water and distant calls. Sea life is the sound of the species that have settled in your sea.
settings-tab-graphics = Graphics
settings-graphics-preset = Quality
settings-graphics-low = Low
settings-graphics-medium = Medium
settings-graphics-high = High
settings-graphics-custom = Custom
settings-graphics-scale = Render resolution
settings-graphics-aa = Smooth edges
settings-graphics-bloom = Glow
settings-graphics-particles = Marine snow and light shafts
settings-graphics-distance = Creature draw distance
settings-graphics-crowds = Creatures per zone
settings-graphics-haze = Distance haze
settings-graphics-frame-cap = Frame rate limit
settings-graphics-unlimited = Unlimited
settings-graphics-fps = { $fps } fps
settings-graphics-background = Save power when paused or in the background
settings-graphics-power-gpu = Use the power-saving graphics chip
settings-graphics-power-note = On laptops with two graphics chips, the power-saving one uses less battery but draws fewer frames. This takes effect the next time you start Sea Keeper.
settings-graphics-note = Lower settings help slower computers. Below 100%, the sea is drawn at fewer pixels and stretched to fit, while text stays sharp.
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
    Fixed: right-drag rotate, wheel zoom, middle-drag pan, Shift+click keeps aiming, Esc cancels or opens the menu.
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
action-hide-hud = Hide the HUD
hud-hidden-hint = HUD hidden. Click or press a key to bring it back.
key-space = Space
action-tilt-up = Tilt up
action-tilt-down = Tilt down
action-prev-power = Previous power
action-next-power = Next power
action-cycle-speed = Change speed
action-drawer = Open/close drawer
action-codex = Codex
settings-controls-keyboard = Keyboard and mouse
settings-controls-controller = Controller
settings-controller-connected = Controller connected: { $name }
settings-controller-none = No controller found. Plug one in or pair it, and it works right away.
settings-controller-cursor = Cursor speed
settings-controller-swap = Swap sticks
settings-controller-layout =
    Left stick: cursor (push into an edge to pan)  |  Right stick: pan, or scroll a panel  |  LT/RT: zoom
    A: click  |  B: back  |  Start: menu
settings-controller-layout-swapped =
    Right stick: cursor (push into an edge to pan)  |  Left stick: pan, or scroll a panel  |  LT/RT: zoom
    A: click  |  B: back  |  Start: menu
settings-controller-press = Press a button...
settings-controller-help =
    Click an action, then press the new button (B cancels). A button already in use swaps places, and the × clears one.
    Names follow the Xbox layout: A = Cross, B = Circle, X = Square, Y = Triangle.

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
unlock-line-raise = The seabed itself is yours to lift now.
unlock-line-halcyon = Aeolus is impressed you used three powers without breaking anything. He lends you calm winter seas.
unlock-line-spring-tide = Selene has noticed how much you stir. She will line up the moon for you.
unlock-line-serpentine = You've learned the slow way to make a vent: add seawater to mantle rock and wait.
unlock-line-shrug = Something down deep wants mud. You can oblige.
unlock-line-aeolus = A predator with a face! Aeolus wants to see what it does with a stronger wind behind it. He will lend you the prevailing wind, a year at a time.
unlock-line-conch = Triton dug out his old conch. Now that animals live here, he can call more of them in with the sound of a busy reef.
unlock-line-proteus = Proteus has decided your sea is worth watching. Hold on tight and he'll tell you the future.
feed-prophecy = Proteus, after being a lion, a snake, and a leopard: "{ $lines }"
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
aim-look-halcyon-days = Look for: kelp or newcomers that a winter storm would wreck.
aim-look-spring-tide = Look for: shallow shelf water, at new or full moon.
aim-look-serpentine-vent = Look for: any deep seafloor without a vent. It is weak, so build near something that needs it.
aim-look-shrug-shelf = Look for: the edge where shallow shelf drops into deep water.
aim-look-aeolus-winds = Look for: the half of the map you want rich all year.
aim-look-tritons-conch = Look for: the patch where you want founders to arrive.
aim-look-proteus = Look for: anywhere. He sees the whole sea.
log-halcyon = Halcyon days
log-spring-tide = Spring tide
log-shrug = The shelf slid
log-aeolus = Aeolus's winds blow
log-conch = Triton's conch
log-power-unlocked = New power: { $name }
log-prophecy = Proteus speaks

# Endgames and whale fall
start-whalefall = Whale fall
tab-whalefall = Whale fall
branch-whalefall = whale fall
branch-blurb-whalefall = A dead whale on the abyssal plain. Scavengers strip it, worms eat the bones, and the fat turns into a tiny vent.
branch-energy-whalefall = a whale carcass, then its sulfide
branch-locked-whalefall = Settle a whale in any game to unlock this start.
opening-whalefall = Triton: Lord, the sea is empty and Olympus is laughing. One of your whales has sunk to the abyssal plain, and the hagfish are already on their way. It will feed the deep for decades if you move quickly.
guide-welcome-whalefall = Your sea starts on a whale carcass on the deep seafloor. It feeds scavengers first, then bone eaters, then sulfide-loving mats, and one day it is only bones. Shake the ridge and wake the seeps before it runs out.
log-whalefall = A whale fall
feed-whalefall = A whale carcass has come to rest on the seafloor. Scavengers first, then bone worms, then decades of sulfide.
log-whalefall-unlocked = New start: Whale fall
feed-whalefall-unlocked = Your first whale has settled. From your next game on, you can start on a sunken whale.
log-endgame = Olympus concedes: { $title } (+{ $reward })
endgame-won = Won
triumph-kicker = Olympus concedes
triumph-reward = +{ $reward } Glory
triumph-laurels = { $count } of { $total } endgames won in this sea. Each is a laurel that adds starting Glory to every future game.
triumph-continue = Keep ruling
menu-laurels = Laurels: { $count } (+{ $glory } starting Glory)
log-laurels = Your laurels: { $count }, worth +{ $glory } starting Glory.

## Worlds and saves
menu-new-game = New game
menu-new-game-sub = Name a new sea and choose where life begins
menu-worlds = Worlds and saves
menu-worlds-sub = { $count ->
    [one] 1 world
   *[other] { $count } worlds
}
menu-back = Back
world-name = World name
world-name-placeholder = Click to name it, or leave it to the sea
world-name-default = { $start } { $n }
worlds-empty = No worlds yet. Start one and it will be kept here.
worlds-missing = That world is gone. It may have been deleted outside the game.
world-card-line = Played { $ago } · { $count ->
    [one] 1 save
   *[other] { $count } saves
}
world-detail-line = { $start } · { $size } map · begun { $ago }
world-rename = Rename
world-rename-done = Keep name
world-rename-cancel = Cancel
world-play = Play from the newest save
world-delete = Delete world
world-delete-confirm = Click again to delete it for good
world-saves = Saves
world-no-saves = No saves in this world.
save-kind-auto = Autosave
save-kind-quick = Quicksave
save-kind-manual = Saved
save-row-line = Saved { $ago } · { $glory } Glory
save-load = Load
save-delete-confirm = Delete?
delete-failed = Could not delete: { $error }
save-no-world = This sea isn't kept on disk, so it can't be saved.
autosave-failed-title = Autosave failed
time-just-now = just now
time-minutes-ago = { $n ->
    [one] 1 minute ago
   *[other] { $n } minutes ago
}
time-hours-ago = { $n ->
    [one] 1 hour ago
   *[other] { $n } hours ago
}
time-days-ago = { $n ->
    [one] 1 day ago
   *[other] { $n } days ago
}
settings-autosave-every = { $minutes ->
    [one] Every minute
   *[other] Every { $minutes } minutes
}
game-menu-unsaved = Unsaved sea
game-menu-resume = Resume
game-menu-save = Save game
game-menu-quit = Save and quit to title
game-menu-quit-unsaved = Quit to title
game-menu-quit-anyway = Quit without saving
game-menu-load = Load a save
## Key moments: the game pauses and the camera flies to big firsts.
settings-tab-moments = Key moments
settings-moments-intro = When something big happens for the first time, the game pauses and the camera flies there, so you never miss it.
settings-moments-enabled = Pause on key moments
settings-moments-zoom = Fly the camera there
settings-moments-new-tier = First arrival in a new tier
settings-moments-tier-settled = First species of a tier settles
settings-moments-first-whale = Your first whale
settings-moments-apex = An animal an endgame needs arrives
settings-moments-whale-fall = Your first whale fall
settings-moments-challenge = A challenge is done
settings-moments-power = A new power is ready
settings-moments-every-species = Every new species (busy)
moment-badge = Key moment · paused
moment-tier = Tier { $tier }
moment-new-tier = A new tier arrives
moment-tier-settled = Tier { $tier } takes hold
moment-first-whale = Your first whale!
moment-apex = A champion for Olympus
moment-whale-fall = Your first whale fall
moment-challenge = Olympus takes notice
moment-power = A new power stirs
moment-species = A new species
moment-carry-on = Carry on
moment-settings = Key moment settings

# Achievements
ach-unlocked = Achievement unlocked
ach-open = Achievements
ach-title = Achievements
ach-count = { $have } of { $total } earned, across all your worlds
ach-hidden = Keep playing to find out.

## Photo mode

action-photo-mode = Photo mode
action-take-photo = Take a photo
photo-title = Photo mode
photo-hint = { $pan } to move, { $updown } to rise and sink, Shift to go faster. Right-drag to look around, scroll to glide. Click the sea to focus. { $key } hides this panel.
photo-filter = Filter
photo-filter-natural = Natural
photo-filter-vivid = Vivid
photo-filter-warm = Warm
photo-filter-cool = Cool
photo-filter-noir = Noir
photo-filter-faded = Faded
photo-filter-abyss = Abyss
photo-filter-glow = Glow
photo-blur = Depth of field
photo-blur-off = Off
photo-blur-soft = Soft
photo-blur-strong = Strong
photo-focus = Focus
photo-focus-value = { $n }
photo-clarity = Water clarity
photo-clarity-clear = No fog
photo-percent = { $percent }%
photo-brightness = Brightness
photo-stops = { $n } EV
photo-fov = Field of view
photo-degrees = { $n }°
photo-tilt = Tilt
photo-take = Take photo
photo-open-folder = Open folder
photo-reset = Reset
photo-exit = Leave
photo-saved = Saved { $name }
photo-save-failed = Couldn't save the photo: { $error }
photo-open-failed = Couldn't open the folder: { $error }
# Visiting gods and pranks
god-poseidon = Poseidon
god-zeus = Zeus
god-hades = Hades
god-helios = Helios
god-selene = Selene
god-demeter = Demeter
god-hephaestus = Hephaestus
god-aeolus = Aeolus
god-proteus = Proteus
god-athena = Athena
god-hermes = Hermes
god-aphrodite = Aphrodite
god-apollo = Apollo
log-god-visits = { $god } drops by
feed-visit-zeus = Zeus rode in on his storm to watch you fail. He brought snacks.
feed-visit-hades = Hades came up from downstairs to complain about the noise. And to check on his mail.
feed-visit-helios = Helios parked his chariot over the warmest water and is admiring his own reflection.
feed-visit-selene = Selene is out for the full moon and has decided the whole sea is putting on a show for her.
feed-visit-demeter = Demeter is inspecting your garden. She brought her own wheat, for comparison.
feed-visit-hephaestus = Hephaestus felt the seafloor crack and came to see who is messing with his forge.
feed-visit-aeolus = Aeolus heard someone playing with his winds and came down with his bag to check none were missing. Two are missing.
feed-visit-proteus = Proteus surfaced to count his seals, the way he does every noon. He has already lost count.
feed-visit-athena = Athena dropped by with her owl to see which of your creatures is the clever one. She suspects it is her.
feed-visit-hermes = Hermes arrived before anyone saw him leave, and wants everyone to know it.
feed-visit-aphrodite = Aphrodite rose from the foam to judge the prettiest creature in your sea. She is the judge and the favourite.
feed-visit-apollo = Apollo came down with his lyre for a concert. Nobody asked for a concert.
log-god-left = { $god } went home
feed-god-left = { $god } got bored and left. Nobody pranked them this time.
log-prank-ready = { $species } is up to something
feed-prank-ready = { $species } is scheming behind { $god }. Tap it to give the okay.
prank-scheming = Scheming...
prank-okay = Give the okay
prank-psst = Psst. Go on.
log-prank = { $species } pranked { $god } (+{ $glory })
feed-prank-again = { $species } did it again. { $god } is not amused.
prophecy-visitors = Coming to visit: { $gods }.
codex-pranks-tab = Book of Pranks
codex-pranks-vs = vs
codex-pranks-sub = Every prank your creatures have pulled on Olympus, in any game.
codex-pranks-locked = Not pulled yet. { $species } has to live near { $god } during a visit.
god-when-zeus = Comes down with the storms.
god-when-hades = Comes up for whale falls and dead vents.
god-when-helios = Comes in summer and in heat waves.
god-when-selene = Sometimes comes at full moon.
god-when-demeter = Comes in winter to judge your garden.
god-when-hephaestus = Comes when the seafloor cracks.
god-when-aeolus = Comes when someone plays with the winds or the currents.
god-when-proteus = Comes when Proteus is asked, or when seals settle.
god-when-athena = Comes in autumn, or when a clever creature settles.
god-when-hermes = Comes in spring, or when a fast hunter settles.
god-when-aphrodite = Comes in spring, or when a pretty creature settles.
god-when-apollo = Comes in summer, for the conch, or when a singer settles.
prank-otter_bolt-line = Nice anvil, Zeus.
prank-otter_bolt = The sea otter cracked an urchin open on Zeus's thunderbolt, then tucked the bolt under its arm for later. Real sea otters use rocks as tools and keep a favourite one in a loose pouch of skin under the forearm.
prank-cucumber_guts-line = Zeus poked it. It shot its guts at him.
prank-cucumber_guts = Zeus poked the sea cucumber and got a face full of its insides. Some sea cucumbers throw out their own organs to distract an attacker, then grow them back. Small fish called pearlfish even live inside their back ends.
prank-krill_scales-line = Olympus: 0. Krill: about 500 million tonnes.
prank-krill_scales = Triton put Olympus on one side of the scales and a krill swarm on the other. Olympus went up. Antarctic krill weigh about 500 million tonnes all together, making them one of the most plentiful animals on the planet.
prank-sperm_whale_click-line = CLICK.
prank-sperm_whale_click = Zeus thundered. The sperm whale answered with one click, and Zeus checked whether he had gone deaf. Sperm whale clicks can reach 236 decibels underwater, the loudest sound any animal makes.
prank-hagfish_slime-line = All three heads, Cerberus.
prank-hagfish_slime = The hagfish slimed Cerberus. All three heads. Hagfish slime swells to 10,000 times its starting size in under half a second, and the hagfish ties itself in a knot to slide the slime off.
prank-osedax_mail-line = Sorry, we ate your mail.
prank-osedax_mail = The bone worms ate Hades's whale before he could open it. Osedax worms have no mouth and no gut: they push roots into bone and let bacteria inside them digest it.
prank-lanternfish_glow-line = Who needs the sun?
prank-lanternfish_glow = At dusk the lanternfish rose and lit up the whole sea without any help from Helios. About three in four animals of the open ocean can make their own light, and layers of lanternfish and other small animals are so thick that early sonar mistook them for a false seabed.
prank-copepod_snub-line = Dim it, Selene. We're leaving.
prank-copepod_snub = Selene rose full and bright for her big night, and the copepods sank out of sight, leaving her to shine on an empty sea. In the dark Arctic winter, copepods and other tiny animals time their trips up and down by the moon, and when it is full the whole swarm drops about 50 metres to hide from fish that hunt by moonlight.
prank-leatherback_fans-line = Nom. Your fan club.
prank-leatherback_fans = The leatherback ate Selene's moon jelly fan club, one jelly at a time. Leatherback turtles live almost entirely on jellyfish, and their throats are lined with spines that point backwards so nothing slips out.
prank-coral_party-line = Okay, this one IS for you.
prank-coral_party = The corals threw a spawning party under the full moon, and for once it really was about Selene. Many reef corals release their eggs and sperm on the same few nights after a full moon.
prank-kelp_wheat-line = Grew past your wheat. Twice.
prank-kelp_wheat = The giant kelp grew past Demeter's prize wheat while she watched. Giant kelp can grow about 60 cm in a single day.
prank-tubeworm_farm-line = No sun. No mouth. Great harvest.
prank-tubeworm_farm = The giant tubeworm showed Demeter its farm: no sun, no soil, not even a mouth. Tubeworms have no gut at all; bacteria inside them make food out of vent chemicals.
prank-yeti_dance-line = Thanks for the heat, boss.
prank-yeti_dance = The yeti crab danced over Hephaestus's "forge leak", waving its hairy claws to farm the bacteria on them. Some yeti crabs really do wave their arms over vents to feed the bacteria they later eat.
prank-pompeii_bath-line = Lovely bath.
prank-pompeii_bath = The Pompeii worm lounged in water Hephaestus finds too hot to work in. Its tail rests in water as hot as 50 °C while its feathery head pokes out into water near 22 °C.
prank-shrimp_spark-line = Is it hot in here, or is it me?
prank-shrimp_spark = The snapping shrimp clicked its claw at Helios and made a flash of its own. The snap fires a jet so fast it pops a bubble, and as the bubble collapses it heats up to about 4,700 °C for a split second, close to the temperature of the sun's surface.
prank-diatom_breath-line = Take a deep breath. You're welcome.
prank-diatom_breath = Aeolus bragged that every breath on Earth is his air. The diatoms pointed out that they make about a fifth of the oxygen on the planet, inside glass shells they build themselves.
prank-salp_jet-line = Who needs wind?
prank-salp_jet = Aeolus offered the salps a lift on his winds. They jetted off without him, pumping water through their barrel-shaped bodies. Salps really are jet-propelled, and they can clone themselves into chains so fast that a swarm stretches for kilometres within weeks.
prank-seal_count-line = 49, 50, 50, 49...
prank-seal_count = The harbor seals shuffled every time Proteus counted them, so he lost count again. In the old story he counts his seals every noon. Real harbor seals can follow a fish by feeling the swirls it leaves in the water with their whiskers, even blindfolded.
prank-elephant_dive-line = Back in two hours.
prank-elephant_dive = One elephant seal ducked under during the count and stayed down for nearly two hours. Proteus counted it as lost, then found it again. Elephant seals dive deeper than 1,500 metres and can hold their breath for close to two hours.
prank-pearlfish_home-line = You really don't want to know.
prank-pearlfish_home = Proteus, who can turn into anything, asked the pearlfish where it lives. It showed him: inside a sea cucumber, through the back door. Some pearlfish species even nibble their host's insides from in there.
prank-octopus_jar-line = Six arms free. Beat that, owl.
prank-octopus_jar = The octopus beat Athena's owl at a jar-opening contest and still had six arms free. About two thirds of an octopus's neurons sit in its arms, which can taste and feel their way around on their own.
prank-squid_stare-line = Staring contest? Sure.
prank-squid_stare = Athena's owl, famous for its big eyes, lost a staring contest to the giant squid. Giant squid eyes can be about 27 cm across, the biggest eyes of any animal alongside the colossal squid.
prank-dolphin_names-line = Hey, Owl Lady.
prank-dolphin_names = The dolphins called each other by name all afternoon and called Athena "the owl lady". Bottlenose dolphins invent their own signature whistles and answer when another dolphin copies theirs, much like a name.
prank-tuna_fins-line = See you at the finish.
prank-tuna_fins = Hermes challenged the bluefin to a race. It folded its fins into grooves along its body and left him behind. Bluefin tuna tuck their fins away to cut drag, and keep their swimming muscles warmer than the sea around them.
prank-mako_speed-line = Rematch? No thanks.
prank-mako_speed = The mako told Hermes it does 70 km/h, and Hermes gave up the race without trying. When scientists finally measured a mako directly, its fastest burst was about 18 km/h. Hermes wants a rematch. The mako has declined.
prank-swordfish_eyes-line = I can see you coming.
prank-swordfish_eyes = Hermes tried to sneak past the swordfish in the cold, dark water. It saw him easily: swordfish have a special organ that heats their eyes and brain 10 to 15 °C above the water around them, so their eyes keep up with fast prey.
prank-parrotfish_sand-line = Your beach? Made it myself.
prank-parrotfish_sand = Aphrodite stretched out on her white beach. The parrotfish explained where the sand came from. Parrotfish bite off chunks of coral rock, grind them up, and poop them out as sand: a big one can make hundreds of kilograms a year.
prank-bunny_ears-line = They're for smelling.
prank-bunny_ears = The sea bunny won Aphrodite's beauty contest, against Aphrodite. Its bunny ears are rhinophores that smell the water, and its fluffy fur is covered in tiny rods.
prank-orca_hat-line = It's called fashion, look it up.
prank-orca_hat = The orca turned up to Aphrodite's party wearing a dead salmon as a hat, and the whole pod copied it. In 1987 orcas in Puget Sound wore salmon on their heads for weeks, and in 2024 one started the trend again.
prank-humpback_charts-line = Number one, every ocean.
prank-humpback_charts = Apollo's new song lasted a week. The humpbacks' song is still being hummed across the whole ocean. Humpback songs spread from one population to the next across entire ocean basins, like a hit single.
prank-sea_lion_beat-line = You're off the beat, Apollo.
prank-sea_lion_beat = The sea lion bobbed its head to Apollo's lyre and kept the beat better than his drummer. A California sea lion named Ronan learned to bob her head in time to music, even to songs she had never heard.
prank-ice_worm_fire-line = Your fire is made of ice now.
prank-ice_worm_fire = The ice worm showed Hephaestus its home: ice that burns. Ice worms burrow into methane hydrate on the seafloor, an ice that traps methane gas so well you can set it on fire.
log-meddle-coming = { $god } is plotting revenge
feed-meddle-coming-zeus = Zeus has had enough of your creatures. He is saving a thunderbolt for their home. An offering might calm him down.
feed-meddle-coming-hades = Hades is muttering about the noise again and eyeing the pranksters' patch. An offering might calm him down.
feed-meddle-coming-helios = Helios is steering his chariot low over the pranksters' patch, on purpose. An offering might calm him down.
feed-meddle-coming-selene = Selene is pulling at the tides with a look on her face. An offering might calm her down.
feed-meddle-coming-demeter = Demeter has gone very quiet, and the water near the pranksters is starting to feel cold. An offering might calm her down.
feed-meddle-coming-hephaestus = Hephaestus is sharpening his hammer and asking where exactly your creatures live. An offering might calm him down.
feed-meddle-coming-aeolus = Aeolus is tying his bag of winds shut over the pranksters' home. An offering might calm him down.
feed-meddle-coming-proteus = Proteus has stopped counting seals and started looking at the mud on your shelf. An offering might calm him down.
feed-meddle-coming-athena = Athena is writing a very long lecture for your creatures. An offering might calm her down.
feed-meddle-coming-hermes = Hermes is racing laps around the pranksters' home, faster each time. An offering might calm him down.
feed-meddle-coming-aphrodite = Aphrodite is powdering her nose over the pranksters' home, angrily. An offering might calm her down.
feed-meddle-coming-apollo = Apollo is tuning up for a concert right over the pranksters, with the stage lights on full. An offering might calm him down.
log-meddle = { $god } meddled
feed-meddle-zeus = Zeus hurled his thunderbolt into the sea. Lightning splits nitrogen in the air, and the rain washes it down as nitrate: he just fertilized your plankton.
feed-meddle-hades = Hades dragged the drifting scraps down to the seafloor. That is just marine snow in a hurry: much of the deep seafloor lives on scraps that sink from above.
feed-meddle-helios = Helios parked his chariot low over the pranksters, and the surface water is warmer for a season. Warm water holds less oxygen, which nobody enjoys.
feed-meddle-selene = Selene pulled the tide extra hard. Strong tides stir the water and bring nutrients up from below, so: thanks, Selene.
feed-meddle-demeter = Demeter went into mourning and the water above the pranksters turned cold for a season. Cold water holds more oxygen, so the fish are not complaining.
feed-meddle-hephaestus = Hephaestus slammed his hammer on the seabed and cracked it open. After real seafloor eruptions, new vents appear and tubeworms move in within a couple of years.
feed-meddle-aeolus = Aeolus tied his bag of winds shut over the pranksters. No storms for a season. Storms stir nutrients up from below, so still water goes a little hungry.
feed-meddle-proteus = Proteus turned into a mudslide and poured down the slope. That is a real turbidity current: it carries shelf mud and food down to the deep seafloor, where the scavengers are delighted.
feed-meddle-athena = Athena gave a lecture so cold the water above the pranksters chilled for a season. Cold water holds more oxygen, so the fish did learn something.
feed-meddle-hermes = Hermes raced around the pranksters so fast he whipped up a wind. Wind pushes surface water aside and deep water rises to fill it, bringing nutrients with it: free upwelling.
feed-meddle-aphrodite = Aphrodite powdered her nose over the pranksters. Real desert dust blows out to sea and is rich in iron, so the plankton are thrilled.
feed-meddle-apollo = Apollo turned the stage lights up over the pranksters, and the surface water is warmer for a season. Warm water holds less oxygen. The audience left.
log-offering = Offering to { $god } (-{ $glory })
feed-offering = Poseidon sent { $god } an offering of { $glory } Glory. All is forgiven. For now.
prophecy-meddle = { $god } is plotting revenge.
meddle-brewing = { $god }'s revenge is coming
meddle-line-zeus = Take THAT. Wait, is that fertilizer?
meddle-line-hades = Down you go. All of it.
meddle-line-helios = Too hot? Good.
meddle-line-selene = Ebb and flow, darling. Mostly flow.
meddle-line-demeter = No harvest for you.
meddle-line-hephaestus = WHO TOUCHED MY FORGE?
meddle-line-aeolus = Not a breath for you.
meddle-line-proteus = Now I am a landslide.
meddle-line-athena = Pay attention. This will be on the test.
meddle-line-hermes = Catch me if you can.
meddle-line-aphrodite = A little powder never hurt anyone.
meddle-line-apollo = This one's for the pranksters!
meddle-desc-zeus = Revenge: lightning and a storm on the pranksters' home. Lightning makes nitrate, so it may backfire.
meddle-desc-hades = Revenge: drags the drifting scraps down to the seafloor. The scavengers down there won't mind.
meddle-desc-helios = Revenge: warms the surface water over the pranksters for a season.
meddle-desc-selene = Revenge: a spring tide that churns the water. Churned water brings up nutrients.
meddle-desc-demeter = Revenge: chills the surface water over the pranksters for a season.
meddle-desc-hephaestus = Revenge: a hammer blow that lifts the seabed. Something may crack open.
meddle-desc-aeolus = Revenge: no storms over the pranksters' home for a season. Still water stirs up fewer nutrients.
meddle-desc-proteus = Revenge: the mud slides down the slope. The deep seafloor gets a feast.
meddle-desc-athena = Revenge: chills the surface water over the pranksters for a season.
meddle-desc-hermes = Revenge: a whirlwind over the pranksters. Wind brings up deep water, so it may backfire.
meddle-desc-aphrodite = Revenge: a cloud of dust over the pranksters. Dust carries iron, so it may backfire.
meddle-desc-apollo = Revenge: stage lights that warm the surface water over the pranksters for a season.
olympus-calm = { $god } is calm. No grudge, no plans.
olympus-grudge = { $god } holds a grudge: { $pct }%. At 100% they get revenge.
olympus-plotting = { $god } is plotting revenge!
olympus-offer = Offer { $glory } Glory
olympus-offer-short = Needs { $glory } Glory
## Accessibility
settings-tab-access = Accessibility
access-palette = Colours
access-palette-standard = Standard
access-palette-safe = Colour-blind safe
access-captions = Captions for sounds
access-reduce-motion = Reduce motion
access-high-contrast = High-contrast interface
access-note = The colour-blind safe palette changes the map layers, the log's event colours, and species states. Reduce motion cuts the camera to key moments instead of gliding. Interface size is on the Display page.
caption-arrived = Conch call: a newcomer arrives
caption-settled = Bright chime: a species settles
caption-left = Falling notes: a species leaves
caption-goal = Fanfare from Olympus
caption-rumble = The seafloor rumbles
caption-swirl = Water swirls
caption-sparkle = A shimmering sparkle
caption-call-humpback = Humpback whale song, far off
caption-call-minke = A minke whale's "boing", far off
caption-call-gray = Gray whale calls, far off
caption-call-blue = The deep moan of a blue whale
caption-call-bowhead = The rising and falling calls of a bowhead whale
caption-call-toadfish = A toadfish hums
caption-call-grouper = A grouper booms
caption-call-other = A distant call
caption-life-crackle = The seafloor starts to crackle with shrimp and crabs
caption-life-fish = Fish begin to grunt and drum
caption-life-vent = The vent field gurgles and bubbles
caption-life-school = Schools of fish swish past
caption-life-otter = A sea otter cracks a shell
caption-life-seal = Seals bark
caption-life-dolphin = Dolphins whistle
caption-life-sperm = Sperm whale clicks
caption-life-orca = Orcas call
caption-life-beluga = Belugas whistle and chirp
caption-music-calm = Gentle music plays
caption-music-trouble = Uneasy music: something is wrong
# Crash reports and play statistics
settings-tab-privacy = Privacy
settings-tab-mods = Mods
consent-title = Help make Sea Keeper better?
consent-intro = If you like, the game can send a report when it crashes, and a few anonymous facts about how your games go, such as how long each tier takes to arrive. Never your name, your files, or anything you type.
consent-crash = Send crash reports
consent-crash-desc = What went wrong, the game's version, your system, and graphics card. It helps fix crashes on hardware I can't test.
consent-analytics = Share anonymous play stats
consent-analytics-desc = Which start you pick, when each tier arrives, which powers you use, and where you stop. A random id, not linked to you.
consent-yes = Yes
consent-no = No
consent-note = Whatever you choose, a crash log is always kept on this computer for bug reports. You can change this any time in Settings, under Privacy.
consent-no-thanks = No thanks
consent-continue = Continue
privacy-intro = Nothing is sent unless you turn it on here.
privacy-crash = Send crash reports
privacy-crash-desc = When the game crashes: what went wrong, the game's version, your system, and graphics card. A copy is always saved on this computer.
privacy-analytics = Share anonymous play stats
privacy-analytics-desc = Which start you pick, when each tier arrives, which powers you use, and where you stop playing. Sent with a random id, never your name or files.
privacy-not-set-up = Not available in this copy of the game
privacy-open-folder = Open crash logs folder
privacy-reset-id = Make a new random id
privacy-crash-where = Crash logs are saved in:
crash-notice = Sea Keeper closed unexpectedly last time. A crash log was saved at { $path }. Please attach it to a bug report.
## Updates: Settings > General, and the card on the title screen
settings-general-updates = Check for updates
update-version = Version { $version }
update-check-now = Check now
update-status-off = Update checks are off.
update-status-store = Updates come from the store you installed from.
update-status-checking = Checking for updates…
update-status-latest = You have the newest version.
update-status-available = Version { $version } is out.
update-status-downloading = Downloading version { $version }…
update-status-ready = Version { $version } is downloaded.
update-status-installing = Installing version { $version }…
update-status-failed = Couldn't check for updates.
update-available-title = Sea Keeper { $version } is out
update-available-body = You have { $current }. Download it now? Nothing is installed until you say so.
update-available-manual = You have { $current }. Get the new version from the downloads page.
update-download = Download
update-whats-new = What's new
update-later = Later
update-skip = Skip this version
update-download-page = Downloads page
update-downloading-title = Downloading Sea Keeper { $version }
update-progress = { $done } of { $total } MB
update-cancel = Cancel
update-ready-title = Sea Keeper { $version } is ready
update-ready-body = The download checked out. Sea Keeper will close, install the update, and start again.
update-note-windows = Windows will ask for permission to make changes.
update-note-linux = Your system will ask for your password.
update-install = Install and restart
update-installing-title = Installing Sea Keeper { $version }…
update-installing-body = Follow any prompts from your system.
update-manual-title = One more step
update-manual-dmg = Open the disk image and drag Sea Keeper into Applications, replacing the old one. Then start it again.
update-manual-command = To finish, run this in a terminal, then start Sea Keeper again:
update-open-dmg = Open disk image
update-open-folder = Open folder
update-failed-title = The update didn't work
update-failed-network = Couldn't reach GitHub. Check your connection and try again.
update-failed-data = The update information looked wrong, so nothing was downloaded.
update-failed-checksum = The download didn't match its checksum, so it was thrown away.
update-failed-disk = Couldn't save the download: { $detail }
update-failed-install = Couldn't install the update: { $detail }
update-try-again = Try again
update-close = Close


# Power bar switching to tiles once the cards no longer fit on one row
powerbar-tiles-title = The power bar is now compact
powerbar-tiles-text = Your powers no longer fit as cards, so each one is now a tile. Rest the cursor on a tile, or press and hold it, to see its name, cost, and key.

# World stats and history
stats-open = Stats & history
stats-title = World history
stats-years = years on record
stats-living = species living now
stats-ever = species ever settled
stats-peak = most species at once
stats-earned = Glory earned
stats-population = Population
stats-glory = Glory
stats-empty = Play a season or two and the graphs fill in.
stats-all-tiers = Every tier
stats-by-tier-note = Total biomass of each tier, once a season. The scale is logarithmic: each gridline is ten times the one below.
stats-species-note = Biomass of this tier's species, once a season (logarithmic scale). A line starts when its species arrives and breaks where it died out.
stats-species-note-count = How many of each species in this tier, once a season (logarithmic scale). A line starts when its species arrives and breaks where it died out.
stats-glory-held = Glory in hand
stats-glory-rate = Glory earned per season
stats-other = Other ({ $count })
stats-year = Y{ $year }
stats-year-long = Year { $year }
stats-nothing-yet = Nothing living here yet
stats-timeline = Timeline
stats-began = The world began: { $start }
stats-records-begin = Records begin (this world is older than its history)
stats-returned = { $species } came back
stats-challenge = Challenge done
stats-endgame = Olympus concedes

# Credits and about
credits-open = Credits and about · v{ $version }
credits-title = Credits and about
credits-version = Version { $version }
credits-created-by = Created by
credits-license = Sea Keeper is free and open source under the MIT License. You may use, copy, change, and share it.
credits-made-with = Made with Rust and the Bevy game engine.
credits-sounds = Sounds
credits-sounds-body = The whale songs, fish choruses, snapping shrimp, and seal barks are real recordings from NOAA's SanctSound hydrophones in U.S. National Marine Sanctuaries, in the public domain. Every other sound is synthesized from models of ancient Greek instruments.
credits-fonts = Fonts
credits-fonts-body = Text is set in Google's Noto fonts, used under the SIL Open Font License.
credits-science = Science
credits-science-body = Bubble sounds follow a physical model of how bubbles ring as they form.
credits-thanks = Thank you
credits-thanks-body = To everyone who records, studies, and protects the real ocean, and to you for keeping this one.
credits-software = Open-source software
credits-software-body = { $count ->
    [one] Sea Keeper is built on 1 open-source Rust crate. Thank you to its authors.
   *[other] Sea Keeper is built on { $count } open-source Rust crates. Thank you to their authors.
}
credits-licenses-file = The full text of every license is in { $file }, next to the game.

## Daily and shared seas (challenge worlds): the daily sea and sea codes.
menu-challenges = Daily and shared seas
menu-challenges-sub = Today's sea, or a friend's sea code
challenge-intro = Every sea has a code. Play today's sea, the same for everyone, or type a code a friend sent you. These seas start without laurels, and your score is the Glory you earn in the first { $years } years.
challenge-daily-title = Today's sea · { $date }
challenge-sea-line = { $size } map · code { $code }
challenge-daily-rules = Everyone who plays today starts here. A new sea rises every day at midnight UTC. Compare your Glory after { $years } years with your friends.
challenge-daily-mods = Your mods change today's sea, so it won't match players who play without them.
challenge-best-today = Your best today: { $glory } Glory
challenge-play-daily = Play today's sea
challenge-continue-daily = Continue
challenge-code-title = Play a sea code
challenge-code-text = Got a code from a friend? Type or paste it to start the very same sea.
challenge-play-code = Play this sea
challenge-share-hint = To share a sea, copy its code from Worlds and saves, or from the game menu (Esc).
challenge-played = Your daily and shared seas
code-paste = Paste
code-placeholder = XXXX-XXXX-XXXX
code-empty = Type or paste a code with 12 letters and digits (16 for a sea made with mods).
code-ok = { $start } · { $size } map
code-error-length = A sea code has 12 letters and digits, or 16 for a sea made with mods.
code-error-character = A sea code uses only letters and digits.
code-error-typo = This code has a typo. Check it against your friend's.
code-error-newer = This code comes from a newer version of Sea Keeper. Update to play it.
code-error-invalid = This isn't a sea code.
code-mods-code-has-none = This sea was made without mods. Your mods change the game, so your sea will differ. Switch them off in Settings, Mods to match.
code-mods-none-loaded = This sea was made with mods you don't have on, so your sea will differ. Ask your friend which mods they use.
code-mods-different = This sea was made with other mods (or other versions of them), so your sea will differ. Ask your friend which mods they use.
sea-code = Sea code
code-copy = Copy
code-copied = Copied
challenge-score = Score: { $glory } Glory in { $years } years
challenge-year-progress = Year { $year } of { $years } · { $glory } Glory so far
challenge-unscored = Not yet scored ({ $years } years)
challenge-daily-chip = Daily sea { $date }
challenge-code-chip = Sea code
challenge-daily-name = Daily sea { $date }
challenge-code-name = Sea { $code }
challenge-done-title = Sea scored
challenge-done = { $glory } Glory in { $years } years. Share code { $code } and see who does better.
log-challenge-daily = Today's sea: the same for everyone, without laurels. Your score is the Glory earned in { $years } years. Code: { $code }
log-challenge-code = A shared sea, without laurels. Your score is the Glory earned in { $years } years. Code: { $code }

## Mods page (settings)
mods-intro = Mods add species, challenges, and translations, or change sounds and the game's numbers. Put each mod in its own folder inside the mods folder. Mods load from the top down, so a lower mod wins where two change the same thing.
mods-none = No mods yet. Put a mod's folder in the mods folder, then restart the game.
mods-loaded = Loaded
mods-off = Off
mods-failed = Didn't load
mods-on-next = On after restart
mods-off-next = Off after restart
mods-restart = Changes to mods take effect the next time you start Sea Keeper.
mods-open-folder = Open mods folder
mods-where = Mods folder:
mods-list-none = no mods

## Triton's lesson: the guided practice sea
menu-tutorial = Learn with Triton
menu-tutorial-sub = A short guided practice sea for your first time
lesson-opening = Triton here, Poseidon. This is a practice sea of open water. Nothing here is saved, so feel free to make a mess of it.
lesson-step = Triton's lesson, { $n } of { $total }
lesson-waiting = Triton waits until you try it.
lesson-skip-step = Skip this step
lesson-leave = Leave the lesson
lesson-new-sea = Start my own sea
lesson-stay = Stay here a while
lesson-welcome-title = A practice sea
lesson-welcome = This patch of open ocean holds only diatoms and other drifting algae, which make food from sunlight. Your job is to grow a food chain on top of them, from tiny grazers up to whales. You can't place a single animal: you shape the water, and life decides whether to come.
lesson-look-title = Look around
lesson-look = Hold the right mouse button and drag to turn the view, and scroll to zoom. { $pan } move the view and { $turn } turn it. Try it now.
lesson-look-pad = Push the right stick to move the view and pull the triggers to zoom. The left stick moves your cursor. Try it now.
lesson-chain-title = The food chain
lesson-chain = Open the Codex at the top of the screen (it glows). It lists every species by tier: algae at the bottom, then the grazers that eat them, small fish, hunters, and the great whales at the top. Each tier lives on the one below.
lesson-species-title = Who eats what
lesson-species = Pick any species in the Codex. Green marks what it eats and red what eats it, and the side panel says how much food it finds and how close it is to coming. Grazers such as copepods need a surplus of algae. Close the Codex when you're done.
lesson-seed-title = Feed the algae
lesson-seed = Out here the algae are short of iron. Pick Seed the waters in the power bar (it glows), then click the sea near the algae. It drops iron-rich dust, just as desert storms really do. Each power costs Glory, shown at the top.
lesson-seed-pad = Out here the algae are short of iron. Press { $prev } or { $next } to pick Seed the waters (it glows), then point at the sea near the algae and press A. It drops iron-rich dust, just as desert storms really do. Each power costs Glory, shown at the top.
lesson-speed-title = Let time run
lesson-speed = Time has stood still so far. Life moves in seasons. Speed time up to 3x or faster with the buttons at the top right (they glow). You can pause whenever you like.
lesson-newcomers-title = Wait for newcomers
lesson-newcomers = When the algae have food to spare, grazers notice and send founders, but only to water you've worked lately. The patch you seeded glows gold for a year. Keep time running and watch Triton's log on the left. In a real sea this takes a few seasons; I've hurried it along here.
lesson-settle-title = Help them settle
lesson-settle = Founders are not settled yet. They must keep their numbers above a minimum for a few seasons. Keep the algae under them fed: Stir the currents (it glows) brings rich water up from the deep. If they die out, more will try again later.
lesson-glory-title = Glory and challenges
lesson-glory = Every settled species earns you Glory each season, and a thriving one earns more. Spend it on powers. Olympus's challenges at the top left give rewards, and new powers unlock as your food chain grows taller.
lesson-done-title = That's the lesson
lesson-done = You know the basics: shape the water, let time run, and help newcomers settle. Start your own sea when you're ready, or stay and play here. This practice sea isn't saved.
## Polar seas and the deep water column

start-polar = Polar seas
tab-polar = Polar
branch-polar = polar seas
branch-blurb-polar = The frozen far north. Algae grow on the underside of the sea ice, and everything waits for spring.
branch-energy-polar = sunlight through the ice
opening-polar = Triton: Lord, the sea is empty and Olympus is laughing. Up north the water is freezing and the winter sun barely rises, but algae are growing on the underside of the ice. Wrap up warm.
guide-welcome-polar = Your sea starts in the far north, where algae grow under the sea ice. Everything else has to be lured in, and you can't order a single fish around. You shape the water; life decides.

# The Olympus Gazette: Olympus's yearly newspaper about your sea
gz-open = Olympus Gazette
settings-gazette = Offer the Olympus Gazette each new year
stats-prank = { $species } pranked { $god }
stats-offering = Offering to { $god }
gz-masthead = The Olympus Gazette
gz-motto = All the news that falls from the sky. Est. before time.
gz-edition = Year { $year } edition
gz-price = One obol
gz-extra = Extra! Extra!
gz-notice = The Olympus Gazette for Year { $year } is out. Olympus has opinions about your sea.
gz-read = Read it
gz-later = Later
gz-older = Older
gz-newer = Newer
gz-empty = No issues yet. The first Gazette comes out when Year 1 is over.
gz-byline-1 = By Hermes, our fastest reporter
gz-byline-2 = By Athena, who saw it coming
gz-byline-3 = By Apollo, who also wrote a song about it
gz-grudges = Grudge report
gz-grudges-none = No god was pranked this year. Olympus finds this suspicious.
gz-grudge-pranked = { $count ->
        [one] pranked once
       *[other] pranked { $count } times
    }
gz-grudge-meddled = { $count ->
        [one] struck back once
       *[other] struck back { $count } times
    }
gz-grudge-paid = { $count ->
        [one] paid off once
       *[other] paid off { $count } times
    }
gz-quote = Quote of the year
gz-quote-line = “{ $line }”
gz-quote-by = { $species }, to { $god }
gz-census = Comings and goings
gz-census-none = Nobody moved in. Nobody left. Olympus is bored.
gz-moved-in = Moved in: { $list }
gz-died-out = Died out: { $list }
gz-weather = Weather
gz-weather-mild = Mild all year. Zeus says he was busy.
gz-weather-heat = { $count ->
        [one] One heat wave. Helios says he was nowhere near it.
       *[other] { $count } heat waves. Helios says he was nowhere near any of them.
    }
gz-markets = Markets
gz-markets-line = Glory up { $glory } on the year. Ambrosia steady. Nectar a little sticky.
gz-classifieds = Classifieds
gz-ad-1 = LOST: one thunderbolt. Last seen under a sea otter. Reward. Ask for Z.
gz-ad-2 = FOR SALE: sun chariot, one careful owner, some scorch marks. Contact H., the sky.
gz-ad-3 = WANTED: quiet neighbours. No whales, no shrimp, no sea cucumbers. Apply to Mount Olympus.
gz-ad-4 = FREE TO A GOOD HOME: bag of winds, mostly empty. Do not open. Do NOT open. Aeolus.
gz-ad-5 = LYRE LESSONS from the god of music himself. Sea creatures need not apply. Apollo.
gz-ad-6 = HELP WANTED: messenger. Must be faster than a tuna. Sandals provided. Ask for H.
gz-ad-7 = MISSING: several seals. They answer to "Proteus, stop counting".
gz-ad-8 = OWL-SITTER needed for the weekend. The owl is wiser than you. Paid in olives. Ask for A.
gz-ad-9 = NOTICE from Hades: the underworld is not a lost-and-found. Stop sending whales.
gz-endgame-1-head = Olympus concedes
gz-endgame-1-body = After a meeting of eleven minutes, the gods agreed that Poseidon's sea has done it: { $title }. Zeus called it "a fluke" and left early.
gz-tier-1-head = Sea grows teeth
gz-tier-1-body = The first tier { $tier } animals have settled in Poseidon's sea. Olympus said this would never happen, and stands by that.
gz-tier-2-head = Food chain gets longer, again
gz-tier-2-body = Tier { $tier } has moved in. Demeter wants to know who is feeding all these mouths. Poseidon says "each other".
gz-began-1-head = New sea opens for business
gz-began-1-body = Poseidon has started a new sea: { $start }. Olympus gives it a year. Our critic gives it six months.
gz-settled-1-head = { $species } moves in, refuses to leave
gz-settled-1-body = The newcomer has settled for good. Olympus has filed a noise complaint, just in case.
gz-settled-2-head = New in town: { $species }
gz-settled-2-body = Poseidon calls it "a triumph". Zeus calls it "a fish". Neither would take questions.
gz-settled-3-head = Sea gets busier
gz-settled-3-body = { $species } has settled in Poseidon's sea. Our reporter asked it for a comment. It had none.
gz-died-1-head = Obituary: { $species }
gz-died-1-body = Gone from Poseidon's sea. Survived by its predators, who are now hungry. Olympus sent flowers. They sank.
gz-died-2-head = Farewell, { $species }
gz-died-2-body = The last of them has gone. Hades reports a new arrival downstairs and says the paperwork is a nightmare.
gz-collapsed-1-head = { $species } numbers slump
gz-collapsed-1-body = Analysts on Olympus blame Poseidon. Poseidon blames the analysts.
gz-collapsed-2-head = Hard times for { $species }
gz-collapsed-2-body = Too few are left to keep going. Olympus sends its thoughts, and nothing else.
gz-returned-1-head = { $species } is back
gz-returned-1-body = Last seen leaving in a huff. Now back, as if nothing happened. Classic.
gz-whalefall-1-head = Whale falls, Hades delighted
gz-whalefall-1-body = A whale has sunk to the seafloor, and a whole town of worms, crabs, and hagfish has moved in to eat it. Hades calls it "a lovely surprise".
gz-pranked-1-head = { $god } "not bothered" by sea pranks
gz-pranked-1-body = { $count ->
        [one] Pranked once this year, { $god } told reporters it was "very funny" and "being dealt with".
       *[other] Pranked { $count } times this year, { $god } told reporters it was "very funny" and "being dealt with".
    }
gz-pranked-2-head = { $god } pranked again
gz-pranked-2-body = { $count ->
        [one] One prank this year, and counting.
       *[other] { $count } pranks this year, and counting.
    } Olympus has asked Poseidon to keep his creatures on a leash. Poseidon asked what a leash is.
gz-pranked-3-head = Olympus demands answers
gz-pranked-3-body = { $count ->
        [one] Who pranked { $god }? The sea's creatures deny everything, while giggling.
       *[other] Who keeps pranking { $god }? { $count } times this year! The sea's creatures deny everything, while giggling.
    }
gz-meddled-1-head = { $god } strikes back
gz-meddled-1-body = Revenge was taken. Our science desk notes that the sea may have come out ahead. { $god } disputes this.
gz-meddled-2-head = { $god } gets even, sort of
gz-meddled-2-body = { $count ->
        [one] One act of divine revenge this year.
       *[other] { $count } acts of divine revenge this year.
    } Somehow the plankton are doing better than ever.
gz-offerings-1-head = Poseidon says sorry
gz-offerings-1-body = Poseidon paid { $glory } Glory in offerings this year. Sources close to the sea say he did not mean a word of it.
gz-snubbed-1-head = Gods enjoy peaceful visits
gz-snubbed-1-body = { $count } visits this year ended with nobody pranked at all. Olympus is worried. What are they planning?
gz-challenge-1-head = Poseidon passes Olympus test
gz-challenge-1-body = Challenge done: { $title }. The examiners are demanding a recount.
gz-power-1-head = New power for Poseidon
gz-power-1-body = Poseidon can now use { $power }. Olympus has started locking its doors at night.
gz-heat-1-head = Sea simmers
gz-heat-1-body = { $count ->
        [one] A heat wave cooked the shallows this year.
       *[other] { $count } heat waves cooked the shallows this year.
    } Helios has issued a statement. It says "not me".
gz-vents-1-head = Vent goes cold
gz-vents-1-body = { $count ->
        [one] A hydrothermal vent went quiet this year.
       *[other] { $count } hydrothermal vents went quiet this year.
    } Hephaestus denies leaving the forge off.
gz-boom-1-head = { $species } boom
gz-boom-1-body = Up { $pct }% on last year. Nobody on Olympus can explain it, so they have stopped trying.
gz-boom-2-head = Everywhere you look: { $species }
gz-boom-2-body = Numbers are up { $pct }% this year. Demeter has asked for the recipe.
gz-quiet-1-head = Nothing happens in sea
gz-quiet-1-body = Our reporters waited all year for news. The sea did not oblige. Zeus called it "the best year in ages".
gz-quiet-2-head = Sea: still there
gz-quiet-2-body = A quiet year under the waves. Olympus suspects the creatures are saving something up.
# How a species is doing: the drawer card, Triton's warnings, and crash reasons.
doing-title = How it's doing
doing-growing = Growing, { $percent }% a season
doing-steady = Holding steady
doing-shrinking = Shrinking, { $percent }% a season
doing-crash-in =
    { $seasons ->
        [one] Crashes next season at this rate
       *[other] Crashes in about { $seasons } seasons at this rate
    }
doing-new = Too new to tell which way it's heading
doing-last-season = Last season
doing-so-far = This season so far
doing-gained = Gained
doing-lost = Lost
doing-needs = What it needs
doing-tip = Triton: { $text }
loss-age = Old age
loss-crowding = Crowding
loss-cold = Too cold
loss-heat = Too warm
loss-habitat = Out of its range
loss-eaten = Eaten by { $species }
need-light = Sunlight
need-sulfide = Vent chemicals
need-methane = Seep methane
need-nitrate = Nitrate
need-iron = Iron
need-silica = Silica
need-food = Food
need-warmth = Warmth
need-room = Room
need-safety = Safe from eaters
need-breeding = Breeding
need-word-plenty = Plenty
need-word-enough = Enough
need-word-low = Low
need-word-scarce = Scarce
need-word-limit = { $text } · holding it back
need-warmth-value = { $temp } °C, likes { $low } to { $high }
need-breeding-on = In season
need-breeding-off = Out of season
need-room-tight = Packed tight
need-safety-low = Heavily eaten
cause-eaten = It's eaten faster than it grows, mostly by { $species }.
cause-hunger = It isn't finding enough to eat.
cause-nutrient = It's short of { $text }.
cause-light = Too little sunlight reaches it.
cause-sulfide = Too little vent chemistry reaches it.
cause-methane = Too little seep methane reaches it.
cause-cold = The water is too cold for it.
cause-heat = The water is too warm for it.
cause-habitat = Much of it has drifted where it can't survive.
cause-crowding = It's packed too tight, so it's dying back.
cause-off-season = It's out of breeding season, so it grows slowly.
cause-none = Nothing is holding it back.
hint-power = { $power } would help, Lord.
hint-hunters = Hunters of { $species } would help, Lord: { $list }.
hint-no-hunters = Nothing in this sea hunts { $species } yet.
hint-food = Help its food grow: { $list }.
hint-temp = It does best between { $low } and { $high } °C. The Good home layer shows where.
log-shrinking = { $species } shrinking fast
feed-shrinking = { $text } About { $seasons } seasons before it crashes, Lord.
feed-shrinking-one = { $text } It crashes next season unless something changes, Lord.
feed-why = Why: { $text }
layer-fit = Good home for the picked species
legend-fit-low = can't live here
legend-fit-high = thrives
legend-fit-note = Sunlight, nutrients, warmth, and food, right now. Predators not counted.
zone-trend-up = Growing
zone-trend-down = Shrinking
legend-fit = Good home for { $species }
sp-show-fit = Show where it would do well

# Label over a working power: what has changed in the life there since it was used.
cast-plankton = Plankton
cast-grazers = Grazers
cast-change = { $who } { $pct }

# Zone panel: newcomers only settle where Poseidon has used a power lately.
zone-chip-tended = Tended
zone-tended = Newcomers can settle here for { $seasons } more { $seasons ->
        [one] season
       *[other] seasons
    }.
zone-untended = Untended: no newcomers settle here. Use a power nearby to call them.

# Trouble Triton warns of a season ahead, and the power that answers it.
log-heatwave-coming = Heat wave coming
feed-heatwave-coming = Lord, Helios is warming up for a heat wave next summer. Corals and kelp cook in it. Stir the currents over them when it comes: cold water from below takes the edge off.
log-dead-zone-coming = Dead zone coming
feed-dead-zone-coming = A big bloom here is dying and sinking. Next season the rot will use up the oxygen below and suffocate anything down there. Stir the currents over it first and the water stays fresh.
log-dead-zone = Dead zone
feed-dead-zone = The water below this bloom has run out of oxygen, just like the Gulf of Mexico most summers. Stir the currents over it to bring oxygen down before the animals there suffocate.

# Added to every opening line: new species only settle where the player uses powers.
opening-tend = Nothing new will come on its own, though. Life follows your hand: use a power near home, and newcomers will settle where you've worked.

# Combos: a power used at the right moment does more.
log-combo-tidal = Tidal churn!
feed-combo-tidal = Stirred at a spring tide: the moon is pulling with you, and the water turns over twice as hard.
log-combo-storm = Storm bloom!
feed-combo-storm = Seeded in a storm: the iron landed on all the nitrate the storm dragged up. Expect a bloom.
log-combo-song = Travelling song!
feed-combo-song = Stirred where the conch sings: the current carries the song, and it plays a season longer.

# Deaths in a dead zone, in the species drawer.
loss-suffocated = Choked in a dead zone
cause-suffocated = A dead zone: rotting bloom used up the oxygen below.

## Needs bubbles over the sea
scout-untended = Waiting for tended water
scout-hungry = Food here: { $percent }% of what it needs
scout-coming = On its way: { $percent }%
scout-and-more = { $species } and { $count } more
scout-use = Use { $power }

# Flow layers: currents, rising and sinking water, and both in 3D.
layer-currents = Currents
layer-updown = Rising and sinking water
layer-flow3d = Currents in 3D
legend-colder = colder than usual
legend-warmer = warmer than usual
legend-currents-note = Arrows drift with the current, sped up so you can see them. Currents carry warm and cold water with them.
legend-currents-deep = No currents this deep. Only the sunlit and twilight bands drift.
legend-rising = rising
legend-sinking = sinking
legend-updown-note = Rising water brings cold, nutrient-rich water up from below. Storms, wind, tides, and Stir the currents make more of it.
legend-flow3d-note = Arrows show where the water goes, coloured by its temperature, and sped up so you can see them.

# Animals on the move between patches
log-wander = { $species } on the move
feed-wander-hunger = Too little to eat for so many. A group of { $species } set out for better water.
feed-wander-crowding = Packed too tight, a group of { $species } set out for roomier water.
feed-wander-hunted = { $eaters } kept picking them off, so a group of { $species } set out for safer water.
log-wander-arrived = { $species } reached new water
feed-wander-arrived = The travelling { $species } reached new water with { $percent }% of the group.
log-wander-lost = { $species } starved on the way
feed-wander-lost = The travelling { $species } found nothing to eat on the way. Good water between two places lets groups cross.
