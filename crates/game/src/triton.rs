//! Triton, Poseidon's herald, turns sim events into lines for the feed.

use crate::i18n::{self, t, tf};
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

fn about(id: &str, sim: &Sim, species: usize) -> String {
    tf(id, &targs! { "species" => name(sim, species) })
}

/// A feed line for an event, and the column to jump to, if any.
pub fn describe(sim: &Sim, ev: &SimEvent) -> Option<(String, Option<usize>)> {
    let line = match ev {
        SimEvent::SeasonStarted { season, year } => {
            let flavor = t(match season {
                Season::Spring => "flavor-spring",
                Season::Summer => "flavor-summer",
                Season::Autumn => "flavor-autumn",
                Season::Winter => "flavor-winter",
            });
            return Some((
                tf(
                    "feed-season",
                    &targs! {
                        "season" => i18n::season(*season),
                        "year" => *year as i64,
                        "flavor" => flavor,
                    },
                ),
                None,
            ));
        }
        SimEvent::Arrived { species, col } => {
            return Some((about("feed-arrived", sim, *species), Some(*col)));
        }
        SimEvent::Established { species } => about("feed-established", sim, *species),
        SimEvent::FailedToEstablish { species } => about("feed-failed", sim, *species),
        SimEvent::Collapsed { species } => about("feed-collapsed", sim, *species),
        SimEvent::Recolonizing { species } => about("feed-recolonizing", sim, *species),
        SimEvent::VentOpened { col } => return Some((t("feed-vent-opened"), Some(*col))),
        SimEvent::SeepWoken { col } => return Some((t("feed-seep-woken"), Some(*col))),
        SimEvent::VentSealed { col } => return Some((t("feed-vent-sealed"), Some(*col))),
        SimEvent::VentWaning { col } => return Some((t("feed-vent-waning"), Some(*col))),
        SimEvent::VentDied { col } => return Some((t("feed-vent-died"), Some(*col))),
        SimEvent::Storm { col } => return Some((t("feed-storm"), Some(*col))),
        SimEvent::HeatWave => t("feed-heatwave"),
        SimEvent::GoalCompleted { goal } => {
            let g = &sim.data.goals[*goal];
            tf(
                "feed-goal-done",
                &targs! {
                    "title" => i18n::goal_title(g),
                    "reward" => g.reward.round() as i64,
                    "line" => i18n::goal_done(g),
                },
            )
        }
        SimEvent::PowerUsed { power, .. } => match power {
            Power::EarthShake => return None,
            Power::StirCurrents => t("feed-stir"),
            Power::SeedWaters => t("feed-seed"),
            Power::RaiseSeabed => t("feed-raise"),
        },
    };
    Some((line, None))
}
