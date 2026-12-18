//! Challenge worlds: the daily sea and shared sea codes.
//!
//! Every world has a sea code (see [`sim::challenge`]) that anyone can type in to start the
//! same sea. A world started from a code, or from the daily sea, is a challenge: it starts
//! without laurels, so everyone plays the same sea on the same terms, and it is scored on the
//! Glory earned in its first [`CHALLENGE_YEARS`] years. The score is kept in the world's
//! `world.ron`, and shown on the Challenges page, in Worlds and saves, and in the game menu.

use crate::AppState;
use crate::saves::{ChallengeMeta, Store};
use crate::sim_plugin::{ActiveWorld, Feed, FeedLine, LogKind, SimRes};
use bevy::prelude::*;
use sim::Sim;
use sim::challenge::{SEED_MASK, SeaCode};

/// How many years a challenge runs; its score is the Glory earned by their end.
pub const CHALLENGE_YEARS: u32 = 10;

pub struct ChallengePlugin;

impl Plugin for ChallengePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, score.run_if(in_state(AppState::Playing)));
    }
}

/// Today's day number (days since 1970-01-01, UTC).
pub fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    sim::challenge::day_of(secs)
}

/// A seed for a new, unshared world: the time, which fits in a sea code.
pub fn fresh_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1)
        & SEED_MASK
}

/// The code that starts this sea again, if its size and seed fit in one. It names this run's
/// mods, which a running sea was made with (its saves load only with the same mods).
pub fn code_of(sim: &Sim) -> Option<String> {
    SeaCode::new(sim.start, sim.world.width, sim.seed)
        .map(|c| c.with_mods(crate::mods::get().fingerprint).encode())
}

/// The same, from what a world keeps about itself.
pub fn code_of_meta(meta: &crate::saves::WorldMeta) -> Option<String> {
    SeaCode::new(meta.start, meta.map_size, meta.seed)
        .map(|c| c.with_mods(meta.mods_print).encode())
}

/// A warning for a sea code made with other mods than the ones loaded now, or `None` when
/// the code makes the very same sea here.
pub fn mods_warning(code: &SeaCode) -> Option<String> {
    use sim::challenge::ModsMatch;
    let key = match code.mods_match(crate::mods::get().fingerprint) {
        ModsMatch::Same => return None,
        ModsMatch::CodeHasNone => "code-mods-code-has-none",
        ModsMatch::NoneLoaded => "code-mods-none-loaded",
        ModsMatch::Different => "code-mods-different",
    };
    Some(crate::i18n::t(key))
}

/// Glory earned since the sea began: what a challenge is scored on.
pub fn earned(sim: &Sim) -> u64 {
    sim.history.earned.max(0.0).round() as u64
}

/// The year a challenge ends on (the score is taken as the next year begins).
pub fn finished(sim: &Sim) -> bool {
    sim.year() > CHALLENGE_YEARS
}

/// Take a challenge world's score once its years are over, keep it with the world and tell
/// the player.
fn score(sim: Option<Res<SimRes>>, mut active: ResMut<ActiveWorld>, mut feed: ResMut<Feed>) {
    let Some(sim) = sim else { return };
    let Some((id, meta)) = active.0.as_mut() else {
        return;
    };
    let Some(ch) = meta.challenge.as_mut() else {
        return;
    };
    if ch.score.is_some() || !finished(&sim.0) {
        return;
    }
    let points = earned(&sim.0);
    ch.score = Some(points);
    if let Err(e) = Store::open().set_challenge_score(id, points) {
        warn!("could not keep the challenge score: {e}");
    }
    let code = code_of(&sim.0).unwrap_or_default();
    feed.add(FeedLine {
        kind: LogKind::Olympus,
        title: crate::i18n::t("challenge-done-title"),
        text: crate::i18n::tf(
            "challenge-done",
            &crate::targs! {
                "glory" => points as i64,
                "years" => CHALLENGE_YEARS as i64,
                "code" => code,
            },
        ),
        col: None,
        species: None,
        when: Some((sim.0.season(), sim.0.year())),
        toast: true,
    });
}

/// One line on how a challenge world is going: its score once done, else the year it's on.
pub fn status_line(ch: &ChallengeMeta, sim: Option<&Sim>) -> String {
    match (ch.score, sim) {
        (Some(s), _) => crate::i18n::tf(
            "challenge-score",
            &crate::targs! { "glory" => s as i64, "years" => CHALLENGE_YEARS as i64 },
        ),
        (None, Some(sim)) => crate::i18n::tf(
            "challenge-year-progress",
            &crate::targs! {
                "year" => sim.year().min(CHALLENGE_YEARS) as i64,
                "years" => CHALLENGE_YEARS as i64,
                "glory" => earned(sim) as i64,
            },
        ),
        (None, None) => crate::i18n::tf(
            "challenge-unscored",
            &crate::targs! { "years" => CHALLENGE_YEARS as i64 },
        ),
    }
}

/// What kind of challenge a world is, for a chip: "Daily sea 2026-12-14" or "Sea code".
pub fn kind_label(ch: &ChallengeMeta) -> String {
    match ch.daily {
        Some(day) => crate::i18n::tf(
            "challenge-daily-chip",
            &crate::targs! { "date" => sim::challenge::date_label(day) },
        ),
        None => crate::i18n::t("challenge-code-chip"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::Start;

    #[test]
    fn codes_from_other_mods_are_flagged() {
        // Tests run without mods.
        let code = SeaCode::new(Start::Kelp, 48, 12345).unwrap();
        assert_eq!(mods_warning(&code), None);
        assert!(mods_warning(&code.with_mods(Some(42))).is_some());
    }
}
