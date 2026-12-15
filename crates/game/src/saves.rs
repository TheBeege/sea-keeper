//! Worlds and their saves.
//!
//! Each world is one game: a sea started from one branch, with its own seed and map size. A
//! world keeps any number of saves, of three kinds: autosaves (written on the player's
//! interval and on quitting to the title, the newest few kept), one quicksave (F5, loaded by
//! F9), and named manual saves (kept until deleted).
//!
//! On disk, under the save folder (see [`crate::sim_plugin::save_dir`]):
//!
//! ```text
//! worlds/<world id>/world.ron          name, start, map size, seed, times
//! worlds/<world id>/<save id>.bin      the compressed simulation (Sim::save)
//! worlds/<world id>/<save id>.ron      what the menu shows about it
//! ```
//!
//! Before worlds existed there was one `autosave.bin` and one `quicksave.bin` in the save
//! folder. [`Store::migrate_legacy`] moves them into worlds the first time the game starts.

use serde::{Deserialize, Serialize};
use sim::{GameData, Season, Sim, Start};
use std::io;
use std::path::{Path, PathBuf};

/// How many autosaves each world keeps; older ones are deleted as new ones are written.
pub const AUTOSAVES_KEPT: usize = 3;
/// The autosave intervals offered in settings, in minutes of play. 0 is off.
pub const AUTOSAVE_MINUTES: [u32; 7] = [0, 1, 2, 5, 10, 15, 30];

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// What a world is, kept in its `world.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldMeta {
    pub name: String,
    pub start: Start,
    /// Zones per side.
    pub map_size: usize,
    pub seed: u64,
    /// When it was made and last saved, ms since the epoch.
    pub created: u64,
    pub last_played: u64,
    /// Ids of the mods loaded when it was made, in load order. Its saves need the same ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<String>,
    /// Fingerprint of the data those mods changed (see [`sim::mods::fingerprint`]), for the
    /// world's sea code. `None` when no mod changed the data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mods_print: Option<u32>,
    /// Set for a challenge world (the daily sea, or a typed sea code): see
    /// [`crate::challenge`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub challenge: Option<ChallengeMeta>,
}

/// What makes a world a challenge, and how it went.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChallengeMeta {
    /// The daily sea's day (days since 1970-01-01, UTC); `None` for a typed code.
    #[serde(default)]
    pub daily: Option<i64>,
    /// Glory earned in the challenge's years, once they are over.
    #[serde(default)]
    pub score: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveKind {
    Auto,
    Quick,
    Manual,
}

/// What the menu shows about a save, kept next to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveMeta {
    pub kind: SaveKind,
    /// When it was written, ms since the epoch.
    pub written: u64,
    pub year: u32,
    pub season: Season,
    pub glory: f64,
}

impl SaveMeta {
    pub fn of(kind: SaveKind, sim: &Sim) -> SaveMeta {
        SaveMeta {
            kind,
            written: now_ms(),
            year: sim.year(),
            season: sim.season(),
            glory: sim.glory,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveEntry {
    /// File stem inside the world's folder.
    pub id: String,
    pub meta: SaveMeta,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldEntry {
    /// Folder name under `worlds/`.
    pub id: String,
    pub meta: WorldMeta,
    /// Newest first.
    pub saves: Vec<SaveEntry>,
}

impl WorldEntry {
    pub fn latest(&self) -> Option<&SaveEntry> {
        self.saves.first()
    }
}

/// The worlds folder. Cheap to clone and safe to use from the simulation thread.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// The game's worlds folder, `<save dir>/worlds`.
    pub fn open() -> Store {
        Store::at(crate::sim_plugin::save_dir().join("worlds"))
    }

    pub fn at(root: impl Into<PathBuf>) -> Store {
        Store { root: root.into() }
    }

    fn world_dir(&self, world: &str) -> PathBuf {
        self.root.join(world)
    }

    /// Every world that can be read, most recently played first. Saves whose files are
    /// missing or unreadable are left out.
    pub fn list(&self) -> Vec<WorldEntry> {
        let Ok(dirs) = std::fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut worlds: Vec<WorldEntry> = dirs
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|e| self.world(&e.file_name().to_string_lossy()))
            .collect();
        worlds.sort_by(|a, b| {
            b.meta
                .last_played
                .cmp(&a.meta.last_played)
                .then_with(|| a.id.cmp(&b.id))
        });
        worlds
    }

    /// One world and its saves, if it can be read.
    pub fn world(&self, id: &str) -> Option<WorldEntry> {
        let dir = self.world_dir(id);
        let meta: WorldMeta = read_ron(&dir.join("world.ron"))?;
        let mut saves: Vec<SaveEntry> = std::fs::read_dir(&dir)
            .ok()?
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                if path.extension()? != "bin" {
                    return None;
                }
                let stem = path.file_stem()?.to_string_lossy().into_owned();
                let meta: SaveMeta = read_ron(&path.with_extension("ron"))?;
                Some(SaveEntry { id: stem, meta })
            })
            .collect();
        saves.sort_by(|a, b| {
            b.meta
                .written
                .cmp(&a.meta.written)
                .then_with(|| b.id.cmp(&a.id))
        });
        Some(WorldEntry {
            id: id.to_string(),
            meta,
            saves,
        })
    }

