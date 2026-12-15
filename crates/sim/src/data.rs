//! Loading and validating game data.

use crate::defs::*;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("could not read {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("could not parse {path}: {source}")]
    Parse {
        path: String,
        source: ron::error::SpannedError,
    },
    #[error("species '{0}' appears twice")]
    DuplicateSpecies(String),
    #[error("power {power} unlocks on '{what}', which does not exist")]
    BadUnlock { power: String, what: String },
    #[error("species '{species}' eats unknown food '{food}'")]
    UnknownFood { species: String, food: String },
    #[error("consumer '{0}' has an empty diet")]
    EmptyDiet(String),
    #[error("producer '{0}' has no energy source")]
    NoEnergy(String),
    #[error("species '{species}' (tier {tier}) has no food from a lower tier")]
    TierGap { species: String, tier: u8 },
    #[error("species '{0}' has no allowed bands")]
    NoBands(String),
    #[error("goal '{0}' names unknown species '{1}'")]
    UnknownGoalSpecies(String, String),
    #[error("{0}")]
    BadAchievement(String),
    #[error("{0}: not a data file a mod can change (see docs/modding/README.md)")]
    UnknownModFile(String),
    #[error("species '{0}': {1}")]
    BadValue(String, String),
}

fn read<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Result<T, DataError> {
    let path = dir.join(name);
    let text = std::fs::read_to_string(&path).map_err(|source| DataError::Io {
        path: path.display().to_string(),
        source,
    })?;
    parse(&text, &path.display().to_string())
}

/// Parse RON text into a value.
pub fn parse<T: serde::de::DeserializeOwned>(text: &str, path: &str) -> Result<T, DataError> {
    ron::from_str(text).map_err(|source| DataError::Parse {
        path: path.to_string(),
        source,
    })
}

/// Load all data files from a directory such as `assets/data` and validate them.
pub fn load_dir(dir: impl AsRef<Path>) -> Result<GameData, DataError> {
    let dir = dir.as_ref();
    let mut species: SpeciesFile = read(dir, "species.mvp.ron")?;
    // Whale fall species live in their own file, loaded after the rest.
    if dir.join("species.whalefall.ron").exists() {
        let extra: SpeciesFile = read(dir, "species.whalefall.ron")?;
        species.species.extend(extra.species);
    }
    // Polar sea species live in their own file too.
    if dir.join("species.polar.ron").exists() {
        let extra: SpeciesFile = read(dir, "species.polar.ron")?;
        species.species.extend(extra.species);
    }
    let endgames = if dir.join("endgames.ron").exists() {
        read(dir, "endgames.ron")?
    } else {
        crate::endgame::EndgamesFile::default()
    };
    let gods = if dir.join("gods.ron").exists() {
        read(dir, "gods.ron")?
    } else {
        crate::gods::GodsFile::default()
    };
    let achievements = if dir.join("achievements.ron").exists() {
        read::<crate::achievements::AchievementsFile>(dir, "achievements.ron")?.achievements
    } else {
        Vec::new()
    };
    let data = GameData {
        endgames,
        achievements,
        gods,
        species: species.species,
        world: read(dir, "world.ron")?,
        seasons: read(dir, "seasons.ron")?,
        powers: read(dir, "powers.ron")?,
        events: read(dir, "events.ron")?,
        goals: read::<crate::goals::GoalsFile>(dir, "goals.ron")?.goals,
    };
    validate(&data)?;
    Ok(data)
}

