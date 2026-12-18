//! Localization: Fluent message files, the language choice, and the fonts that cover every
//! supported script.
//!
//! Messages live in `assets/locales/<code>/*.ftl`. English is the base: any message missing from
//! another language falls back to English. Species names and facts and Olympus's challenges are
//! written in English in `assets/data/*.ron`; other languages translate them in Fluent with the
//! ids `species-<id>`, `species-<id>-fact`, `goal-<id>-title`, `goal-<id>-text`,
//! `goal-<id>-done`, and `endgame-<id>-title`, `-text` and `-done`.
//!
//! Text is shaped by Parley (Bevy's text stack), which handles right-to-left Arabic and Urdu,
//! letter joining, and Devanagari and Bengali conjuncts. The bundled Noto fonts carry their full
//! character sets (made by `tools/subset_fonts.py`), so typed names in any script have glyphs;
//! Greek and Cyrillic are in Noto Sans, next to Latin, and Urdu uses Noto Sans Arabic (Naskh
//! style, not Nastaliq).

use crate::settings::Settings;
use bevy::prelude::*;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use sim::endgame::EndgameDef;
use sim::goals::GoalDef;
use sim::{Band, Branch, CommandError, Energy, Season, SpeciesDef, Start};
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};
use unic_langid::LanguageIdentifier;

/// A supported language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Ko,
    Zh,
    Es,
    Ar,
    Pt,
    Hi,
    El,
    Fr,
    Bn,
    Ru,
    Ur,
    Id,
}

impl Lang {
    pub const ALL: [Lang; 13] = [
        Lang::En,
        Lang::Ko,
        Lang::Zh,
        Lang::Es,
        Lang::Ar,
        Lang::Pt,
        Lang::Hi,
        Lang::El,
        Lang::Fr,
        Lang::Bn,
        Lang::Ru,
        Lang::Ur,
        Lang::Id,
    ];

    /// BCP 47 code, also the folder name under `assets/locales`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ko => "ko",
            Lang::Zh => "zh-CN",
            Lang::Es => "es",
            Lang::Ar => "ar",
            Lang::Pt => "pt-BR",
            Lang::Hi => "hi",
            Lang::El => "el",
            Lang::Fr => "fr",
            Lang::Bn => "bn",
            Lang::Ru => "ru",
            Lang::Ur => "ur",
            Lang::Id => "id",
        }
    }

    /// Match a locale code such as `ko-KR`, `zh_Hans_CN`, `pt` or `es-419`.
    pub fn from_code(code: &str) -> Option<Lang> {
        let code = code.trim().replace('_', "-").to_ascii_lowercase();
        let primary = code.split(['-', '.']).next().unwrap_or("");
        Some(match primary {
            "en" => Lang::En,
            "ko" => Lang::Ko,
            "zh" => Lang::Zh,
            "es" => Lang::Es,
            "ar" => Lang::Ar,
            "pt" => Lang::Pt,
            "hi" => Lang::Hi,
            "el" => Lang::El,
            "fr" => Lang::Fr,
            "bn" => Lang::Bn,
            "ru" => Lang::Ru,
            "ur" => Lang::Ur,
            // `in` is the old ISO code for Indonesian, still reported by some systems.
            "id" | "in" => Lang::Id,
            _ => return None,
        })
    }

    /// The language's name in itself, for the picker.
    pub fn endonym(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ko => "한국어",
            Lang::Zh => "简体中文",
            Lang::Es => "Español",
            Lang::Ar => "العربية",
            Lang::Pt => "Português",
            Lang::Hi => "हिन्दी",
            Lang::El => "Ελληνικά",
            Lang::Fr => "Français",
            Lang::Bn => "বাংলা",
            Lang::Ru => "Русский",
            Lang::Ur => "اردو",
            Lang::Id => "Bahasa Indonesia",
        }
    }
}

pub fn endonym(l: Lang) -> &'static str {
    l.endonym()
}