    /// The newest save in any world: (world, save). This is what Continue loads.
    pub fn latest(&self) -> Option<(WorldEntry, SaveEntry)> {
        self.list()
            .into_iter()
            .filter_map(|w| {
                let s = w.latest()?.clone();
                Some((w, s))
            })
            .max_by_key(|(_, s)| s.meta.written)
    }

    /// Make a new, empty world folder.
    pub fn create_world(&self, meta: WorldMeta) -> io::Result<WorldEntry> {
        std::fs::create_dir_all(&self.root)?;
        let mut id = format!("world-{}", meta.created);
        let mut n = 1;
        while self.world_dir(&id).exists() {
            n += 1;
            id = format!("world-{}-{n}", meta.created);
        }
        let dir = self.world_dir(&id);
        std::fs::create_dir_all(&dir)?;
        write_atomic(&dir.join("world.ron"), to_ron(&meta).as_bytes())?;
        Ok(WorldEntry {
            id,
            meta,
            saves: Vec::new(),
        })
    }

    pub fn rename_world(&self, world: &str, name: &str) -> io::Result<()> {
        let path = self.world_dir(world).join("world.ron");
        let mut meta: WorldMeta =
            read_ron(&path).ok_or_else(|| io::Error::other("world not found"))?;
        meta.name = name.to_string();
        write_atomic(&path, to_ron(&meta).as_bytes())
    }

    /// Record a challenge world's score.
    pub fn set_challenge_score(&self, world: &str, score: u64) -> io::Result<()> {
        let path = self.world_dir(world).join("world.ron");
        let mut meta: WorldMeta =
            read_ron(&path).ok_or_else(|| io::Error::other("world not found"))?;
        meta.challenge.get_or_insert_default().score = Some(score);
        write_atomic(&path, to_ron(&meta).as_bytes())
    }

    pub fn delete_world(&self, world: &str) -> io::Result<()> {
        if world.is_empty() || world.contains(['/', '\\']) || world.starts_with('.') {
            return Err(io::Error::other("bad world id"));
        }
        std::fs::remove_dir_all(self.world_dir(world))
    }

    /// Write a save of `sim` into a world. Autosaves past [`AUTOSAVES_KEPT`] are deleted,
    /// and the quicksave is replaced.
    pub fn write_save(&self, world: &str, kind: SaveKind, sim: &Sim) -> io::Result<SaveEntry> {
        self.write_bytes(world, SaveMeta::of(kind, sim), &sim.save())
    }

    /// As [`Store::write_save`], from bytes already made by `Sim::save`.
    pub fn write_bytes(&self, world: &str, meta: SaveMeta, bytes: &[u8]) -> io::Result<SaveEntry> {
        let dir = self.world_dir(world);
        let world_path = dir.join("world.ron");
        let mut wmeta: WorldMeta =
            read_ron(&world_path).ok_or_else(|| io::Error::other("world not found"))?;
        let id = match meta.kind {
            SaveKind::Quick => "quick".to_string(),
            SaveKind::Auto => self.fresh_id(&dir, "auto", meta.written),
            SaveKind::Manual => self.fresh_id(&dir, "save", meta.written),
        };
        // The game first, then what describes it: a save without its .ron is never listed.
        write_atomic(&dir.join(format!("{id}.bin")), bytes)?;
        write_atomic(&dir.join(format!("{id}.ron")), to_ron(&meta).as_bytes())?;
        wmeta.last_played = wmeta.last_played.max(meta.written);
        write_atomic(&world_path, to_ron(&wmeta).as_bytes())?;
        if meta.kind == SaveKind::Auto {
            self.prune_autosaves(world);
        }
        Ok(SaveEntry { id, meta })
    }

    fn fresh_id(&self, dir: &Path, prefix: &str, ms: u64) -> String {
        let mut id = format!("{prefix}-{ms}");
        let mut n = 1;
        while dir.join(format!("{id}.bin")).exists() {
            n += 1;
            id = format!("{prefix}-{ms}-{n}");
        }
        id
    }

    fn prune_autosaves(&self, world: &str) {
        let Some(w) = self.world(world) else { return };
        for s in w
            .saves
            .iter()
            .filter(|s| s.meta.kind == SaveKind::Auto)
            .skip(AUTOSAVES_KEPT)
        {
            let _ = self.delete_save(world, &s.id);
        }
    }

