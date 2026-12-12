//! Triton, Poseidon's herald, turns sim events into lines for the feed.
//! (Post-MVP: move these strings into Fluent files.)

use sim::{Power, Season, Sim, SimEvent, Start};

pub fn opening_line(start: Start) -> String {
    match start {
        Start::Vents => "Triton: Lord, the sea is empty and Olympus is laughing. \
            At least the vent on the ridge is warm, and the bacteria have moved in."
            .into(),
        Start::Seeps => "Triton: Lord, the sea is empty and Olympus is laughing. \
            Down on the slope, natural gas is leaking out of the mud, and the microbes are \
            eating it. Slow, steady, and it smells like rotten eggs. Home!"
            .into(),
        Start::OpenOcean => "Triton: Lord, the sea is empty and Olympus is laughing. \
            A little sunlight, a few diatoms. It's a start."
            .into(),
        Start::Kelp => "Triton: Lord, the sea is empty and Olympus is laughing. \
            But the coast is cool and rocky, and the kelp has taken hold. Mind the urchins."
            .into(),
        Start::Reef => "Triton: Lord, the sea is empty and Olympus is laughing. \
            Down south the water is warm and clear, and the corals have moved in. \
            Watch for heat waves, and for starfish with ambitions."
            .into(),
    }
}

fn name(sim: &Sim, s: usize) -> &str {
    &sim.data.species[s].name
}

/// A feed line for an event, and the column to jump to, if any.
pub fn describe(sim: &Sim, ev: &SimEvent) -> Option<(String, Option<usize>)> {
    let line = match ev {
        SimEvent::SeasonStarted { season, year } => {
            let flavor = match season {
                Season::Spring => "Persephone is back. Expect a plankton bloom.",
                Season::Summer => {
                    "Summer. Helios is at full strength and the surface water goes still."
                }
                Season::Autumn => "Persephone heads back down. The water starts to mix again.",
                Season::Winter => "Winter. Demeter is sulking, storms are stirring the deep.",
            };
            return Some((format!("{season:?}, year {year}. {flavor}"), None));
        }
        SimEvent::Arrived { species, col } => {
            return Some((
                format!(
                    "Triton blows the conch: {} spotted! Keep them fed until they settle in.",
                    name(sim, *species)
                ),
                Some(*col),
            ));
        }
        SimEvent::Established { species } => format!(
            "{} have made themselves at home. Olympus is mildly impressed.",
            name(sim, *species)
        ),
        SimEvent::FailedToEstablish { species } => format!(
            "The {} gave up and left. Something was missing: food, warmth, or room.",
            name(sim, *species)
        ),
        SimEvent::Collapsed { species } => format!(
            "{} are crashing. Zeus is laughing so hard he dropped a thunderbolt.",
            name(sim, *species)
        ),
        SimEvent::Recolonizing { species } => format!(
            "We've lost every last {}. They may come back if the food does.",
            name(sim, *species)
        ),
        SimEvent::VentOpened { col } => {
            return Some((
                "The earth shakes, and a new vent starts belching sulfide. Lovely.".into(),
                Some(*col),
            ));
        }
        SimEvent::SeepWoken { col } => {
            return Some((
                "The slope shudders and the mud cracks. Natural gas starts to seep out, \
                 slowly, the way it will for thousands of years. Patience, Lord."
                    .into(),
                Some(*col),
            ));
        }
        SimEvent::VentSealed { col } => {
            return Some((
                "You sealed a vent. Its residents are not thrilled.".into(),
                Some(*col),
            ));
        }
        SimEvent::VentWaning { col } => {
            return Some((
                "Lord, a vent is wheezing. Shall we shake loose a fresh one nearby?".into(),
                Some(*col),
            ));
        }
        SimEvent::VentDied { col } => {
            return Some((
                "A vent has gone cold. Its tubeworms will not last long.".into(),
                Some(*col),
            ));
        }
        SimEvent::Storm { .. } => {
            "Your brother is throwing lightning at our plankton again. (A storm stirs the water.)"
                .into()
        }
        SimEvent::HeatWave => {
            "Helios is showing off. A marine heat wave this summer; the anchovies are sweating."
                .into()
        }
        SimEvent::GoalCompleted { goal } => {
            let g = &sim.data.goals[*goal];
            format!(
                "Challenge done: {} (+{:.0} Glory). {}",
                g.title, g.reward, g.done_line
            )
        }
        SimEvent::PowerUsed { power, .. } => match power {
            Power::EarthShake => return None,
            Power::StirCurrents => {
                "The currents churn. Deep nutrients rise toward the light.".into()
            }
            Power::SeedWaters => "Iron and silica rain down. The diatoms send their thanks.".into(),
            Power::RaiseSeabed => {
                "The seabed heaves upward. Somewhere a confused flatfish is suddenly in the sunshine."
                    .into()
            }
        },
    };
    Some((line, None))
}