/// The messages for one language, with English behind it.
pub struct Locale {
    pub lang: Lang,
    bundle: FluentBundle<FluentResource>,
    english: Option<FluentBundle<FluentResource>>,
}

impl Locale {
    pub fn load(lang: Lang) -> Locale {
        // The game's own translations, then each loaded mod's on top.
        let mut dirs = vec![locales_dir()];
        dirs.extend(crate::mods::get().locale_dirs());
        let english = (lang != Lang::En).then(|| bundle_from_dirs(&dirs, Lang::En));
        Locale {
            lang,
            bundle: bundle_from_dirs(&dirs, lang),
            english,
        }
    }

    fn format(&self, id: &str, args: Option<&FluentArgs>) -> Option<String> {
        std::iter::once(&self.bundle)
            .chain(self.english.as_ref())
            .find_map(|b| format_in(b, id, args))
    }

    /// A message in this language only (no English fallback).
    fn own(&self, id: &str) -> Option<String> {
        format_in(&self.bundle, id, None)
    }
}

fn format_in(
    bundle: &FluentBundle<FluentResource>,
    id: &str,
    args: Option<&FluentArgs>,
) -> Option<String> {
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    let out = bundle
        .format_pattern(pattern, args, &mut errors)
        .into_owned();
    for e in errors {
        warn!("Fluent error in '{id}': {e}");
    }
    Some(out)
}

