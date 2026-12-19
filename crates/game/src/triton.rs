//! Triton, Poseidon's herald, turns sim events into entries for his log.

use crate::i18n::{self, t, tf};
use crate::sim_plugin::{FeedLine, LogKind};
use crate::targs;
use sim::{Power, Season, Sim, SimEvent, Start};

pub fn opening_line(start: Start) -> String {
    let opening = t(match start {
        Start::Vents => "opening-vents",
        Start::Seeps => "opening-seeps",
        Start::OpenOcean => "opening-open",
        Start::Kelp => "opening-kelp",
        Start::Reef => "opening-reef",
        Start::WhaleFall => "opening-whalefall",
        Start::Polar => "opening-polar",
    });
    format!("{opening} {}", t("opening-tend"))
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
        SimEvent::Spread { species, col } => (
            LogKind::Life,
            sp("log-spread", *species),
            sp("feed-spread", *species),
            Some(*col),
            Some(*species),
            false,
        ),
        SimEvent::Wandering {
            species, to, why, ..
        } => {
            let text = match why {
                sim::wander::Push::Hunger => sp("feed-wander-hunger", *species),
                sim::wander::Push::Crowding => sp("feed-wander-crowding", *species),
                sim::wander::Push::Hunted(p) => tf(
                    "feed-wander-hunted",
                    &targs! { "species" => name(sim, *species), "eaters" => name(sim, *p) },
                ),
            };
            (
                LogKind::Life,
                sp("log-wander", *species),
                text,
                Some(*to),
                Some(*species),
                false,
            )
        }
        SimEvent::WanderArrived {
            species, col, kept, ..
        } => (
            LogKind::Life,
            sp("log-wander-arrived", *species),
            tf(
                "feed-wander-arrived",
                &targs! {
                    "species" => name(sim, *species),
                    "percent" => (kept * 100.0).round() as i64,
                },
            ),
            Some(*col),
            Some(*species),
            false,
        ),
        SimEvent::WanderLost { species, col } => (
            LogKind::Trouble,
            sp("log-wander-lost", *species),
            sp("feed-wander-lost", *species),
            Some(*col),
            Some(*species),
            false,
        ),
        SimEvent::Established { species } => (
            LogKind::Life,
            sp("log-established", *species),
            sp("feed-established", *species),
            None,
            Some(*species),
            true,
        ),
        // The achievement toast covers it; the settle line already went out.
        SimEvent::Returned { .. } => return None,
        SimEvent::FailedToEstablish { species } => (
            LogKind::Trouble,
            sp("log-failed", *species),
            sp("feed-failed", *species),
            None,
            Some(*species),
            false,
        ),
        SimEvent::Collapsed { species, cause } => {
            let why = tf(
                "feed-why",
                &targs! { "text" => crate::doing::cause_sentence(sim, *cause) },
            );
            (
                LogKind::Trouble,
                sp("log-collapsed", *species),
                format!("{} {why}", sp("feed-collapsed", *species)),
                None,
                Some(*species),
                true,
            )
        }
        SimEvent::Shrinking {
            species,
            cause,
            seasons,
        } => (
            LogKind::Trouble,
            sp("log-shrinking", *species),
            crate::doing::shrinking_text(sim, *cause, *seasons),
            None,
            Some(*species),
            false,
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
        // A power that landed at just the right moment.
        SimEvent::Combo { combo, col } => {
            let (title, text) = match combo {
                sim::Combo::TidalChurn => ("log-combo-tidal", "feed-combo-tidal"),
                sim::Combo::StormBloom => ("log-combo-storm", "feed-combo-storm"),
                sim::Combo::TravellingSong => ("log-combo-song", "feed-combo-song"),
            };
            (LogKind::Earth, t(title), t(text), Some(*col), None, true)
        }
        // Warnings a season ahead, naming the power that answers them.
        SimEvent::HeatWaveComing => (
            LogKind::Trouble,
            t("log-heatwave-coming"),
            t("feed-heatwave-coming"),
            None,
            None,
            true,
        ),
        SimEvent::DeadZoneComing { col } => (
            LogKind::Trouble,
            t("log-dead-zone-coming"),
            t("feed-dead-zone-coming"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::DeadZone { col } => (
            LogKind::Trouble,
            t("log-dead-zone"),
            t("feed-dead-zone"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::WhaleFall { col } => (
            LogKind::Life,
            t("log-whalefall"),
            t("feed-whalefall"),
            Some(*col),
            None,
            true,
        ),
        SimEvent::EndgameWon { endgame } => {
            let e = &sim.data.endgames.endgames[*endgame];
            let title = tf(
                "log-endgame",
                &targs! {
                    "title" => i18n::endgame_title(e),
                    "reward" => e.reward.round() as i64,
                },
            );
            (
                LogKind::Olympus,
                title,
                i18n::endgame_done(e),
                None,
                None,
                true,
            )
        }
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
            // The vent event tells the story for these two, and Proteus's own event carries
            // the prophecy.
            Power::EarthShake | Power::SerpentineVent | Power::Proteus => return None,
            Power::HalcyonDays
            | Power::SpringTide
            | Power::ShrugShelf
            | Power::AeolusWinds
            | Power::TritonsConch => {
                let (title, text) = match power {
                    Power::HalcyonDays => ("log-halcyon", "feed-halcyon"),
                    Power::SpringTide => ("log-spring-tide", "feed-spring-tide"),
                    Power::ShrugShelf => ("log-shrug", "feed-shrug"),
                    Power::AeolusWinds => ("log-aeolus", "feed-aeolus"),
                    _ => ("log-conch", "feed-conch"),
                };
                (LogKind::Earth, t(title), t(text), Some(*col), None, false)
            }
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
        SimEvent::PowerUnlocked { power } => (
            LogKind::Olympus,
            tf(
                "log-power-unlocked",
                &targs! { "name" => i18n::power_name(*power) },
            ),
            t(match power {
                Power::HalcyonDays => "unlock-line-halcyon",
                Power::SpringTide => "unlock-line-spring-tide",
                Power::SerpentineVent => "unlock-line-serpentine",
                Power::ShrugShelf => "unlock-line-shrug",
                Power::AeolusWinds => "unlock-line-aeolus",
                Power::TritonsConch => "unlock-line-conch",
                Power::Proteus => "unlock-line-proteus",
                _ => "unlock-line-raise",
            }),
            None,
            None,
            true,
        ),
        SimEvent::GodVisits { god, col } => {
            let name = i18n::god_name(sim, *god);
            (
                LogKind::Olympus,
                tf("log-god-visits", &targs! { "god" => name }),
                t(&format!("feed-visit-{}", sim.data.gods.gods[*god].id)),
                Some(*col),
                None,
                true,
            )
        }
        SimEvent::GodLeft { god } => {
            let args = targs! { "god" => i18n::god_name(sim, *god) };
            (
                LogKind::Olympus,
                tf("log-god-left", &args),
                tf("feed-god-left", &args),
                None,
                None,
                false,
            )
        }
        SimEvent::PrankReady { prank, col } => {
            let s = sim.species_index(&sim.data.gods.pranks[*prank].species)?;
            let god = sim.god_index(&sim.data.gods.pranks[*prank].god)?;
            let args = targs! {
                "species" => name(sim, s),
                "god" => i18n::god_name(sim, god),
            };
            (
                LogKind::Olympus,
                tf("log-prank-ready", &args),
                tf("feed-prank-ready", &args),
                Some(*col),
                Some(s),
                true,
            )
        }
        SimEvent::Prank {
            prank,
            god,
            col,
            first,
            glory,
        } => {
            let s = sim.species_index(&sim.data.gods.pranks[*prank].species)?;
            let args = targs! {
                "species" => name(sim, s),
                "god" => i18n::god_name(sim, *god),
                "glory" => glory.round() as i64,
            };
            let text = if *first {
                i18n::prank_story(sim, *prank)
            } else {
                tf("feed-prank-again", &args)
            };
            (
                LogKind::Olympus,
                tf("log-prank", &args),
                text,
                Some(*col),
                Some(s),
                *first,
            )
        }
        SimEvent::MeddleComing { god, col } => {
            let args = targs! { "god" => i18n::god_name(sim, *god) };
            (
                LogKind::Trouble,
                tf("log-meddle-coming", &args),
                tf(
                    &format!("feed-meddle-coming-{}", sim.data.gods.gods[*god].id),
                    &args,
                ),
                Some(*col),
                None,
                true,
            )
        }
        SimEvent::Meddle { god, col } => {
            let args = targs! { "god" => i18n::god_name(sim, *god) };
            (
                LogKind::Olympus,
                tf("log-meddle", &args),
                t(&format!("feed-meddle-{}", sim.data.gods.gods[*god].id)),
                Some(*col),
                None,
                true,
            )
        }
        SimEvent::Offering { god, glory } => {
            let args = targs! {
                "god" => i18n::god_name(sim, *god),
                "glory" => glory.round() as i64,
            };
            (
                LogKind::Olympus,
                tf("log-offering", &args),
                tf("feed-offering", &args),
                None,
                None,
                false,
            )
        }
        SimEvent::Prophecy(p) => (
            LogKind::Olympus,
            t("log-prophecy"),
            prophecy(sim, p),
            p.storms.first().copied(),
            None,
            true,
        ),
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

/// Proteus's words, assembled from what he foresees.
fn prophecy(sim: &Sim, p: &sim::Prophecy) -> String {
    let mut parts = Vec::new();
    if p.storms.is_empty() {
        parts.push(t("prophecy-no-storms"));
    } else {
        parts.push(tf(
            "prophecy-storms",
            &targs! { "count" => p.storms.len() as i64 },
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
    if !p.visitors.is_empty() {
        let names: Vec<String> = p.visitors.iter().map(|&g| i18n::god_name(sim, g)).collect();
        parts.push(tf(
            "prophecy-visitors",
            &targs! { "gods" => names.join(", ") },
        ));
    }
    for &g in &p.meddles {
        parts.push(tf(
            "prophecy-meddle",
            &targs! { "god" => i18n::god_name(sim, g) },
        ));
    }
    tf("feed-prophecy", &targs! { "lines" => parts.join(" ") })
}
