//! Mods: folders that add to or change the game's data.
//!
//! A mod is a folder holding a `mod.ron` manifest. Its `data/` folder uses the game's own file
//! names and formats (see `assets/data`):
//!
//! - `species.ron` (or any `species.*.ron`), `goals.ron` and `achievements.ron` are merged by
//!   id: an entry with a new id is added, an entry with an id the game already has replaces it.
//! - `gods.extra.ron` holds `(gods: [...], pranks: [...])`, both optional, merged by id the same
//!   way, so a mod can add a prank without copying every god setting.
//! - `world.ron`, `seasons.ron`, `powers.ron`, `events.ron`, `gods.ron` and `endgames.ron`
//!   replace the game's whole file.
//!
//! Mods are applied in load order, each on top of the last, and the result is checked like the
//! game's own data. A mod that fails to read or check is skipped, and the game runs without it.
//! The game crate handles the rest of a mod (translations and replacement sounds and icons).

use crate::data::{DataError, parse, validate};
use crate::defs::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The manifest file every mod folder must have.
pub const MANIFEST: &str = "mod.ron";

/// What a mod says about itself. Every field is optional; the folder name is the mod's id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    /// Name shown in the game. The folder name if empty.
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
}

/// A folder found in the mods folder.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundMod {
    /// The folder name, which is the mod's id in settings and saves.
    pub id: String,
    pub dir: PathBuf,
    /// The manifest, or why it could not be read.
    pub manifest: Result<Manifest, String>,
}

impl FoundMod {
    /// The name to show: the manifest's, else the folder name.
    pub fn name(&self) -> &str {
        match &self.manifest {
            Ok(m) if !m.name.trim().is_empty() => m.name.trim(),
            _ => &self.id,
        }
    }
}

/// Every mod folder (a folder with a `mod.ron`) directly inside `root`, sorted by id.
/// A missing `root` has no mods.
pub fn scan(root: &Path) -> Vec<FoundMod> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found: Vec<FoundMod> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join(MANIFEST).is_file())
        .filter_map(|dir| {
            let id = dir.file_name()?.to_str()?.to_string();
            let path = dir.join(MANIFEST);
            let manifest = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| {
                    parse::<Manifest>(&text, &format!("{id}/{MANIFEST}")).map_err(|e| e.to_string())
                });
            Some(FoundMod { id, dir, manifest })
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// Gods and pranks a mod adds (`gods.extra.ron`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GodsExtra {
    pub gods: Vec<crate::gods::GodDef>,
    pub pranks: Vec<crate::gods::PrankDef>,
}

/// Add each new entry; replace an existing one with the same id where it stands.
fn merge<T>(into: &mut Vec<T>, from: Vec<T>, id: impl Fn(&T) -> &str) {
    for item in from {
        match into.iter().position(|o| id(o) == id(&item)) {
            Some(i) => into[i] = item,
            None => into.push(item),
        }
    }
}

/// Data files a mod may hold, other than `species*.ron`.
pub const DATA_FILES: [&str; 9] = [
    "goals.ron",
    "achievements.ron",
    "gods.extra.ron",
    "gods.ron",
    "endgames.ron",
    "world.ron",
    "seasons.ron",
    "powers.ron",
    "events.ron",
];

/// Apply one mod's `data` folder on top of `data`, without checking the result. Returns the
/// files it used. A folder that does not exist changes nothing.
pub fn apply(data: &mut GameData, dir: &Path) -> Result<Vec<String>, DataError> {
    let names = data_files(dir);
    for name in &names {
        let path = dir.join(name);
        let shown = path.display().to_string();
        let text = std::fs::read_to_string(&path).map_err(|source| DataError::Io {
            path: shown.clone(),
            source,
        })?;
        let is_species = name == "species.ron" || name.starts_with("species.");
        match name.as_str() {
            _ if is_species => {
                let f: SpeciesFile = parse(&text, &shown)?;
                merge(&mut data.species, f.species, |s| &s.id);
            }
            "goals.ron" => {
                let f: crate::goals::GoalsFile = parse(&text, &shown)?;
                merge(&mut data.goals, f.goals, |g| &g.id);
            }
            "achievements.ron" => {
                let f: crate::achievements::AchievementsFile = parse(&text, &shown)?;
                merge(&mut data.achievements, f.achievements, |a| &a.id);
            }
            "gods.extra.ron" => {
                let f: GodsExtra = parse(&text, &shown)?;
                merge(&mut data.gods.gods, f.gods, |g| &g.id);
                merge(&mut data.gods.pranks, f.pranks, |p| &p.id);
            }
            "gods.ron" => data.gods = parse(&text, &shown)?,
            "endgames.ron" => data.endgames = parse(&text, &shown)?,
            "world.ron" => data.world = parse(&text, &shown)?,
            "seasons.ron" => data.seasons = parse(&text, &shown)?,
            "powers.ron" => data.powers = parse(&text, &shown)?,
            "events.ron" => data.events = parse(&text, &shown)?,
            _ => return Err(DataError::UnknownModFile(shown)),
        }
    }
    Ok(names)
}