/// Messages for `lang` from each folder in turn; a later folder's message replaces an earlier
/// one with the same id. The first folder is the game's own and should have the language.
fn bundle_from_dirs(dirs: &[PathBuf], lang: Lang) -> FluentBundle<FluentResource> {
    let langid: LanguageIdentifier = lang.code().parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    // Unicode isolation marks around arguments would show up as boxes in some fonts, and Parley
    // resolves the direction of numbers and names in Arabic text well without them.
    bundle.set_use_isolating(false);
    for (n, dir) in dirs.iter().enumerate() {
        let folder = dir.join(lang.code());
        let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
            .map(|rd| {
                rd.filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        if files.is_empty() && n == 0 {
            warn!("No translations found in {}", folder.display());
        }
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else {
                warn!("Could not read {}", path.display());
                continue;
            };
            let res = match FluentResource::try_new(text) {
                Ok(r) => r,
                Err((r, errs)) => {
                    for e in errs {
                        warn!("{}: {e:?}", path.display());
                    }
                    r
                }
            };
            if n == 0 {
                if let Err(errs) = bundle.add_resource(res) {
                    for e in errs {
                        warn!("{}: {e}", path.display());
                    }
                }
            } else {
                // A mod may replace any of the game's messages.
                bundle.add_resource_overriding(res);
            }
        }
    }
    bundle
}

/// `assets/locales`, next to `assets/data`.
pub fn locales_dir() -> PathBuf {
    crate::sim_plugin::data_dir()
        .parent()
        .map(|p| p.join("locales"))
        .unwrap_or_else(|| PathBuf::from("assets/locales"))
}

static LOCALE: LazyLock<RwLock<Locale>> = LazyLock::new(|| RwLock::new(Locale::load(Lang::En)));

/// Build `FluentArgs` inline: `targs! { "name" => value, "count" => 3 }`.
#[macro_export]
macro_rules! targs {
    ($($k:literal => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut a = fluent_bundle::FluentArgs::new();
        $(a.set($k, $v);)*
        a
    }};
}

/// A message in the current language.
pub fn t(id: &str) -> String {
    let loc = LOCALE.read().unwrap_or_else(|e| e.into_inner());
    loc.format(id, None).unwrap_or_else(|| id.to_string())
}

/// A message with arguments in the current language.
pub fn tf(id: &str, args: &FluentArgs) -> String {
    let loc = LOCALE.read().unwrap_or_else(|e| e.into_inner());
    loc.format(id, Some(args)).unwrap_or_else(|| id.to_string())
}

/// A translation of game data, or the English text from the data files.
fn data_text(id: &str, english: &str) -> String {
    let loc = LOCALE.read().unwrap_or_else(|e| e.into_inner());
    loc.own(id).unwrap_or_else(|| english.to_string())
}

pub fn current() -> Lang {
    LOCALE.read().unwrap_or_else(|e| e.into_inner()).lang
}

/// Switch language now. Also update the `CurrentLang` resource so the UI relabels.
pub fn set_language(lang: Lang) {
    let loc = Locale::load(lang);
    *LOCALE.write().unwrap_or_else(|e| e.into_inner()) = loc;
}

pub fn species_name(def: &SpeciesDef) -> String {
    data_text(&format!("species-{}", def.id), &def.name)
}

pub fn species_fact(def: &SpeciesDef) -> String {
    data_text(&format!("species-{}-fact", def.id), &def.fact)
}

pub fn goal_title(g: &GoalDef) -> String {
    data_text(&format!("goal-{}-title", g.id), &g.title)
}

pub fn goal_text(g: &GoalDef) -> String {
    data_text(&format!("goal-{}-text", g.id), &g.text)
}

pub fn goal_done(g: &GoalDef) -> String {
    data_text(&format!("goal-{}-done", g.id), &g.done_line)
}

pub fn achievement_title(a: &sim::achievements::AchievementDef) -> String {
    data_text(&format!("ach-{}-title", a.id), &a.title)
}

pub fn achievement_text(a: &sim::achievements::AchievementDef) -> String {
    data_text(&format!("ach-{}-text", a.id), &a.text)
}

pub fn endgame_title(e: &EndgameDef) -> String {
    data_text(&format!("endgame-{}-title", e.id), &e.title)
}

pub fn endgame_text(e: &EndgameDef) -> String {
    data_text(&format!("endgame-{}-text", e.id), &e.text)
}

pub fn endgame_done(e: &EndgameDef) -> String {
    data_text(&format!("endgame-{}-done", e.id), &e.done_line)
}

/// A god's name, from `gods.ron`'s id.
pub fn god_name(sim: &sim::Sim, god: usize) -> String {
    t(&format!("god-{}", sim.data.gods.gods[god].id))
}

/// A prank's one-line speech bubble.
pub fn prank_line(sim: &sim::Sim, prank: usize) -> String {
    t(&format!("prank-{}-line", sim.data.gods.pranks[prank].id))
}

/// A prank's story for the log and the Book of Pranks, with its true fact.
pub fn prank_story(sim: &sim::Sim, prank: usize) -> String {
    t(&format!("prank-{}", sim.data.gods.pranks[prank].id))
}

pub fn season(s: Season) -> String {
    t(match s {
        Season::Spring => "season-spring",
        Season::Summer => "season-summer",
        Season::Autumn => "season-autumn",
        Season::Winter => "season-winter",
    })
}

pub fn band(b: Band) -> String {
    t(match b {
        Band::Sunlit => "band-sunlit",
        Band::Twilight => "band-twilight",
        Band::Midnight => "band-midnight",
        Band::Abyss => "band-abyss",
        Band::Seafloor => "band-seafloor",
    })
}

pub fn energy(e: Energy) -> String {
    t(match e {
        Energy::Light => "energy-light",
        Energy::Sulfide => "energy-sulfide",
        Energy::Methane => "energy-methane",
    })
}

fn branch_key(b: Branch) -> &'static str {
    match b {
        Branch::Vents => "vents",
        Branch::Seeps => "seeps",
        Branch::OpenOcean => "open",
        Branch::Kelp => "kelp",
        Branch::Reef => "reef",
        Branch::WhaleFall => "whalefall",
        Branch::Polar => "polar",
    }
}

