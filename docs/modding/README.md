# Making a Sea Keeper mod

A mod is a folder. Put it in the `mods` folder next to the game's `settings.ron`:

| System  | Mods folder |
|---------|-------------|
| Linux   | `~/.config/sea-keeper/mods` |
| macOS   | `~/Library/Application Support/sea-keeper/mods` |
| Windows | `%APPDATA%\sea-keeper\mods` |

Settings > Mods has a button that opens it. `SEA_KEEPER_MODS_DIR` points the game somewhere else,
and `SEA_KEEPER_NO_MODS=1` starts it without any mods.

Start from [example-mod](example-mod): copy the folder into your mods folder and restart the game.
It adds a lantern shrimp to the vents, a challenge to settle it, Spanish names for both, and
renames "New game" in English.

## Layout

```
my-mod/
  mod.ron              required: the manifest
  data/                game data, merged into assets/data
    species.ron
    goals.ron
    ...
  locales/             translations, merged into assets/locales
    en/my-mod.ftl
    es/my-mod.ftl
  audio/ambient.ogg    any other file replaces the game's file at the same path in assets/
  icons/bolt.png
```

The folder name is the mod's id. Keep it the same once people use your mod: each world remembers
the ids of the mods it was made with, and its saves only load with the same species list.

### mod.ron

```ron
(
    name: "Glowing Depths",
    version: "1.0.0",
    author: "Your name",
    description: "One line about what it does.",
)
```

Every field is optional; `()` is a valid manifest.

### data/

Use the game's own file names and formats; [assets/data](../../assets/data) has the full files with
comments.

| File | How it combines with the game's |
|------|------|
| `species.ron`, or any `species.<name>.ron` | Merged by `id`. A new id adds a species; an existing id replaces it. |
| `goals.ron` | Merged by `id` (Olympus's challenges). |
| `achievements.ron` | Merged by `id`. |
| `gods.extra.ron` | `(gods: [...], pranks: [...])`, both optional, merged by `id`. |
| `gods.ron`, `endgames.ron`, `world.ron`, `seasons.ron`, `powers.ron`, `events.ron` | Replace the game's whole file. |

Any other file name in `data/` is an error, so a typo doesn't silently do nothing. Removing
something the game has isn't supported yet.

New species have no art of their own. Add `looks_like: Some("vent_shrimp")` (any species id) to
draw one like another; without it the species shows as a faint haze. New species have no sounds.

Players see animals as a headcount, not biomass. The game works out how many animals make up
the minimum population (`mvp`) from `body_mass_g`, so bigger animals come in smaller numbers.
To pick the number yourself, add `mvp_count: Some(200.0)`. Producers and microbes (body mass
under 0.0001 g) show as how much room they fill instead. The sim itself only uses biomass.

After a mod is applied, the game checks the data the same way it checks its own: every diet names
a real species, predators above tier 1 have food from a lower tier, challenges and pranks name
real species, and so on. A mod that fails the check is skipped; the game starts without it and the
Mods page shows why.

To try your data without the game, run the balance simulator with it:

```
cargo run --release -p sim-cli -- --mod path/to/my-mod --start vents --years 20
```

### locales/

Fluent files (`.ftl`) in a folder per language code: `en`, `ko`, `zh-CN`, `es`, `ar`, `pt-BR`,
`hi`, `el`, `fr`, `bn`, `ru`, `ur`, and `id`. A message replaces the game's message with the same id, in that language. See
[assets/locales/en/main.ftl](../../assets/locales/en/main.ftl) for the ids.

Species and challenges take their English text from the data files. Other languages look up:

- `species-<id>` and `species-<id>-fact`
- `goal-<id>-title`, `goal-<id>-text`, `goal-<id>-done`
- `ach-<id>-title`, `ach-<id>-text`

Mods can't add a new language yet.

### Sounds, icons and fonts

Any other file replaces the game's asset at the same path, such as `audio/ambient.ogg`,
`audio/calls/humpback_1.ogg`, `audio/music/reef_1.ogg` or `icons/bolt.png`. Keep the same format (Ogg Vorbis for sounds, PNG
for icons). New files at new paths aren't used by anything.

## Load order

Mods load from the top of the list on the Mods page down. Each one is applied on top of the ones
before it, so when two mods change the same species or file, the lower one wins. New mods in the
folder are switched on and go to the bottom. Changes on the Mods page apply the next time the game
starts.

## Things to know

- Achievements a mod adds are kept in your profile like the game's own. Store fronts (Steam, later)
  only know the game's own achievements.
- A world made with mods needs the same mods to load. If it won't load, the title screen says which
  mods it was made with.
- Mods that change `data/` change the sea a sea code makes, so a sea made with them gets a longer
  code, `XXXX-XXXX-XXXX-MMMM`. The last four characters are a fingerprint of the mod data (the
  files in load order, not the folder names). A player who types the code with other mods, or
  none, is warned that their sea will differ. Translation, sound and icon mods leave codes as
  they are.
- Mods are data only: they can't run code.
