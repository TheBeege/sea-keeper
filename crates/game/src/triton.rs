//! Triton, Poseidon's herald, turns sim events into entries for his log.

use crate::i18n::{self, t, tf};
use crate::sim_plugin::{FeedLine, LogKind};
use crate::targs;
use sim::{Power, Season, Sim, SimEvent, Start};

pub fn opening_line(start: Start) -> String {
    t(match start {
        Start::Vents => "opening-vents",
        Start::Seeps => "opening-seeps",
        Start::OpenOcean => "opening-open",
        Start::Kelp => "opening-kelp",
        Start::Reef => "opening-reef",
    })
}

fn name(sim: &Sim, s: usize) -> String {
    i18n::species_name(&sim.data.species[s])
}

/// A log entry for an event, or None for events Triton keeps to himself.
pub fn describe(sim: &Sim, ev: &SimEvent) -> Option<FeedLine> {
    let sp = |id: &str, s: usize| tf(id, &targs! { "species" => name(sim, s) });
    let (kind, title, text, col, species, toast) = match ev {
        SimEvent::SeasonStarted { season, .. } => {
            let flavor = t(match season {
                Season::Spring => "flavor-spring",
                Season::Summer => "flavor-summer",
                Season::Autumn => "flavor-autumn",
                Season::Winter => "flavor-winter",
            });
            let title = tf("log-season", &targs! { "season" => i18n::season(*season) });
            (LogKind::Seasons, title, flavor, None, None, false)
        }
        SimEvent::Arrived { species, col } => (
            LogKind::Life,
            sp("log-arrived", *species),
            sp("feed-arrived", *species),
            Some(*col),
            Some(*species),
            true,
        ),
        SimEvent::Established { species } => (
            LogKind::Life,
            sp("log-established", *species),
            sp("feed-established", *species),
            None,
            Some(*species),
            true,
        ),
        SimEvent::FailedToEstablish { species } => (
            LogKind::Trouble,
            sp("log-failed", *species),
            sp("feed-failed", *species),
            None,
            Some(*species),
            false,
        ),
        SimEvent::Collapsed { species } => (
            LogKind::Trouble,
            sp("log-collapsed", *species),
            sp("feed-collapsed", *species),
            None,
            Some(*species),
            true,
        ),
        SimEvent::Recolonizing { species } => (
            LogKind::Trouble,
            sp("log-recolonizing", *species),
            sp("feed-recolonizing", *species),
            None,
            Some(*species),
            false,
        ),
        SimEvent::VentOpened { col } => (
            LogKind::Earth,
            t("log-vent-opened"),
            t("feed-vent-opened"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::SeepWoken { col } => (
            LogKind::Earth,
            t("log-seep-woken"),
            t("feed-seep-woken"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::VentSealed { col } => (
            LogKind::Earth,
            t("log-vent-sealed"),
            t("feed-vent-sealed"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::VentWaning { col } => (
            LogKind::Trouble,
            t("log-vent-waning"),
            t("feed-vent-waning"),
            Some(*col),
            None,
            false,
        ),
        SimEvent::VentDied { col } => (
            LogKind::Trouble,
            t("log-vent-died"),
            t("feed-vent-died"),
            Some(*col),
            None,
            false,
        ),
        SimEvent::Storm { col } => (
            LogKind::Seasons,
            t("log-storm"),
            t("feed-storm"),
            Some(*col),
            None,
            false,
        ),
        SimEvent::HeatWave => (
            LogKind::Trouble,
            t("log-heatwave"),
            t("feed-heatwave"),
            None,
            None,
            false,
        ),
        SimEvent::GoalCompleted { goal } => {
            let g = &sim.data.goals[*goal];
            let title = tf(
                "log-goal",
                &targs! {
                    "title" => i18n::goal_title(g),
                    "reward" => g.reward.round() as i64,
                },
            );
            (
                LogKind::Olympus,
                title,
                i18n::goal_done(g),
                None,
                None,
                true,
            )
        }
        SimEvent::PowerUsed { power, col } => match power {
            Power::EarthShake => return None,
            Power::StirCurrents => (
                LogKind::Earth,
                t("log-stir"),
                t("feed-stir"),
                Some(*col),
                None,
                false,
            ),
            Power::SeedWaters => (
                LogKind::Earth,
                t("log-seed"),
                t("feed-seed"),
                Some(*col),
                None,
                false,
            ),
            Power::RaiseSeabed => (
                LogKind::Earth,
                t("log-raise"),
                t("feed-raise"),
                Some(*col),
                None,
                false,
            ),
        },
    };
    Some(FeedLine {
        kind,
        title,
        text,
        col,
        species,
        when: Some((sim.season(), sim.year())),
        toast,
    })
}