/// A branch's name inside a sentence ("tier 2, cold seeps").
#[allow(dead_code)]
pub fn branch(b: Branch) -> String {
    t(&format!("branch-{}", branch_key(b)))
}

/// A branch's codex tab label.
pub fn branch_tab(b: Branch) -> String {
    t(&format!("tab-{}", branch_key(b)))
}

pub fn start_label(s: Start) -> String {
    t(match s {
        Start::Vents => "start-vents",
        Start::Seeps => "start-seeps",
        Start::OpenOcean => "start-open",
        Start::Kelp => "start-kelp",
        Start::Reef => "start-reef",
        Start::WhaleFall => "start-whalefall",
        Start::Polar => "start-polar",
    })
}

/// Join a list with the language's separator.
pub fn list(items: &[String]) -> String {
    items.join(&t("list-sep"))
}

pub fn command_error(e: &CommandError) -> String {
    match e {
        CommandError::NotEnoughGlory { have, need } => tf(
            "err-not-enough-glory",
            &targs! { "have" => have.floor() as i64, "need" => need.round() as i64 },
        ),
        CommandError::OnCooldown { ticks } => tf("err-cooldown", &targs! { "ticks" => *ticks }),
        CommandError::OutOfBounds => t("err-out-of-bounds"),
        CommandError::NoSunlitWater => t("err-no-sunlit-water"),
        CommandError::AlreadyShallow => t("err-already-shallow"),
        CommandError::Locked => t("err-locked"),
        CommandError::WrongSeason(s) => tf("err-wrong-season", &targs! { "season" => season(*s) }),
        CommandError::NeedsSpringTide => t("err-needs-spring-tide"),
        CommandError::NoSlope => t("err-no-slope"),
        CommandError::VentHere => t("err-vent-here"),
    }
}

/// A power's short name.
pub fn power_name(p: sim::Power) -> String {
    use sim::Power::*;
    t(match p {
        EarthShake => "power-earth-shake",
        StirCurrents => "power-stir-currents",
        SeedWaters => "power-seed-waters",
        RaiseSeabed => "power-raise-seabed",
        HalcyonDays => "power-halcyon-days",
        SpringTide => "power-spring-tide",
        SerpentineVent => "power-serpentine-vent",
        ShrugShelf => "power-shrug-shelf",
        AeolusWinds => "power-aeolus-winds",
        TritonsConch => "power-tritons-conch",
        Proteus => "power-proteus",
    })
}

/// Uppercase for all-caps labels. Greek drops the accent (tonos) in capitals, and an accented
/// vowel that kept the next ι or υ out of a diphthong gives it a diaeresis instead
/// («τσάι» becomes «ΤΣΑΪ»). Other scripts just uppercase.
pub fn upper(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        let after_accented = i > 0 && matches!(chars[i - 1], 'ά' | 'έ' | 'ό' | 'Ά' | 'Έ' | 'Ό');
        let mapped = match c {
            'ά' | 'Ά' => 'Α',
            'έ' | 'Έ' => 'Ε',
            'ή' | 'Ή' => 'Η',
            'ί' | 'Ί' => 'Ι',
            'ό' | 'Ό' => 'Ο',
            'ύ' | 'Ύ' => 'Υ',
            'ώ' | 'Ώ' => 'Ω',
            'ΐ' | 'ϊ' => 'Ϊ',
            'ΰ' | 'ϋ' => 'Ϋ',
            'ι' if after_accented => 'Ϊ',
            'υ' if after_accented => 'Ϋ',
            _ => {
                out.extend(c.to_uppercase());
                continue;
            }
        };
        out.push(mapped);
    }
    out
}

/// The language the game is showing, for change detection.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentLang(pub Lang);

/// Where earlier builds kept the language choice; read once so it carries over into
/// settings.ron.
fn legacy_language_file() -> PathBuf {
    crate::sim_plugin::save_dir().join("language.txt")
}