    pub fn read_save(&self, world: &str, save: &str) -> io::Result<Vec<u8>> {
        std::fs::read(self.world_dir(world).join(format!("{save}.bin")))
    }

    /// Read and load a save.
    pub fn load(&self, world: &str, save: &str, data: GameData) -> Result<Sim, String> {
        let bytes = self.read_save(world, save).map_err(|e| e.to_string())?;
        Sim::load(&bytes, data).map_err(|e| e.to_string())
    }

    pub fn delete_save(&self, world: &str, save: &str) -> io::Result<()> {
        let dir = self.world_dir(world);
        // The description goes first so a half-deleted save is never listed.
        let _ = std::fs::remove_file(dir.join(format!("{save}.ron")));
        std::fs::remove_file(dir.join(format!("{save}.bin")))
    }

    /// Move the old single `autosave.bin` and `quicksave.bin` from `legacy_dir` into worlds.
    /// Both go into one world when they are the same game (same seed and start). A file that
    /// can't be loaded with this version of the game is left where it is. `name` gives the
    /// new world's name. Returns how many saves were moved.
    pub fn migrate_legacy(
        &self,
        legacy_dir: &Path,
        data: &GameData,
        name: impl Fn(Start) -> String,
    ) -> usize {
        let mut moved = 0;
        let mut made: Vec<(WorldEntry, u64)> = Vec::new();
        for (file, kind) in [
            ("autosave.bin", SaveKind::Auto),
            ("quicksave.bin", SaveKind::Quick),
        ] {
            let path = legacy_dir.join(file);
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let Ok(sim) = Sim::load(&bytes, data.clone()) else {
                continue;
            };
            let written = std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or_else(now_ms);
            let world = match made
                .iter()
                .find(|(w, _)| w.meta.seed == sim.seed && w.meta.start == sim.start)
            {
                Some((w, _)) => w.clone(),
                None => {
                    let meta = WorldMeta {
                        name: name(sim.start),
                        start: sim.start,
                        map_size: sim.world.width,
                        seed: sim.seed,
                        created: written,
                        last_played: written,
                        mods: Vec::new(),
                        mods_print: None,
                        challenge: None,
                    };
                    let Ok(w) = self.create_world(meta) else {
                        continue;
                    };
                    made.push((w.clone(), written));
                    w
                }
            };
            let meta = SaveMeta {
                written,
                ..SaveMeta::of(kind, &sim)
            };
            if self.write_bytes(&world.id, meta, &bytes).is_ok() {
                let _ = std::fs::remove_file(&path);
                moved += 1;
            }
        }
        moved
    }
}

fn to_ron<T: Serialize>(v: &T) -> String {
    ron::ser::to_string_pretty(v, ron::ser::PrettyConfig::default()).unwrap_or_default()
}

fn read_ron<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| ron::from_str(&s).ok())
}

