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
        SimEvent::Storm { .. } => t("feed-storm"),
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
            // The vent event tells the story for these two.
            Power::EarthShake | Power::SerpentineVent => return None,
            // Proteus's own event carries the prophecy.
            Power::Proteus => return None,
            Power::StirCurrents => t("feed-stir"),
            Power::SeedWaters => t("feed-seed"),
            Power::RaiseSeabed => t("feed-raise"),
            Power::HalcyonDays => t("feed-halcyon"),
            Power::SpringTide => t("feed-spring-tide"),
            Power::ShrugShelf => t("feed-shrug"),
            Power::AeolusWinds => t("feed-aeolus"),
            Power::TritonsConch => t("feed-conch"),
        },
        SimEvent::PowerUnlocked { power } => tf(
            "feed-power-unlocked",
            &targs! {
                "name" => i18n::power_name(*power),
                "line" => t(match power {
                    Power::HalcyonDays => "unlock-line-halcyon",
                    Power::SpringTide => "unlock-line-spring-tide",
                    Power::SerpentineVent => "unlock-line-serpentine",
                    Power::ShrugShelf => "unlock-line-shrug",
                    Power::AeolusWinds => "unlock-line-aeolus",
                    Power::TritonsConch => "unlock-line-conch",
                    Power::Proteus => "unlock-line-proteus",
                    _ => "unlock-line-raise",
                }),
            },
        ),
        SimEvent::Prophecy(p) => prophecy(sim, p),
    };
    Some((line, None))
}

/// Proteus's words, assembled from what he foresees.
fn prophecy(sim: &Sim, p: &sim::Prophecy) -> String {
    let mut parts = Vec::new();
    if p.storms.is_empty() {
        parts.push(t("prophecy-no-storms"));
    } else {
        let quarters: Vec<String> = p
            .storms
            .iter()
            .map(|q| {
                t(match q {
                    0 => "quarter-nw",
                    1 => "quarter-ne",
                    2 => "quarter-sw",
                    _ => "quarter-se",
                })
            })
            .collect();
        parts.push(tf(
            "prophecy-storms",
            &targs! { "where" => quarters.join(", ") },
        ));
    }
    if p.heatwave {
        parts.push(t("prophecy-heatwave"));
    }
    if !p.dying_vents.is_empty() {
        parts.push(tf(
            "prophecy-vents",
            &targs! { "count" => p.dying_vents.len() as i64 },
        ));
    }
    if !p.arrivals.is_empty() {
        let names: Vec<String> = p.arrivals.iter().map(|&s| name(sim, s)).collect();
        parts.push(tf(
            "prophecy-arrivals",
            &targs! { "species" => names.join(", ") },
        ));
    }
    tf("feed-prophecy", &targs! { "lines" => parts.join(" ") })
}