/// The `.ron` files in a mod's `data` folder, in the order they are applied. None if the
/// folder does not exist.
fn data_files(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| n.ends_with(".ron"))
        .collect();
    names.sort();
    // Species first, so goals and pranks in the same mod can name the new species.
    names.sort_by_key(|n| !n.starts_with("species"));
    names
}

/// Bits in a mod fingerprint: four sea code characters.
pub const FINGERPRINT_BITS: u32 = 20;

/// A short fingerprint of the game data that loaded mods change, so a sea code can say which
/// data it was made with (see [`crate::challenge`]). `mods` are the mods that loaded, in load
/// order, as given to [`apply_all`].
///
/// Only data files count: translations, sounds and icons don't change the sea, so mods that
/// hold only those have no fingerprint. `None` when no mod changes the data. The same files
/// in the same order give the same fingerprint on every computer: line endings are ignored,
/// and so are the mods' folder names.
pub fn fingerprint(mods: &[(String, PathBuf)]) -> Option<u32> {
    // FNV-1a: simple, and stable across Rust versions and platforms, unlike std's hasher.
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
    };
    let mut any = false;
    for (_, dir) in mods {
        let data = dir.join("data");
        for name in data_files(&data) {
            let Ok(bytes) = std::fs::read(data.join(&name)) else {
                continue;
            };
            any = true;
            eat(name.as_bytes());
            eat(&[0]);
            let text: Vec<u8> = bytes.into_iter().filter(|b| *b != b'\r').collect();
            eat(&text);
            eat(&[0xFF]);
        }
    }
    // Fold all 64 bits into the fingerprint.
    let folded = (h ^ (h >> 20) ^ (h >> 40) ^ (h >> 60)) & ((1 << FINGERPRINT_BITS) - 1);
    any.then_some(folded as u32)
}

/// How applying one mod went.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Applied; the data files it used.
    Applied(Vec<String>),
    /// Skipped because its data would not read or check.
    Failed(String),
}

