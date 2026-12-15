//! Mods in the game: find them in the mods folder, pick which load and in what order, and point
//! game data, translations, sounds and icons at them. Merging and checking the data is
//! `sim::mods`; the format is described in `docs/modding/README.md`.
//!
//! Everything is decided once, at startup ([`init`], called from `main` before the app is
//! built), because data, translations and asset sources are all read early. Changes on the
//! Mods page are saved and apply the next time the game starts.
//!
//! A mod's other files replace the game's file at the same path under `assets`, such as
//! `audio/ambient.ogg` or `icons/power_shake.png`. Load those through [`asset`].

use crate::i18n::font;
use crate::settings::{
    LABEL_W, PANEL_W, Settings, SettingsAction, note, row, settings_button, text,
};
use crate::ui::{INK, QUIET};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde::{Deserialize, Serialize};
use sim::GameData;
use sim::mods::{FoundMod, Outcome};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// One mod in the player's load order, saved in `settings.ron`.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ModChoice {
    pub id: String,
    pub enabled: bool,
}

/// The mods folder: `mods` next to `settings.ron`, or `SEA_KEEPER_MODS_DIR`.
pub fn mods_dir() -> PathBuf {
    if let Some(dir) = crate::appenv::var_os("MODS_DIR") {
        return PathBuf::from(dir);
    }
    crate::settings::settings_path().with_file_name("mods")
}

/// The load order: saved choices for mods that are still in the folder, in their saved order,
/// then mods new to the folder, switched on.
pub fn order(saved: &[ModChoice], found: &[FoundMod]) -> Vec<ModChoice> {
    let mut list: Vec<ModChoice> = saved
        .iter()
        .filter(|c| found.iter().any(|f| f.id == c.id))
        .cloned()
        .collect();
    for f in found {
        if !list.iter().any(|c| c.id == f.id) {
            list.push(ModChoice {
                id: f.id.clone(),
                enabled: true,
            });
        }
    }
    list
}

/// Ids of the mods that load, in order.
fn enabled_ids(list: &[ModChoice], found: &[FoundMod]) -> Vec<String> {
    list.iter()
        .filter(|c| c.enabled)
        .filter(|c| found.iter().any(|f| f.id == c.id && f.manifest.is_ok()))
        .map(|c| c.id.clone())
        .collect()
}

/// How a mod fared at startup.
#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    Off,
    Loaded,
    /// Its manifest or data would not read or check; the game runs without it.
    Failed(String),
}

/// What this run of the game loaded.
pub struct Mods {
    /// Every mod in the folder.
    pub found: Vec<FoundMod>,
    /// Ids of the mods that would load with the settings as they were at startup.
    pub wanted: Vec<String>,
    /// Ids of the mods that loaded, in load order, with their folders.
    pub active: Vec<(String, PathBuf)>,
    pub status: HashMap<String, Status>,
    /// Fingerprint of the data the loaded mods change, for sea codes (see
    /// [`sim::mods::fingerprint`]). `None` when none change it.
    pub fingerprint: Option<u32>,
    /// The game data with every loaded mod applied.
    pub data: GameData,
    /// A mod's replacement file for each asset path (index into `active`; the last mod wins).
    assets: HashMap<String, usize>,
}

impl Mods {
    pub fn status(&self, id: &str) -> Status {
        self.status.get(id).cloned().unwrap_or(Status::Off)
    }

    /// Ids of the loaded mods, for saving with a world.
    pub fn active_ids(&self) -> Vec<String> {
        self.active.iter().map(|(id, _)| id.clone()).collect()
    }

    /// The folders holding loaded mods' translations, in load order.
    pub fn locale_dirs(&self) -> Vec<PathBuf> {
        self.active
            .iter()
            .map(|(_, d)| d.join("locales"))
            .filter(|d| d.is_dir())
            .collect()
    }