/// Write to a temporary file and rename it over the target, so a crash mid-write never
/// leaves half a save.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("")
    ));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sea-keeper-saves-{tag}-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn data() -> GameData {
        sim::data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap()
    }

    fn small_sim(start: Start, seed: u64) -> Sim {
        let mut d = data();
        d.world.width = 12;
        d.world.height = 12;
        Sim::new(d, seed, start)
    }

    fn world_meta(name: &str, sim: &Sim) -> WorldMeta {
        WorldMeta {
            name: name.into(),
            start: sim.start,
            map_size: sim.world.width,
            seed: sim.seed,
            created: now_ms(),
            last_played: now_ms(),
            mods: Vec::new(),
            mods_print: None,
            challenge: None,
        }
    }

    #[test]
    fn challenge_score_is_kept_and_old_worlds_still_read() {
        let base = scratch("challenge");
        let store = Store::at(&base);
        let sim = small_sim(Start::Kelp, 5);
        let mut meta = world_meta("Daily", &sim);
        meta.challenge = Some(ChallengeMeta {
            daily: Some(20_000),
            score: None,
        });
        let w = store.create_world(meta).unwrap();
        store.write_save(&w.id, SaveKind::Auto, &sim).unwrap();
        store.set_challenge_score(&w.id, 1234).unwrap();
        let read = store.world(&w.id).unwrap();
        let c = read.meta.challenge.unwrap();
        assert_eq!((c.daily, c.score), (Some(20_000), Some(1234)));
        // A world.ron written before challenges existed has no `challenge` field.
        let plain = store.create_world(world_meta("Plain", &sim)).unwrap();
        let text = std::fs::read_to_string(base.join(&plain.id).join("world.ron")).unwrap();
        assert!(!text.contains("challenge"), "{text}");
        assert_eq!(store.world(&plain.id).unwrap().meta.challenge, None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn saves_round_trip_and_list_newest_first() {
        let base = scratch("roundtrip");
        let store = Store::at(base.join("worlds"));
        let mut sim = small_sim(Start::Vents, 7);
        let w = store.create_world(world_meta("Test sea", &sim)).unwrap();
        let first = store.write_save(&w.id, SaveKind::Manual, &sim).unwrap();
        sim.run(5);
        std::thread::sleep(std::time::Duration::from_millis(3));
        let second = store.write_save(&w.id, SaveKind::Manual, &sim).unwrap();
        let listed = store.world(&w.id).unwrap();
        assert_eq!(listed.meta.name, "Test sea");
        assert_eq!(
            listed.saves.iter().map(|s| &s.id).collect::<Vec<_>>(),
            vec![&second.id, &first.id]
        );
        let loaded = store.load(&w.id, &second.id, sim.data.clone()).unwrap();
        assert_eq!(loaded.tick, sim.tick);
        let (lw, ls) = store.latest().unwrap();
        assert_eq!((lw.id, ls.id), (w.id.clone(), second.id));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn autosaves_rotate_and_quicksave_replaces() {
        let base = scratch("rotate");
        let store = Store::at(base.join("worlds"));
        let sim = small_sim(Start::OpenOcean, 3);
        let w = store.create_world(world_meta("Rotating", &sim)).unwrap();
        for _ in 0..(AUTOSAVES_KEPT + 2) {
            store.write_save(&w.id, SaveKind::Auto, &sim).unwrap();
            store.write_save(&w.id, SaveKind::Quick, &sim).unwrap();
        }
        store.write_save(&w.id, SaveKind::Manual, &sim).unwrap();
        let saves = store.world(&w.id).unwrap().saves;
        let count = |k| saves.iter().filter(|s| s.meta.kind == k).count();
        assert_eq!(count(SaveKind::Auto), AUTOSAVES_KEPT);
        assert_eq!(count(SaveKind::Quick), 1);
        assert_eq!(count(SaveKind::Manual), 1);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn rename_and_delete() {
        let base = scratch("delete");
        let store = Store::at(base.join("worlds"));
        let sim = small_sim(Start::Kelp, 1);
        let a = store.create_world(world_meta("A", &sim)).unwrap();
        let b = store.create_world(world_meta("B", &sim)).unwrap();
        assert_ne!(a.id, b.id);
        let s = store.write_save(&a.id, SaveKind::Manual, &sim).unwrap();
        store.rename_world(&a.id, "Renamed").unwrap();
        assert_eq!(store.world(&a.id).unwrap().meta.name, "Renamed");
        store.delete_save(&a.id, &s.id).unwrap();
        assert!(store.world(&a.id).unwrap().saves.is_empty());
        store.delete_world(&b.id).unwrap();
        assert_eq!(store.list().len(), 1);
        assert!(store.delete_world("../x").is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn old_autosave_and_quicksave_move_into_worlds() {
        let base = scratch("legacy");
        let legacy = base.join("saves");
        std::fs::create_dir_all(&legacy).unwrap();
        let mut sim = small_sim(Start::Reef, 42);
        std::fs::write(legacy.join("quicksave.bin"), sim.save()).unwrap();
        sim.run(3);
        std::fs::write(legacy.join("autosave.bin"), sim.save()).unwrap();
        // A different game's file that this version can't read stays put.
        std::fs::write(legacy.join("other.bin"), b"junk").unwrap();

        let store = Store::at(legacy.join("worlds"));
        let moved = store.migrate_legacy(&legacy, &sim.data, |_| "Old sea".into());
        assert_eq!(moved, 2);
        assert!(!legacy.join("autosave.bin").exists());
        assert!(!legacy.join("quicksave.bin").exists());
        let worlds = store.list();
        assert_eq!(worlds.len(), 1, "same seed and start share a world");
        let w = &worlds[0];
        assert_eq!(w.meta.name, "Old sea");
        assert_eq!(w.meta.start, Start::Reef);
        assert_eq!(w.meta.seed, 42);
        assert_eq!(w.saves.len(), 2);
        let auto = w
            .saves
            .iter()
            .find(|s| s.meta.kind == SaveKind::Auto)
            .unwrap();
        let loaded = store.load(&w.id, &auto.id, sim.data.clone()).unwrap();
        assert_eq!(loaded.tick, sim.tick);
        // Running again finds nothing more to move.
        assert_eq!(store.migrate_legacy(&legacy, &sim.data, |_| "x".into()), 0);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn unreadable_legacy_save_is_left_alone() {
        let base = scratch("legacy-bad");
        std::fs::write(base.join("autosave.bin"), b"not a save").unwrap();
        let store = Store::at(base.join("worlds"));
        assert_eq!(store.migrate_legacy(&base, &data(), |_| "x".into()), 0);
        assert!(base.join("autosave.bin").exists());
        assert!(store.list().is_empty());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