/// `SEA_KEEPER_LANG`, then the choice saved in settings, then the old language.txt, then the
/// language picked in Steam (Steam builds), then the system language, then English.
fn initial_language(saved: Option<&str>) -> Lang {
    crate::appenv::var("LANG")
        .ok()
        .and_then(|c| Lang::from_code(&c))
        .or_else(|| saved.and_then(Lang::from_code))
        .or_else(|| {
            std::fs::read_to_string(legacy_language_file())
                .ok()
                .and_then(|c| Lang::from_code(c.trim()))
        })
        .or_else(|| crate::steam::language().and_then(Lang::from_code))
        .or_else(|| {
            sys_locale::get_locales()
                .filter_map(|c| Lang::from_code(&c))
                .next()
        })
        .unwrap_or_default()
}

/// Switch language, remember the choice in settings, and tell the UI.
pub fn choose_language(lang: Lang, current: &mut CurrentLang, settings: &mut Settings) {
    set_language(lang);
    settings.language = Some(lang.code().to_string());
    current.0 = lang;
}

/// Font files under `assets/fonts`, in fallback order. Each covers the scripts its name says.
const FONT_FILES: [&str; 6] = [
    "fonts/NotoSans-Regular.ttf",
    "fonts/NotoSansArabic-Regular.ttf",
    "fonts/NotoSansDevanagari-Regular.ttf",
    "fonts/NotoSansBengali-Regular.ttf",
    "fonts/NotoSansKR-Regular.ttf",
    "fonts/NotoSansSC-Regular.ttf",
];

/// The family names inside those files, as a CSS-style fallback list. Parley picks, for each
/// character, the first family that has it.
const FAMILIES_CJK_KO: &str = "'Noto Sans', 'Noto Sans Arabic', 'Noto Sans Devanagari', \
     'Noto Sans Bengali', 'Noto Sans KR', 'Noto Sans SC'";
const FAMILIES_CJK_ZH: &str = "'Noto Sans', 'Noto Sans Arabic', 'Noto Sans Devanagari', \
     'Noto Sans Bengali', 'Noto Sans SC', 'Noto Sans KR'";

/// Keeps the bundled fonts loaded.
#[derive(Resource)]
#[allow(dead_code)]
struct UiFonts(Vec<Handle<Font>>);

/// UI text style at a size, using the bundled fonts.
/// Every text size is scaled by this, on top of the interface size setting (UiScale), so the
/// layout code can keep its design sizes.
pub const TEXT_SCALE: f32 = 1.12;

pub fn font(size: f32) -> TextFont {
    let families = if current() == Lang::Zh {
        FAMILIES_CJK_ZH
    } else {
        FAMILIES_CJK_KO
    };
    TextFont {
        font: FontSource::families(families),
        font_size: FontSize::Px((size * TEXT_SCALE * 2.0).round() / 2.0),
        ..default()
    }
}

/// Text layout that starts at the reading edge: left for most languages, right for Arabic and Urdu.
#[allow(dead_code)]
pub fn layout() -> TextLayout {
    TextLayout::justify(Justify::Start)
}

pub struct I18nPlugin;

impl Plugin for I18nPlugin {
    fn build(&self, app: &mut App) {
        let saved = app
            .world()
            .get_resource::<Settings>()
            .and_then(|s| s.language.clone());
        let lang = initial_language(saved.as_deref());
        set_language(lang);
        app.insert_resource(CurrentLang(lang))
            .add_systems(Startup, load_fonts);
    }
}