/// Check species data for mistakes. Fails on the first problem found.
pub fn validate(data: &GameData) -> Result<(), DataError> {
    let species = &data.species;
    for (i, s) in species.iter().enumerate() {
        if species[..i].iter().any(|o| o.id == s.id) {
            return Err(DataError::DuplicateSpecies(s.id.clone()));
        }
    }
    for g in &data.goals {
        if let crate::goals::GoalKind::Species(id) = &g.kind
            && !species.iter().any(|s| &s.id == id)
        {
            return Err(DataError::UnknownGoalSpecies(g.id.clone(), id.clone()));
        }
    }
    for p in &data.gods.pranks {
        if !species.iter().any(|s| s.id == p.species) {
            return Err(DataError::BadValue(
                p.id.clone(),
                format!("prank names unknown species '{}'", p.species),
            ));
        }
        if !data.gods.gods.iter().any(|g| g.id == p.god) {
            return Err(DataError::BadValue(
                p.id.clone(),
                format!("prank names unknown god '{}'", p.god),
            ));
        }
    }
    for g in &data.gods.gods {
        for t in &g.when {
            if let crate::gods::Trigger::Settled(id) = t
                && !species.iter().any(|s| &s.id == id)
            {
                return Err(DataError::BadValue(
                    g.id.clone(),
                    format!("god waits for unknown species '{id}'"),
                ));
            }
        }
        if g.picky && !data.gods.pranks.iter().any(|p| p.god == g.id) {
            return Err(DataError::BadValue(
                g.id.clone(),
                "a picky god needs at least one prank".into(),
            ));
        }
    }
    crate::achievements::validate(data).map_err(DataError::BadAchievement)?;
    for p in crate::engine::Power::ALL {
        check_unlock(data, &format!("{p:?}"), &power_def(&data.powers, p).unlock)?;
    }
    for s in species {
        if let Some(other) = &s.looks_like
            && !species.iter().any(|o| &o.id == other)
        {
            return Err(DataError::BadValue(
                s.id.clone(),
                format!("looks_like names unknown species '{other}'"),
            ));
        }
        if s.bands.is_empty() {
            return Err(DataError::NoBands(s.id.clone()));
        }
        if !(0.0..=1.0).contains(&s.efficiency) {
            return Err(DataError::BadValue(
                s.id.clone(),
                "efficiency must be between 0 and 1".into(),
            ));
        }
        if s.founder_biomass < s.mvp {
            return Err(DataError::BadValue(
                s.id.clone(),
                "founder_biomass must be at least mvp".into(),
            ));
        }
        match s.role {
            Role::Producer => {
                if s.energy.is_none() {
                    return Err(DataError::NoEnergy(s.id.clone()));
                }
            }
            Role::SymbiontHost => {}
            Role::Consumer => {
                if s.diet.is_empty() {
                    return Err(DataError::EmptyDiet(s.id.clone()));
                }
                if s.handling <= 0.0 || s.attack <= 0.0 {
                    return Err(DataError::BadValue(
                        s.id.clone(),
                        "consumers need attack and handling above 0".into(),
                    ));
                }
            }
        }
        for d in &s.diet {
            if d.food == "detritus" || d.food == "sulfide" {
                continue;
            }
            if !species.iter().any(|o| o.id == d.food) {
                return Err(DataError::UnknownFood {
                    species: s.id.clone(),
                    food: d.food.clone(),
                });
            }
        }
        if s.tier > 1 && s.role == Role::Consumer {
            let has_lower = s.diet.iter().any(|d| {
                d.food == "detritus" || species.iter().any(|o| o.id == d.food && o.tier < s.tier)
            });
            if !has_lower {
                return Err(DataError::TierGap {
                    species: s.id.clone(),
                    tier: s.tier,
                });
            }
        }
    }
    Ok(())
}

pub fn power_def(c: &PowersConfig, p: crate::engine::Power) -> &PowerDef {
    use crate::engine::Power::*;
    match p {
        EarthShake => &c.earth_shake,
        StirCurrents => &c.stir_currents,
        SeedWaters => &c.seed_waters,
        RaiseSeabed => &c.raise_seabed,
        HalcyonDays => &c.halcyon_days,
        SpringTide => &c.spring_tide,
        SerpentineVent => &c.serpentine_vent,
        ShrugShelf => &c.shrug_shelf,
        AeolusWinds => &c.aeolus_winds,
        TritonsConch => &c.tritons_conch,
        Proteus => &c.proteus,
    }
}

/// Every name an unlock mentions must exist, or the power could never unlock.
fn check_unlock(data: &GameData, power: &str, u: &Unlock) -> Result<(), DataError> {
    let bad = |what: &str| DataError::BadUnlock {
        power: power.to_string(),
        what: what.to_string(),
    };
    match u {
        Unlock::Start | Unlock::Tier(_) => Ok(()),
        Unlock::Goal(id) if !data.goals.iter().any(|g| &g.id == id) => Err(bad(id)),
        Unlock::Species(id) if !data.species.iter().any(|s| &s.id == id) => Err(bad(id)),
        Unlock::Used(name, _)
            if !crate::engine::Power::ALL
                .iter()
                .any(|p| format!("{p:?}") == *name) =>
        {
            Err(bad(name))
        }
        Unlock::Any(list) => list.iter().try_for_each(|u| check_unlock(data, power, u)),
        _ => Ok(()),
    }
}