    /// The settings choose a different set or order of mods than this run loaded.
    pub fn needs_restart(&self, settings: &Settings) -> bool {
        enabled_ids(&order(&settings.mods, &self.found), &self.found) != self.wanted
    }
}

static MODS: OnceLock<Mods> = OnceLock::new();

/// Find and load mods for this run. Call once, before the app is built.
pub fn init(settings: &Settings) -> &'static Mods {
    MODS.get_or_init(|| {
        let off = crate::appenv::var("NO_MODS").is_ok_and(|v| !v.is_empty() && v != "0");
        let found = if off {
            Vec::new()
        } else {
            sim::mods::scan(&mods_dir())
        };
        load(found, &settings.mods)
    })
}

/// This run's mods. Without [`init`] (tests, tools), no mods.
pub fn get() -> &'static Mods {
    MODS.get_or_init(|| load(Vec::new(), &[]))
}

fn load(found: Vec<FoundMod>, saved: &[ModChoice]) -> Mods {
    let base = match sim::data::load_dir(crate::sim_plugin::data_dir()) {
        Ok(d) => d,
        Err(e) => panic!("Could not load game data: {e}"),
    };
    let list = order(saved, &found);
    let wanted = enabled_ids(&list, &found);
    let mut status = HashMap::new();
    for f in &found {
        if let Err(e) = &f.manifest {
            status.insert(f.id.clone(), Status::Failed(e.clone()));
        }
    }
    let tried: Vec<(String, PathBuf)> = wanted
        .iter()
        .filter_map(|id| found.iter().find(|f| &f.id == id))
        .map(|f| (f.id.clone(), f.dir.clone()))
        .collect();
    let (data, outcomes) = sim::mods::apply_all(base, &tried);
    let mut active = Vec::new();
    for ((id, dir), outcome) in tried.into_iter().zip(outcomes) {
        match outcome {
            Outcome::Applied(files) => {
                info!("mod '{id}' loaded ({} data files)", files.len());
                status.insert(id.clone(), Status::Loaded);
                active.push((id, dir));
            }
            Outcome::Failed(e) => {
                warn!("mod '{id}' was skipped: {e}");
                status.insert(id, Status::Failed(e));
            }
        }
    }
    let fingerprint = sim::mods::fingerprint(&active);
    let mut assets = HashMap::new();
    for (i, (_, dir)) in active.iter().enumerate() {
        for rel in asset_files(dir) {
            assets.insert(rel, i);
        }
    }
    Mods {
        found,
        wanted,
        active,
        status,
        fingerprint,
        data,
        assets,
    }
}

