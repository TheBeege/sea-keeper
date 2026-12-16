//! Words for how a species is doing: its needs, its losses, and why it is shrinking or crashed.
//! Shared by the species drawer and Triton's log.

use crate::i18n::{self, t, tf};
use crate::targs;
use sim::{Cause, Energy, Need, Nutrient, Power, Role, Sim, SpeciesState};

fn name(sim: &Sim, s: usize) -> String {
    i18n::species_name(&sim.data.species[s])
}

pub fn nutrient(n: Nutrient) -> String {
    t(match n {
        Nutrient::Nitrate => "need-nitrate",
        Nutrient::Iron => "need-iron",
        Nutrient::Silica => "need-silica",
    })
}

/// A need's name for its meter.
pub fn need_label(n: Need) -> String {
    match n {
        Need::Energy(Energy::Light) => t("need-light"),
        Need::Energy(Energy::Sulfide) => t("need-sulfide"),
        Need::Energy(Energy::Methane) => t("need-methane"),
        Need::Nutrient(x) => nutrient(x),
        Need::Food => t("need-food"),
        Need::Warmth => t("need-warmth"),
        Need::Room => t("need-room"),
        Need::Safety => t("need-safety"),
        Need::Breeding => t("need-breeding"),
    }
}

/// How full a meter is, in words: 0 scarce, 1 low, 2 enough, 3 plenty.
pub fn grade(v: f64) -> u8 {
    if v < 0.25 {
        0
    } else if v < 0.5 {
        1
    } else if v < 0.75 {
        2
    } else {
        3
    }
}

/// The word beside a meter.
pub fn need_word(sim: &Sim, s: usize, n: Need, v: f64, temp: f64) -> String {
    let def = &sim.data.species[s];
    match n {
        Need::Warmth => tf(
            "need-warmth-value",
            &targs! {
                "temp" => temp.round() as i64,
                "low" => def.temp_range.0.round() as i64,
                "high" => def.temp_range.1.round() as i64,
            },
        ),
        Need::Breeding => t(if v >= 0.99 {
            "need-breeding-on"
        } else {
            "need-breeding-off"
        }),
        Need::Room if v < 0.25 => t("need-room-tight"),
        Need::Safety if v < 0.25 => t("need-safety-low"),
        _ => t(match grade(v) {
            0 => "need-word-scarce",
            1 => "need-word-low",
            2 => "need-word-enough",
            _ => "need-word-plenty",
        }),
    }
}

/// Whether a need is the one a cause points at (that meter gets flagged).
pub fn cause_is_need(c: Cause, n: Need) -> bool {
    matches!(
        (c, n),
        (Cause::Eaten(_), Need::Safety)
            | (Cause::Hunger, Need::Food)
            | (Cause::Cold | Cause::Heat, Need::Warmth)
            | (Cause::Crowding, Need::Room)
            | (Cause::OffSeason, Need::Breeding)
    ) || matches!((c, n), (Cause::Nutrient(a), Need::Nutrient(b)) if a == b)
        || matches!((c, n), (Cause::Energy(a), Need::Energy(b)) if a == b)
}

/// One line of the losses legend.
pub fn loss_label(sim: &Sim, c: Option<Cause>) -> String {
    match c {
        None => t("loss-age"),
        Some(Cause::Eaten(p)) => tf("loss-eaten", &targs! { "species" => name(sim, p) }),
        Some(Cause::Crowding) => t("loss-crowding"),
        Some(Cause::Cold) => t("loss-cold"),
        Some(Cause::Heat) => t("loss-heat"),
        Some(Cause::Suffocated) => t("loss-suffocated"),
        Some(_) => t("loss-habitat"),
    }
}

/// The plain sentence for a cause.
pub fn cause_sentence(sim: &Sim, c: Option<Cause>) -> String {
    let Some(c) = c else {
        return t("cause-none");
    };
    match c {
        Cause::Eaten(p) => tf("cause-eaten", &targs! { "species" => name(sim, p) }),
        Cause::Hunger => t("cause-hunger"),
        Cause::Nutrient(n) => tf("cause-nutrient", &targs! { "text" => nutrient(n) }),
        Cause::Energy(Energy::Light) => t("cause-light"),
        Cause::Energy(Energy::Sulfide) => t("cause-sulfide"),
        Cause::Energy(Energy::Methane) => t("cause-methane"),
        Cause::Cold => t("cause-cold"),
        Cause::Heat => t("cause-heat"),
        Cause::Habitat => t("cause-habitat"),
        Cause::Suffocated => t("cause-suffocated"),
        Cause::Crowding => t("cause-crowding"),
        Cause::OffSeason => t("cause-off-season"),
    }
}

fn power_hint(p: Power) -> String {
    tf("hint-power", &targs! { "power" => i18n::power_name(p) })
}

/// Triton's suggestion for a cause, if he has one.
pub fn hint(sim: &Sim, s: usize, c: Cause) -> Option<String> {
    let def = &sim.data.species[s];
    Some(match c {
        Cause::Nutrient(Nutrient::Nitrate) => power_hint(Power::StirCurrents),
        Cause::Nutrient(_) => power_hint(Power::SeedWaters),
        Cause::Energy(Energy::Light) => power_hint(Power::RaiseSeabed),
        Cause::Energy(_) => power_hint(Power::EarthShake),
        // Mixing brings oxygen down, and cold water up.
        Cause::Suffocated | Cause::Heat => power_hint(Power::StirCurrents),
        Cause::Eaten(p) => {
            let prey = &sim.data.species[p].id;
            let hunters: Vec<String> = sim
                .data
                .species
                .iter()
                .filter(|o| o.diet.iter().any(|d| &d.food == prey))
                .take(3)
                .map(i18n::species_name)
                .collect();
            if hunters.is_empty() {
                tf("hint-no-hunters", &targs! { "species" => name(sim, p) })
            } else {
                tf(
                    "hint-hunters",
                    &targs! { "list" => i18n::list(&hunters), "species" => name(sim, p) },
                )
            }
        }
        Cause::Hunger if def.role == Role::Consumer => {
            let foods: Vec<String> = def
                .diet
                .iter()
                .filter_map(|d| sim.species_index(&d.food))
                .filter(|&j| sim.rules[j].state == SpeciesState::Established)
                .take(3)
                .map(|j| name(sim, j))
                .collect();
            if foods.is_empty() {
                return None;
            }
            tf("hint-food", &targs! { "list" => i18n::list(&foods) })
        }
        Cause::Cold => tf(
            "hint-temp",
            &targs! {
                "low" => def.temp_range.0.round() as i64,
                "high" => def.temp_range.1.round() as i64,
            },
        ),
        _ => return None,
    })
}

/// The log text for a species shrinking toward a crash.
pub fn shrinking_text(sim: &Sim, cause: Option<Cause>, seasons: u32) -> String {
    let why = cause_sentence(sim, cause);
    if seasons <= 1 {
        tf("feed-shrinking-one", &targs! { "text" => why })
    } else {
        tf(
            "feed-shrinking",
            &targs! { "text" => why, "seasons" => seasons as i64 },
        )
    }
}