/// Apply mods in order on top of `base`. Each is checked on its own: one that fails is left
/// out and the next is applied to the data as it was before it.
pub fn apply_all(base: GameData, mods: &[(String, PathBuf)]) -> (GameData, Vec<Outcome>) {
    let mut data = base;
    let mut outcomes = Vec::new();
    for (_, dir) in mods {
        let mut next = data.clone();
        let result = apply(&mut next, &dir.join("data")).and_then(|files| {
            validate(&next)?;
            Ok(files)
        });
        match result {
            Ok(files) => {
                data = next;
                outcomes.push(Outcome::Applied(files));
            }
            Err(e) => outcomes.push(Outcome::Failed(e.to_string())),
        }
    }
    (data, outcomes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> GameData {
        crate::data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap()
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sk-mods-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The example mod in the repository loads, adds its species, and changes an existing one.
    #[test]
    fn example_mod_applies() {
        let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/modding"));
        let found = scan(&root);
        let ex = found
            .iter()
            .find(|m| m.id == "example-mod")
            .expect("example mod");
        assert_eq!(ex.name(), "Glowing Depths (example)");
        let base = base();
        let n = base.species.len();
        let (data, out) = apply_all(base, &[(ex.id.clone(), ex.dir.clone())]);
        assert!(matches!(&out[0], Outcome::Applied(_)), "{out:?}");
        assert_eq!(data.species.len(), n + 1);
        assert!(data.species.iter().any(|s| s.id == "lantern_shrimp"));
        assert!(data.goals.iter().any(|g| g.id == "lantern_light"));
    }

    #[test]
    fn same_id_replaces_in_place() {
        let base = base();
        let first = base.species[0].clone();
        let mut changed = first.clone();
        changed.glory = 999.0;
        let mut data = base.clone();
        merge(&mut data.species, vec![changed], |s| &s.id);
        assert_eq!(data.species.len(), base.species.len());
        assert_eq!(data.species[0].id, first.id);
        assert_eq!(data.species[0].glory, 999.0);
    }

    #[test]
    fn a_broken_mod_is_skipped_and_the_next_still_applies() {
        let root = temp("broken");
        let bad = root.join("bad");
        std::fs::create_dir_all(bad.join("data")).unwrap();
        std::fs::write(bad.join(MANIFEST), "()").unwrap();
        // A goal about a species that does not exist fails the data check.
        std::fs::write(
            bad.join("data/goals.ron"),
            r#"(goals: [(id: "ghost", title: "Ghost", text: "", done_line: "", kind: Species("no_such_thing"), reward: 1.0)])"#,
        )
        .unwrap();
        let typo = root.join("typo");
        std::fs::create_dir_all(typo.join("data")).unwrap();
        std::fs::write(typo.join(MANIFEST), "(name: \"Typo\")").unwrap();
        std::fs::write(typo.join("data/specis.ron"), "()").unwrap();
        let good = root.join("good");
        std::fs::create_dir_all(good.join("data")).unwrap();
        std::fs::write(good.join(MANIFEST), "(name: \"Good\")").unwrap();
        std::fs::write(good.join("data/seasons.ron"), {
            let s = &base().seasons;
            let mut s = s.clone();
            s.light[0] = 0.5;
            ron::to_string(&s).unwrap()
        })
        .unwrap();
        let found = scan(&root);
        assert_eq!(
            found.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
            ["bad", "good", "typo"]
        );
        let list: Vec<_> = found
            .iter()
            .map(|m| (m.id.clone(), m.dir.clone()))
            .collect();
        let base = base();

        let (data, out) = apply_all(base, &list);
        assert!(
            matches!(&out[0], Outcome::Failed(e) if e.contains("no_such_thing")),
            "{out:?}"
        );
        assert!(matches!(&out[1], Outcome::Applied(_)));
        assert!(
            matches!(&out[2], Outcome::Failed(e) if e.contains("specis.ron")),
            "{out:?}"
        );
        assert!(!data.goals.iter().any(|g| g.id == "ghost"));
        assert_eq!(data.seasons.light[0], 0.5);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fingerprint_follows_the_data_not_the_folder() {
        let root = temp("print");
        let mk = |id: &str, files: &[(&str, &str)]| {
            let d = root.join(id);
            std::fs::create_dir_all(d.join("data")).unwrap();
            std::fs::create_dir_all(d.join("locales/en")).unwrap();
            std::fs::write(d.join(MANIFEST), "()").unwrap();
            std::fs::write(d.join("locales/en/main.ftl"), "x = y").unwrap();
            for (n, t) in files {
                std::fs::write(d.join("data").join(n), t).unwrap();
            }
            (id.to_string(), d)
        };
        let words = mk("words", &[]);
        let a = mk("a", &[("seasons.ron", "(light: [1.0])\n")]);
        let a_crlf = mk("a-windows", &[("seasons.ron", "(light: [1.0])\r\n")]);
        let b = mk("b", &[("seasons.ron", "(light: [0.5])\n")]);
        assert_eq!(fingerprint(&[]), None);
        // Translations alone don't change the sea.
        assert_eq!(fingerprint(std::slice::from_ref(&words)), None);
        let fa = fingerprint(std::slice::from_ref(&a)).unwrap();
        assert!(fa < 1 << FINGERPRINT_BITS);
        assert_eq!(fingerprint(&[words.clone(), a.clone()]), Some(fa));
        assert_eq!(fingerprint(&[a_crlf]), Some(fa));
        assert_ne!(fingerprint(std::slice::from_ref(&b)), Some(fa));
        assert_ne!(
            fingerprint(&[a.clone(), b.clone()]),
            fingerprint(&[b.clone(), a.clone()])
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bad_manifest_is_reported() {
        let root = temp("manifest");
        std::fs::create_dir_all(root.join("m")).unwrap();
        std::fs::write(root.join("m").join(MANIFEST), "(name: ").unwrap();
        // A folder without a manifest is not a mod.
        std::fs::create_dir_all(root.join("loose")).unwrap();
        let found = scan(&root);
        assert_eq!(found.len(), 1);
        assert!(found[0].manifest.is_err());
        assert_eq!(found[0].name(), "m");
        let _ = std::fs::remove_dir_all(&root);
    }
}