/// Files in a mod that stand in for game assets: everything except the manifest, data and
/// translations. Paths relative to the mod, with `/` separators.
fn asset_files(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.filter_map(|e| e.ok()) {
            let path = e.path();
            if path.is_dir() {
                if depth < 8 {
                    walk(root, &path, depth + 1, out);
                }
            } else if let Ok(rel) = path.strip_prefix(root) {
                let rel: Vec<_> = rel.iter().map(|c| c.to_string_lossy()).collect();
                out.push(rel.join("/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, 0, &mut out);
    out.retain(|p| {
        p != sim::mods::MANIFEST && !p.starts_with("data/") && !p.starts_with("locales/")
    });
    out.sort();
    out
}

fn source_name(i: usize) -> String {
    format!("mod{i}")
}

/// The path to load a game asset from: a loaded mod's replacement if there is one, else the
/// game's own file.
pub fn asset(path: &str) -> String {
    match get().assets.get(path) {
        Some(&i) => format!("{}://{path}", source_name(i)),
        None => path.to_string(),
    }
}

/// Make each loaded mod's folder an asset source. Must run before `DefaultPlugins`.
pub fn register_sources(app: &mut App) {
    use bevy::asset::io::AssetSourceBuilder;
    for (i, (_, dir)) in get().active.iter().enumerate() {
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.clone());
        app.register_asset_source(
            source_name(i),
            AssetSourceBuilder::platform_default(&dir.to_string_lossy(), None),
        );
    }
}

// ---------------------------------------------------------------------------------------
// The Mods page in settings
// ---------------------------------------------------------------------------------------

/// A change on the Mods page. `index` is a position in the load order.
pub fn apply_action(settings: &mut Settings, action: SettingsAction) {
    let found = &get().found;
    let mut list = order(&settings.mods, found);
    match action {
        SettingsAction::ModToggle(i) => {
            if let Some(c) = list.get_mut(i as usize) {
                c.enabled = !c.enabled;
            }
        }
        SettingsAction::ModMove(i, dir) => {
            let i = i as usize;
            let j = i as i64 + dir as i64;
            if i < list.len() && j >= 0 && (j as usize) < list.len() {
                list.swap(i, j as usize);
            }
        }
        _ => return,
    }
    settings.mods = list;
}

fn plain(s: String, size: f32, color: Color, width: f32) -> impl Bundle {
    (
        Text::new(s),
        font(size),
        TextColor(color),
        Node {
            width: px(width),
            ..default()
        },
    )
}

pub fn mods_page(b: &mut ChildSpawnerCommands, s: &Settings) {
    let mods = get();
    note(b, "mods-intro");
    let list = order(&s.mods, &mods.found);
    if list.is_empty() {
        b.spawn(plain(text("mods-none"), 15.0, INK, PANEL_W - 48.0))
            .insert(Node {
                margin: UiRect::vertical(px(14)),
                ..default()
            });
    }
    let last = list.len().saturating_sub(1);
    for (i, choice) in list.iter().enumerate() {
        let Some(found) = mods.found.iter().find(|f| f.id == choice.id) else {
            continue;
        };
        let manifest = found.manifest.as_ref().ok();
        let version = manifest.map(|m| m.version.trim()).unwrap_or_default();
        let title = if version.is_empty() {
            found.name().to_string()
        } else {
            format!("{} {version}", found.name())
        };
        let (state, color) = match mods.status(&choice.id) {
            Status::Failed(_) => (text("mods-failed"), crate::ui::theme::RED),
            Status::Loaded if choice.enabled => (text("mods-loaded"), crate::ui::theme::GREEN),
            Status::Loaded => (text("mods-off-next"), QUIET),
            Status::Off if choice.enabled => (text("mods-on-next"), crate::ui::theme::GOLD),
            Status::Off => (text("mods-off"), QUIET),
        };
        let i8 = i.min(u8::MAX as usize) as u8;
        b.spawn(row()).with_children(|r| {
            r.spawn(plain(title, 15.0, INK, LABEL_W));
            r.spawn(plain(state, 13.0, color, 150.0));
            let on = text(if choice.enabled {
                "settings-on"
            } else {
                "settings-off"
            });
            r.spawn(settings_button(SettingsAction::ModToggle(i8), on, 90.0));
            if i > 0 {
                r.spawn(settings_button(
                    SettingsAction::ModMove(i8, -1),
                    "▲".into(),
                    36.0,
                ));
            } else {
                r.spawn(Node {
                    width: px(36),
                    ..default()
                });
            }
            if i < last {
                r.spawn(settings_button(
                    SettingsAction::ModMove(i8, 1),
                    "▼".into(),
                    36.0,
                ));
            }
        });
        // What went wrong, else what the mod says about itself.
        let detail = match mods.status(&choice.id) {
            Status::Failed(e) => Some((e, crate::ui::theme::RED)),
            _ => manifest
                .map(|m| {
                    let by = m.author.trim();
                    let d = m.description.trim();
                    match (by.is_empty(), d.is_empty()) {
                        (true, _) => d.to_string(),
                        (false, true) => by.to_string(),
                        (false, false) => format!("{by}: {d}"),
                    }
                })
                .filter(|d| !d.is_empty())
                .map(|d| (d, QUIET)),
        };
        if let Some((d, c)) = detail {
            b.spawn(plain(d, 12.0, c, PANEL_W - 48.0)).insert(Node {
                margin: UiRect::bottom(px(6)),
                max_width: px(PANEL_W - 48.0),
                ..default()
            });
        }
    }
    if mods.needs_restart(s) {
        b.spawn(plain(
            text("mods-restart"),
            13.0,
            crate::ui::theme::GOLD,
            PANEL_W - 48.0,
        ))
        .insert(Node {
            margin: UiRect::top(px(8)),
            ..default()
        });
    }
    b.spawn(row())
        .insert(Node {
            margin: UiRect::top(px(12)),
            column_gap: px(8),
            ..default()
        })
        .with_children(|r| {
            r.spawn(settings_button(
                SettingsAction::OpenModsFolder,
                text("mods-open-folder"),
                220.0,
            ));
        });
    b.spawn(plain(
        format!("{}\n{}", text("mods-where"), mods_dir().display()),
        12.0,
        QUIET,
        PANEL_W - 48.0,
    ));
}

pub struct ModsPlugin;

impl Plugin for ModsPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_open_folder);
    }
}