fn load_fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(UiFonts(
        FONT_FILES
            .iter()
            .map(|f| assets.load(crate::mods::asset(f)))
            .collect(),
    ));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap};

    pub(crate) fn message_ids(lang: Lang) -> BTreeSet<String> {
        let folder = locales_dir().join(lang.code());
        let mut ids = BTreeSet::new();
        for entry in std::fs::read_dir(&folder).expect("locale folder") {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|x| x != "ftl") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let res = FluentResource::try_new(text)
                .unwrap_or_else(|(_, e)| panic!("{} does not parse: {e:?}", path.display()));
            for entry in res.entries() {
                if let fluent_syntax::ast::Entry::Message(m) = entry {
                    // Fluent keeps the first of two messages with one id and drops the other,
                    // so a second one is always a mistake.
                    let id = m.id.name.to_string();
                    assert!(
                        ids.insert(id.clone()),
                        "{} has `{id}` twice",
                        folder.display()
                    );
                }
            }
        }
        ids
    }

    fn data() -> sim::GameData {
        sim::data::load_dir(crate::sim_plugin::data_dir()).expect("game data")
    }

    /// Every language has every English message and a translation of every species and goal,
    /// and nothing extra.
    #[test]
    fn translations_complete() {
        let english = message_ids(Lang::En);
        let data = data();
        let mut problems = Vec::new();
        for lang in Lang::ALL.into_iter().skip(1) {
            let ids = message_ids(lang);
            let mut wanted = english.clone();
            for s in &data.species {
                wanted.insert(format!("species-{}", s.id));
                wanted.insert(format!("species-{}-fact", s.id));
            }
            for g in &data.goals {
                for part in ["title", "text", "done"] {
                    wanted.insert(format!("goal-{}-{part}", g.id));
                }
            }
            for e in &data.endgames.endgames {
                for part in ["title", "text", "done"] {
                    wanted.insert(format!("endgame-{}-{part}", e.id));
                }
            }
            for a in &data.achievements {
                for part in ["title", "text"] {
                    wanted.insert(format!("ach-{}-{part}", a.id));
                }
            }
            for id in wanted.difference(&ids) {
                problems.push(format!("{}: missing {id}", lang.code()));
            }
            for id in ids.difference(&wanted) {
                problems.push(format!("{}: unknown {id}", lang.code()));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// Every message formats without errors in every language.
    #[test]
    fn messages_format() {
        let args = targs! {
            "mult" => 3, "glory" => 12, "season" => "S", "year" => 2, "speed" => "1x",
            "overlay" => "o", "band" => "b", "settled" => 3, "total" => 49, "power" => "p",
            "key" => 1, "name" => "n", "cost" => 40, "weeks" => 2, "reason" => "r",
            "have" => 1, "need" => 2, "ticks" => 3, "title" => "t", "reward" => 10,
            "text" => "x", "mark" => "#", "tier" => 2, "branch" => "v", "state" => "s",
            "biomass" => "1.0", "mvp" => 20, "times" => "2.5", "count" => 1, "needed" => 3, "percent" => 50,
            "food" => "f", "eaters" => "e", "bands" => "b", "low" => 1, "high" => 30,
            "zones" => 1, "fact" => "f", "energy" => "e", "x" => 1, "y" => 2, "depth" => 300,
            "temp" => 4, "n" => "1.0", "fe" => "0.10", "si" => "1.0", "h2s" => "0.0",
            "methane" => "", "life" => "l", "error" => "e", "flavor" => "f",
            "species" => "s", "line" => "l", "income" => 5, "arriving" => 1, "could" => 2,
            "seasons" => 2, "cores" => 4, "ram" => 8, "gpu" => "g",
            "lines" => "l", "ago" => "a", "start" => "s", "size" => "8x8", "minutes" => 5, "god" => "g", "gods" => "g", "pct" => 50,
            "pan" => "WASD", "updown" => "R/F", "turn" => "Q/E", "powers" => "1-4",
            "prev" => "LB", "next" => "RB",
            "pause" => "Space", "slice" => "[ ]", "saveload" => "F5/F9", "mute" => "M",
            "version" => "0.4.0", "current" => "0.3.0", "done" => "1.0", "detail" => "d",
            "file" => "f", "wanted" => "w", "loaded" => "l",
            "fps" => 60,
            "path" => "/tmp/crash.txt",
            "code" => "ABCD-EFGH-JKMN", "date" => "2026-12-14", "years" => 10,
            "list" => "a, b", "who" => "w",
        };
        for lang in Lang::ALL {
            let loc = Locale::load(lang);
            for id in message_ids(lang) {
                let pattern = loc.bundle.get_message(&id).unwrap().value().unwrap();
                let mut errors = Vec::new();
                let _ = loc.bundle.format_pattern(pattern, Some(&args), &mut errors);
                assert!(errors.is_empty(), "{} {id}: {errors:?}", lang.code());
            }
        }
    }

    /// Every character in every translation has a glyph in the bundled fonts.
    #[test]
    fn fonts_cover_all_text() {
        use skrifa::MetadataProvider;
        let fonts_dir = locales_dir().parent().unwrap().join("fonts");
        let blobs: Vec<Vec<u8>> = FONT_FILES
            .iter()
            .map(|f| {
                let name = f.trim_start_matches("fonts/");
                std::fs::read(fonts_dir.join(name)).expect("font file")
            })
            .collect();
        let maps: Vec<skrifa::FontRef> = blobs
            .iter()
            .map(|b| skrifa::FontRef::new(b).expect("font parses"))
            .collect();
        let covered = |c: char| c.is_control() || maps.iter().any(|f| f.charmap().map(c).is_some());
        let mut missing: HashMap<String, BTreeSet<char>> = HashMap::new();
        let data = data();
        let mut texts: Vec<(String, String)> = data
            .species
            .iter()
            .flat_map(|s| [s.name.clone(), s.fact.clone()])
            .chain(
                data.goals
                    .iter()
                    .flat_map(|g| [g.title.clone(), g.text.clone(), g.done_line.clone()]),
            )
            .chain(
                data.achievements
                    .iter()
                    .flat_map(|a| [a.title.clone(), a.text.clone()]),
            )
            .map(|t| ("data".to_string(), t))
            .collect();
        for lang in Lang::ALL {
            let folder = locales_dir().join(lang.code());
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                texts.push((
                    lang.code().to_string(),
                    std::fs::read_to_string(&path).unwrap(),
                ));
            }
        }
        for (src, text) in texts {
            for c in text.chars().filter(|c| !covered(*c)) {
                missing.entry(src.clone()).or_default().insert(c);
            }
        }
        assert!(
            missing.is_empty(),
            "characters without a glyph (run tools/subset_fonts.py): {missing:?}"
        );
    }

    #[test]
    fn greek_capitals_drop_accents() {
        assert_eq!(upper("Επόμενη πρόκληση"), "ΕΠΟΜΕΝΗ ΠΡΟΚΛΗΣΗ");
        assert_eq!(upper("Νερό"), "ΝΕΡΟ");
        assert_eq!(upper("τσάι"), "ΤΣΑΪ");
        assert_eq!(upper("Πρωτεΐνη"), "ΠΡΩΤΕΪΝΗ");
        assert_eq!(upper("Next challenge"), "NEXT CHALLENGE");
    }

    #[test]
    fn language_codes() {
        assert_eq!(Lang::from_code("ko_KR.UTF-8"), Some(Lang::Ko));
        assert_eq!(Lang::from_code("zh-Hans-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_code("pt-PT"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("es-419"), Some(Lang::Es));
        assert_eq!(Lang::from_code("el_GR.UTF-8"), Some(Lang::El));
        assert_eq!(Lang::from_code("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("ru_RU.UTF-8"), Some(Lang::Ru));
        assert_eq!(Lang::from_code("bn-IN"), Some(Lang::Bn));
        assert_eq!(Lang::from_code("ur-PK"), Some(Lang::Ur));
        assert_eq!(Lang::from_code("in-ID"), Some(Lang::Id));
        assert_eq!(Lang::from_code("de-DE"), None);
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
    }
}