fn on_open_folder(ev: On<Activate>, actions: Query<&SettingsAction>) {
    if let Ok(SettingsAction::OpenModsFolder) = actions.get(ev.entity) {
        crate::telemetry::open_folder(&mods_dir());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(id: &str) -> FoundMod {
        FoundMod {
            id: id.into(),
            dir: PathBuf::from(id),
            manifest: Ok(Default::default()),
        }
    }

    fn choice(id: &str, enabled: bool) -> ModChoice {
        ModChoice {
            id: id.into(),
            enabled,
        }
    }

    #[test]
    fn order_keeps_saved_order_and_adds_new_mods_switched_on() {
        let f = [found("a"), found("b"), found("c")];
        let saved = [choice("c", false), choice("gone", true), choice("a", true)];
        assert_eq!(
            order(&saved, &f),
            [choice("c", false), choice("a", true), choice("b", true)]
        );
        assert_eq!(enabled_ids(&order(&saved, &f), &f), ["a", "b"]);
    }

    #[test]
    fn a_mod_without_a_readable_manifest_never_loads() {
        let mut bad = found("bad");
        bad.manifest = Err("oops".into());
        let f = [bad, found("ok")];
        assert_eq!(enabled_ids(&order(&[], &f), &f), ["ok"]);
    }

    #[test]
    fn example_mod_loads_with_translations_and_assets() {
        let root = std::env::temp_dir().join(format!("sk-game-mods-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/modding/example-mod");
        let dir = root.join("example-mod");
        copy_dir(&example, &dir);
        std::fs::create_dir_all(dir.join("audio")).unwrap();
        std::fs::write(dir.join("audio/ambient.ogg"), b"not really ogg").unwrap();
        let mods = load(sim::mods::scan(&root), &[]);
        assert_eq!(mods.status("example-mod"), Status::Loaded);
        assert!(mods.data.species.iter().any(|s| s.id == "lantern_shrimp"));
        // It changes the data, so sea codes made with it say so.
        assert!(mods.fingerprint.is_some());
        assert_eq!(load(Vec::new(), &[]).fingerprint, None);
        assert_eq!(mods.locale_dirs(), [dir.join("locales")]);
        assert_eq!(
            mods.assets.keys().collect::<Vec<_>>(),
            [&"audio/ambient.ogg".to_string()]
        );
        // Switching it off needs a restart; leaving it as it is does not.
        let mut s = Settings::default();
        assert!(!mods.needs_restart(&s));
        s.mods = vec![choice("example-mod", false)];
        assert!(mods.needs_restart(&s));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                copy_dir(&p, &to.join(e.file_name()));
            } else {
                std::fs::copy(&p, to.join(e.file_name())).unwrap();
            }
        }
    }
}
