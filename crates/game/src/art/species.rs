//! One recipe per species: mesh variants, finish, motion, and how it sits in the world.

#![allow(clippy::too_many_arguments)] // builders take many shape knobs

use super::material::Motion;
use super::meshgen::{Mb, Paint, Rng, jitter, rgb};
use super::parts::*;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Where an instance goes and how it moves about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Habit {
    /// Sits on the seafloor, random turn and size.
    Bottom,
    /// Wanders the water facing where it goes; `range` is how far, `speed` how fast.
    Swim { range: f32, speed: f32 },
    /// Hangs in the water, bobbing and slowly turning.
    Drift,
    /// Floats at the surface (otters).
    Surface,
}

pub struct Recipe {
    pub variants: Vec<Mesh>,
    pub motion: Motion,
    pub habit: Habit,
    /// Glow color for photophores (linear) and flicker.
    pub glow: Option<(LinearRgba, f32)>,
    /// Material alpha below 1 blends (jellies, salps).
    pub translucent: bool,
    pub roughness: f32,
    /// Tall growths are squashed to fit the water above them.
    pub height: f32,
    /// Most models shown in one zone and band (big animals look silly in crowds).
    pub crowd: usize,
}

impl Recipe {
    fn new(mesh: Mesh, motion: Motion, habit: Habit) -> Recipe {
        Recipe {
            variants: vec![mesh],
            motion,
            habit,
            glow: None,
            translucent: false,
            roughness: 0.75,
            height: 0.0,
            crowd: 8,
        }
    }
    fn crowd(mut self, n: usize) -> Recipe {
        self.crowd = n;
        self
    }
    fn glow(mut self, c: LinearRgba, flicker: f32) -> Recipe {
        self.glow = Some((c, flicker));
        self
    }
    fn translucent(mut self) -> Recipe {
        self.translucent = true;
        self.roughness = 0.3;
        self
    }
    fn shiny(mut self, r: f32) -> Recipe {
        self.roughness = r;
        self
    }
    fn tall(mut self, h: f32) -> Recipe {
        self.height = h;
        self
    }
    fn more(mut self, mesh: Mesh) -> Recipe {
        self.variants.push(mesh);
        self
    }
}

fn swim(amp: f32, speed: f32, k: f32, stiff: f32) -> Motion {
    Motion::Swim {
        amp,
        speed,
        k,
        stiff,
    }
}

fn fluke(amp: f32, speed: f32, k: f32, stiff: f32) -> Motion {
    Motion::Fluke {
        amp,
        speed,
        k,
        stiff,
    }
}

fn build(f: impl FnOnce(&mut Mb)) -> Mesh {
    let mut mb = Mb::new();
    f(&mut mb);
    mb.build()
}

fn build_smooth(f: impl FnOnce(&mut Mb)) -> Mesh {
    let mut mb = Mb::new();
    f(&mut mb);
    mb.build_smooth()
}

const SWIM_SLOW: Habit = Habit::Swim {
    range: 2.0,
    speed: 0.35,
};
const SWIM: Habit = Habit::Swim {
    range: 2.5,
    speed: 0.6,
};
const SWIM_WIDE: Habit = Habit::Swim {
    range: 3.5,
    speed: 0.45,
};
/// Big animals roam the whole zone.
const CRUISE: Habit = Habit::Swim {
    range: 3.6,
    speed: 0.5,
};
const CRAWL: Habit = Habit::Swim {
    range: 1.2,
    speed: 0.12,
};

/// Sea slugs creep: a small, slow loop (the name is a joke; they never hop).
const BUNNY_HOP: Habit = Habit::Swim {
    range: 0.6,
    speed: 0.05,
};

/// The look for a species id, or None for species drawn as haze.
pub fn recipe(id: &str) -> Option<Recipe> {
    let r = match id {
        // ---------------- Hydrothermal vents ----------------
        "sulfur_bacteria" => Recipe::new(
            build(|mb| mat(mb, 1.3, rgb(0.93, 0.92, 0.84), rgb(0.95, 0.85, 0.45), 11)),
            Motion::Still,
            Habit::Bottom,
        ),
        "vent_archaea" => Recipe::new(
            build(|mb| mat(mb, 1.1, rgb(0.85, 0.42, 0.15), rgb(0.95, 0.65, 0.25), 12)),
            Motion::Still,
            Habit::Bottom,
        ),
        "giant_tubeworm" => {
            let worms = |seed: u32, n: usize| {
                build(move |mb| {
                    mb.blob(
                        Vec3::Y * 0.05,
                        Vec3::new(0.45, 0.12, 0.4),
                        7,
                        3,
                        Paint::new(rgb(0.25, 0.22, 0.2)),
                    );
                    tube_cluster(
                        mb,
                        n,
                        0.35,
                        (1.2, 2.3),
                        0.07,
                        rgb(0.92, 0.9, 0.82),
                        seed,
                        |mb, top, dir, rng| {
                            let red = rgb(0.85, rng.r(0.05, 0.15), 0.1);
                            plume(
                                mb,
                                top - dir * 0.05,
                                dir,
                                0.32,
                                7,
                                red,
                                rgb(0.95, 0.3, 0.2),
                                1.0,
                            );
                        },
                    )
                })
            };
            Recipe::new(
                worms(21, 7),
                Motion::Sway {
                    amp: 0.06,
                    speed: 0.9,
                    k: 2.0,
                },
                Habit::Bottom,
            )
            .more(worms(22, 5))
            .tall(2.3)
        }
        "vent_mussel" => Recipe::new(
            build(|mb| {
                shell_bed(
                    mb,
                    10,
                    0.4,
                    0.35,
                    rgb(0.35, 0.33, 0.22),
                    rgb(0.55, 0.5, 0.35),
                    0.1,
                    31,
                )
            }),
            Motion::Still,
            Habit::Bottom,
        )
        .shiny(0.4),
        "vent_shrimp" => Recipe::new(
            build(|mb| {
                school(mb, 6, Vec3::new(0.45, 0.2, 0.45), 41, |mb, s| {
                    shrimp(mb, 0.35, rgb(0.95, 0.82, 0.74), false, true, s)
                })
            }),
            swim(0.02, 6.0, 4.0, 0.2),
            Habit::Swim {
                range: 0.6,
                speed: 0.5,
            },
        ),
        "snapping_shrimp" => Recipe::new(
            build(|mb| {
                school(mb, 5, Vec3::new(0.4, 0.15, 0.4), 457, |mb, s| {
                    shrimp(mb, 0.3, rgb(0.95, 0.52, 0.38), false, true, s);
                    // The one oversized snapping claw.
                    mb.blob(
                        Vec3::new(0.06, 0.02, 0.2),
                        Vec3::new(0.035, 0.03, 0.08),
                        6,
                        4,
                        Paint::new(rgb(0.98, 0.72, 0.5)),
                    );
                })
            }),
            swim(0.02, 6.0, 4.0, 0.2),
            Habit::Swim {
                range: 0.5,
                speed: 0.4,
            },
        ),
        "pearlfish" => Recipe::new(
            build(|mb| {
                school(mb, 2, Vec3::new(0.3, 0.1, 0.3), 463, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.9,
                            height: 0.09,
                            width: 0.06,
                            peak: 0.15,
                            snout: 0.4,
                            peduncle: 0.05,
                            tail: Tail::Round(0.3),
                            dorsal: vec![(0.3, 0.98, 0.25, 0.0)],
                            anal: vec![(0.25, 0.98, 0.3, 0.0)],
                            pectoral: 0.05,
                            back: rgb(0.86, 0.84, 0.8),
                            belly: rgb(0.96, 0.94, 0.92),
                            fin: rgb(0.85, 0.8, 0.78),
                            eye: 0.12,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.08, 4.0, 7.0, 0.15),
            SWIM_SLOW,
        )
        .shiny(0.6),
        "pompeii_worm" => Recipe::new(
            build(|mb| {
                tube_cluster(
                    mb,
                    12,
                    0.35,
                    (0.4, 0.8),
                    0.045,
                    rgb(0.62, 0.6, 0.55),
                    51,
                    |mb, top, dir, rng| {
                        mb.blob(
                            top + dir * 0.03,
                            Vec3::new(0.05, 0.06, 0.05),
                            5,
                            3,
                            Paint::new(rgb(0.9, 0.88, 0.85)),
                        );
                        plume(
                            mb,
                            top + dir * 0.05,
                            dir,
                            0.1,
                            5,
                            rgb(0.85, rng.r(0.25, 0.4), 0.3),
                            rgb(0.9, 0.5, 0.4),
                            1.0,
                        );
                    },
                )
            }),
            Motion::Sway {
                amp: 0.04,
                speed: 1.4,
                k: 1.0,
            },
            Habit::Bottom,
        ),
        "vent_limpet" => Recipe::new(
            build(|mb| {
                let mut rng = Rng(61);
                for _ in 0..7 {
                    let p = Vec3::new(rng.r(-0.35, 0.35), 0.0, rng.r(-0.35, 0.35));
                    let s = rng.r(0.7, 1.2);
                    mb.with(
                        Transform::from_translation(p).with_scale(Vec3::splat(s)),
                        |mb| {
                            mb.lathe(
                                &[(0.0, 0.13), (0.03, 0.12), (0.08, 0.06), (0.11, 0.0)],
                                9,
                                false,
                                |u, a| {
                                    let ridge = ((a * 9.0 / TAU).fract() < 0.5) as i32 as f32;
                                    Paint::new(
                                        rgb(0.78, 0.72, 0.55)
                                            * (0.85 + 0.15 * ridge)
                                            * (1.0 - 0.2 * u),
                                    )
                                },
                                |_| 0.0,
                            )
                        },
                    );
                }
            }),
            Motion::Still,
            Habit::Bottom,
        ),
        "yeti_crab" => Recipe::new(
            build(|mb| {
                crab(
                    mb,
                    &Crab {
                        width: 0.35,
                        depth: 0.45,
                        height: 0.16,
                        shell: rgb(0.96, 0.95, 0.9),
                        under: rgb(0.85, 0.82, 0.76),
                        legs: rgb(0.93, 0.92, 0.86),
                        claw: rgb(0.95, 0.94, 0.88),
                        claw_size: 0.1,
                        long_arms: true,
                        hairy: Some(rgb(0.92, 0.86, 0.6)),
                        tail: true,
                    },
                    71,
                )
            }),
            Motion::Arms {
                amp: 0.04,
                speed: 3.0,
                k: 1.0,
                lobes: 3.0,
            },
            CRAWL,
        ),
        "vent_crab" => Recipe::new(
            build(|mb| {
                crab(
                    mb,
                    &Crab {
                        width: 0.6,
                        depth: 0.45,
                        height: 0.2,
                        shell: rgb(0.95, 0.93, 0.86),
                        under: rgb(0.82, 0.78, 0.7),
                        legs: rgb(0.9, 0.87, 0.8),
                        claw: rgb(0.97, 0.95, 0.9),
                        claw_size: 0.22,
                        long_arms: false,
                        hairy: None,
                        tail: false,
                    },
                    81,
                )
            }),
            Motion::Arms {
                amp: 0.05,
                speed: 3.0,
                k: 1.0,
                lobes: 3.0,
            },
            CRAWL,
        ),
        "vent_eelpout" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.5,
                        height: 0.2,
                        width: 0.16,
                        peak: 0.18,
                        snout: 0.45,
                        peduncle: 0.12,
                        tail: Tail::Round(0.6),
                        dorsal: vec![(0.22, 0.98, 0.35, 0.0)],
                        anal: vec![(0.45, 0.98, 0.3, 0.0)],
                        pectoral: 0.08,
                        back: rgb(0.82, 0.62, 0.6),
                        belly: rgb(0.92, 0.82, 0.78),
                        fin: rgb(0.78, 0.55, 0.55),
                        eye: 0.14,
                        ..default()
                    },
                    91,
                )
            }),
            swim(0.08, 4.0, 7.0, 0.15),
            SWIM_SLOW,
        ),
        "vent_octopus" => Recipe::new(
            build(|mb| octopus(mb, rgb(0.93, 0.88, 0.92), rgb(0.8, 0.68, 0.78), 101)),
            Motion::Arms {
                amp: 0.12,
                speed: 1.6,
                k: 3.0,
                lobes: 2.0,
            },
            CRAWL,
        ),
        "squat_lobster" => Recipe::new(
            build(|mb| {
                crab(
                    mb,
                    &Crab {
                        width: 0.3,
                        depth: 0.4,
                        height: 0.13,
                        shell: rgb(0.95, 0.5, 0.25),
                        under: rgb(0.95, 0.75, 0.6),
                        legs: rgb(0.93, 0.55, 0.3),
                        claw: rgb(0.97, 0.45, 0.22),
                        claw_size: 0.09,
                        long_arms: true,
                        hairy: Some(rgb(0.98, 0.8, 0.6)),
                        tail: true,
                    },
                    111,
                )
            }),
            Motion::Arms {
                amp: 0.04,
                speed: 3.0,
                k: 1.0,
                lobes: 3.0,
            },
            CRAWL,
        ),

        // ---------------- Cold seeps ----------------
        "methane_archaea" => Recipe::new(
            build(|mb| mat(mb, 1.2, rgb(0.82, 0.76, 0.9), rgb(0.95, 0.94, 0.92), 121)),
            Motion::Still,
            Habit::Bottom,
        ),
        "seep_tubeworm" => {
            let bush = |seed: u32| {
                build(move |mb| {
                    tube_cluster(
                        mb,
                        11,
                        0.4,
                        (1.4, 2.6),
                        0.04,
                        rgb(0.82, 0.72, 0.5),
                        seed,
                        |mb, top, dir, _| {
                            plume(
                                mb,
                                top,
                                dir,
                                0.14,
                                5,
                                rgb(0.85, 0.2, 0.15),
                                rgb(0.95, 0.4, 0.3),
                                1.0,
                            );
                        },
                    )
                })
            };
            Recipe::new(
                bush(131),
                Motion::Sway {
                    amp: 0.1,
                    speed: 0.7,
                    k: 2.0,
                },
                Habit::Bottom,
            )
            .more(bush(132))
            .tall(2.6)
        }
        "seep_mussel" => Recipe::new(
            build(|mb| {
                shell_bed(
                    mb,
                    12,
                    0.45,
                    0.42,
                    rgb(0.28, 0.22, 0.17),
                    rgb(0.5, 0.42, 0.3),
                    0.1,
                    141,
                )
            }),
            Motion::Still,
            Habit::Bottom,
        )
        .shiny(0.35),
        "seep_clam" => Recipe::new(
            build(|mb| {
                shell_bed(
                    mb,
                    8,
                    0.45,
                    0.45,
                    rgb(0.95, 0.93, 0.86),
                    rgb(0.75, 0.68, 0.55),
                    0.12,
                    151,
                )
            }),
            Motion::Still,
            Habit::Bottom,
        ),
        "ice_worm" => Recipe::new(
            build(|mb| {
                mb.blob(
                    Vec3::Y * 0.02,
                    Vec3::new(0.55, 0.12, 0.45),
                    9,
                    3,
                    Paint::new(rgb(0.95, 0.96, 0.98)),
                );
                let mut rng = Rng(161);
                for i in 0..9 {
                    let p = Vec3::new(rng.r(-0.35, 0.35), 0.08, rng.r(-0.28, 0.28));
                    mb.with(
                        Transform::from_translation(p)
                            .with_rotation(Quat::from_rotation_y(rng.r(0.0, TAU))),
                        |mb| worm(mb, 0.22, 0.025, rgb(0.95, 0.55, 0.6), 162 + i),
                    );
                }
            }),
            Motion::Sway {
                amp: 0.02,
                speed: 2.0,
                k: 3.0,
            },
            Habit::Bottom,
        ),
        "hagfish" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.6,
                        height: 0.16,
                        width: 0.14,
                        peak: 0.12,
                        snout: 0.6,
                        peduncle: 0.2,
                        tail: Tail::Round(0.5),
                        dorsal: vec![(0.7, 0.98, 0.25, 0.0)],
                        anal: vec![(0.75, 0.98, 0.2, 0.0)],
                        pectoral: 0.0,
                        back: rgb(0.72, 0.55, 0.58),
                        belly: rgb(0.85, 0.72, 0.72),
                        fin: rgb(0.7, 0.55, 0.55),
                        eye: 0.0,
                        ..default()
                    },
                    171,
                );
                for side in [-1.0f32, 1.0] {
                    for k in 0..2 {
                        let p = Vec3::new(side * 0.03, -0.02 - k as f32 * 0.03, 0.79);
                        mb.spike(
                            p,
                            p + Vec3::new(side * 0.05, -0.04, 0.08),
                            0.01,
                            3,
                            Paint::new(rgb(0.8, 0.6, 0.6)),
                            0.0,
                        );
                    }
                }
            }),
            swim(0.1, 4.5, 8.0, 0.2),
            SWIM_SLOW,
        ),
        "seep_sea_star" => Recipe::new(
            build(|mb| {
                star(
                    mb,
                    5,
                    0.55,
                    0.12,
                    rgb(0.95, 0.45, 0.2),
                    rgb(0.95, 0.75, 0.55),
                    None,
                    181,
                )
            }),
            Motion::Arms {
                amp: 0.06,
                speed: 0.8,
                k: 2.0,
                lobes: 1.0,
            },
            CRAWL,
        ),

        // ---------------- Open ocean ----------------
        "copepods" => Recipe::new(
            build(|mb| {
                school(mb, 12, Vec3::new(0.5, 0.35, 0.5), 191, |mb, s| {
                    let mut rng = Rng(s);
                    let c = jitter(rgb(0.95, 0.55, 0.2), &mut rng, 0.1);
                    mb.with(
                        Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                        |mb| {
                            mb.lathe(
                                &[
                                    (-0.06, 0.0),
                                    (-0.04, 0.025),
                                    (0.0, 0.035),
                                    (0.03, 0.025),
                                    (0.05, 0.0),
                                ],
                                5,
                                false,
                                |_, _| Paint::new(c),
                                |_| 0.5,
                            )
                        },
                    );
                    for side in [-1.0f32, 1.0] {
                        mb.tube(
                            &[
                                Vec3::new(0.0, 0.0, 0.04),
                                Vec3::new(side * 0.06, 0.02, 0.05),
                                Vec3::new(side * 0.13, 0.0, 0.0),
                            ],
                            |_| 0.004,
                            3,
                            false,
                            |_, _| Paint::new(c * 0.9),
                            |_| 0.5,
                        );
                    }
                    mb.blob(
                        Vec3::new(0.0, 0.015, 0.045),
                        Vec3::splat(0.01),
                        4,
                        2,
                        Paint::new(rgb(0.8, 0.1, 0.05)),
                    );
                })
            }),
            swim(0.015, 8.0, 3.0, 1.0),
            Habit::Drift,
        ),
        "krill" => Recipe::new(
            build(|mb| {
                school(mb, 7, Vec3::new(0.5, 0.25, 0.5), 201, |mb, s| {
                    shrimp(mb, 0.3, rgb(1.0, 0.55, 0.55), true, true, s)
                })
            }),
            swim(0.02, 7.0, 4.0, 0.2),
            Habit::Swim {
                range: 1.0,
                speed: 0.5,
            },
        )
        .glow(LinearRgba::rgb(0.3, 1.2, 2.0), 0.5),
        "salps" => Recipe::new(
            build_smooth(|mb| {
                for i in 0..6 {
                    let a = i as f32 * 0.5;
                    let p = Vec3::new(a.sin() * 0.25, 0.0, i as f32 * 0.24 - 0.6);
                    mb.with(
                        Transform::from_translation(p).with_rotation(
                            Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(a * 0.3),
                        ),
                        |mb| {
                            mb.lathe(
                                &[
                                    (-0.14, 0.05),
                                    (-0.12, 0.09),
                                    (0.0, 0.1),
                                    (0.12, 0.08),
                                    (0.14, 0.05),
                                ],
                                8,
                                false,
                                |_, _| Paint::new(rgb(0.8, 0.92, 1.0)).alpha(0.35),
                                |_| 0.25,
                            );
                            mb.blob(
                                Vec3::new(0.0, -0.05, 0.0),
                                Vec3::splat(0.03),
                                5,
                                3,
                                Paint::new(rgb(0.95, 0.55, 0.2)),
                            );
                        },
                    );
                }
            }),
            Motion::Pulse {
                amp: 0.08,
                speed: 2.0,
                k: 2.0,
            },
            Habit::Drift,
        )
        .translucent()
        .glow(LinearRgba::rgb(0.2, 0.5, 0.8), 0.6),
        "anchovy" => Recipe::new(
            build(|mb| {
                school(mb, 8, Vec3::new(0.6, 0.25, 0.7), 211, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.42,
                            height: 0.08,
                            width: 0.05,
                            peak: 0.35,
                            snout: 0.25,
                            peduncle: 0.2,
                            dorsal: vec![(0.4, 0.55, 0.5, 0.3)],
                            anal: vec![],
                            pectoral: 0.0,
                            back: rgb(0.35, 0.55, 0.6),
                            belly: rgb(0.88, 0.9, 0.92),
                            fin: rgb(0.7, 0.75, 0.78),
                            pattern: Pattern::Stripe(rgb(0.92, 0.95, 0.98), 0.1, 0.18),
                            eye: 0.18,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.03, 9.0, 5.0, 0.1),
            SWIM,
        )
        .shiny(0.35),
        "sardine" => Recipe::new(
            build(|mb| {
                school(mb, 7, Vec3::new(0.6, 0.25, 0.7), 221, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.5,
                            height: 0.13,
                            width: 0.07,
                            dorsal: vec![(0.38, 0.55, 0.5, 0.3)],
                            anal: vec![],
                            pectoral: 0.0,
                            back: rgb(0.2, 0.42, 0.55),
                            belly: rgb(0.9, 0.92, 0.94),
                            fin: rgb(0.6, 0.65, 0.7),
                            pattern: Pattern::Spots(rgb(0.1, 0.15, 0.2), 0.15),
                            eye: 0.17,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.035, 8.0, 5.0, 0.1),
            SWIM,
        )
        .shiny(0.3),
        "lanternfish" => Recipe::new(
            build(|mb| {
                school(mb, 3, Vec3::new(0.4, 0.2, 0.4), 231, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.5,
                            height: 0.13,
                            width: 0.08,
                            peak: 0.25,
                            snout: 0.5,
                            dorsal: vec![(0.35, 0.5, 0.5, 0.3)],
                            anal: vec![(0.55, 0.75, 0.35, 0.2)],
                            back: rgb(0.12, 0.14, 0.22),
                            belly: rgb(0.5, 0.52, 0.6),
                            fin: rgb(0.2, 0.22, 0.3),
                            eye: 0.2,
                            photophores: 5,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.04, 6.0, 5.0, 0.15),
            SWIM,
        )
        .glow(LinearRgba::rgb(0.4, 2.5, 4.0), 0.4),
        "moon_jelly" => Recipe::new(
            build_smooth(|mb| {
                jelly(
                    mb,
                    0.55,
                    rgb(0.85, 0.88, 1.0),
                    rgb(0.95, 0.6, 0.85),
                    0.35,
                    241,
                )
            }),
            Motion::Pulse {
                amp: 0.12,
                speed: 1.8,
                k: 3.0,
            },
            Habit::Drift,
        )
        .translucent()
        .glow(LinearRgba::rgb(0.25, 0.3, 0.6), 0.5),
        "humboldt_squid" => Recipe::new(
            build(|mb| squid(mb, 251)),
            swim(0.05, 3.0, 4.0, 0.0),
            SWIM_WIDE,
        )
        .shiny(0.4),
        "bluefin_tuna" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 2.4,
                        height: 0.6,
                        width: 0.42,
                        peak: 0.38,
                        snout: 0.18,
                        peduncle: 0.06,
                        tail: Tail::Lunate(1.1),
                        dorsal: vec![(0.28, 0.42, 0.35, 0.4), (0.5, 0.58, 0.45, 0.4)],
                        anal: vec![(0.52, 0.6, 0.4, 0.4)],
                        pectoral: 0.16,
                        back: rgb(0.1, 0.15, 0.35),
                        belly: rgb(0.85, 0.88, 0.9),
                        fin: rgb(0.2, 0.22, 0.3),
                        pattern: Pattern::Stripe(rgb(0.4, 0.5, 0.65), 0.05, 0.1),
                        eye: 0.1,
                        finlets: Some(rgb(0.95, 0.8, 0.2)),
                        ..default()
                    },
                    261,
                )
            }),
            swim(0.06, 4.5, 4.0, 0.05),
            SWIM_WIDE,
        )
        .shiny(0.25),
        "leatherback" => Recipe::new(
            build(|mb| turtle(mb, 271)),
            Motion::Arms {
                amp: 0.25,
                speed: 1.4,
                k: 1.5,
                lobes: 0.0,
            },
            SWIM_WIDE,
        ),
        "grenadier" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.8,
                        height: 0.38,
                        width: 0.26,
                        peak: 0.14,
                        snout: 0.45,
                        peduncle: 0.02,
                        tail: Tail::Point,
                        dorsal: vec![(0.14, 0.24, 0.8, 0.3), (0.3, 0.98, 0.12, 0.0)],
                        anal: vec![(0.3, 0.98, 0.15, 0.0)],
                        pectoral: 0.1,
                        back: rgb(0.48, 0.44, 0.42),
                        belly: rgb(0.68, 0.64, 0.62),
                        fin: rgb(0.42, 0.38, 0.38),
                        eye: 0.24,
                        ..default()
                    },
                    281,
                )
            }),
            swim(0.06, 3.0, 6.0, 0.05),
            SWIM_SLOW,
        ),

        // ---------------- Kelp forest ----------------
        "giant_kelp" => Recipe::new(
            build(|mb| kelp(mb, 291, 3)),
            Motion::Sway {
                amp: 0.35,
                speed: 0.7,
                k: 1.5,
            },
            Habit::Bottom,
        )
        .more(build(|mb| kelp(mb, 292, 2)))
        .tall(3.2),
        "sea_lettuce" => Recipe::new(
            build(|mb| lettuce(mb, 301)),
            Motion::Sway {
                amp: 0.08,
                speed: 1.0,
                k: 3.0,
            },
            Habit::Bottom,
        ),
        "purple_urchin" => Recipe::new(
            build(|mb| {
                let mut rng = Rng(311);
                for i in 0..3 {
                    let p = Vec3::new(rng.r(-0.3, 0.3), 0.0, rng.r(-0.3, 0.3));
                    let s = rng.r(0.75, 1.1);
                    mb.with(
                        Transform::from_translation(p).with_scale(Vec3::splat(s)),
                        |mb| urchin(mb, 312 + i),
                    );
                }
            }),
            Motion::Still,
            Habit::Bottom,
        ),
        "red_abalone" => {
            Recipe::new(build(|mb| abalone(mb, 321)), Motion::Still, Habit::Bottom).shiny(0.5)
        }
        "sea_otter" => Recipe::new(
            build(|mb| otter(mb, 331)),
            swim(0.04, 1.2, 2.0, 0.6),
            Habit::Surface,
        ),
        "sheephead" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.0,
                        height: 0.34,
                        width: 0.18,
                        peak: 0.35,
                        snout: 0.35,
                        hump: 0.1,
                        tail: Tail::Round(0.9),
                        dorsal: vec![(0.25, 0.8, 0.35, 0.1)],
                        anal: vec![(0.55, 0.8, 0.35, 0.1)],
                        back: rgb(0.85, 0.3, 0.3),
                        belly: rgb(0.9, 0.45, 0.42),
                        fin: rgb(0.15, 0.12, 0.12),
                        pattern: Pattern::Bands(vec![
                            (0.0, 0.3, rgb(0.12, 0.1, 0.1)),
                            (0.72, 1.0, rgb(0.12, 0.1, 0.1)),
                        ]),
                        ..default()
                    },
                    341,
                );
                mb.blob(
                    Vec3::new(0.0, -0.08, 0.42),
                    Vec3::new(0.06, 0.04, 0.06),
                    6,
                    3,
                    Paint::new(rgb(0.97, 0.97, 0.95)),
                );
            }),
            swim(0.05, 4.0, 5.0, 0.15),
            SWIM,
        ),
        "harbor_seal" => Recipe::new(
            build(|mb| seal(mb, 351)),
            swim(0.08, 2.5, 3.0, 0.15),
            SWIM_WIDE,
        )
        .shiny(0.35),

        // ---------------- Coral reef ----------------
        "reef_coral" => Recipe::new(
            build(|mb| coral_head(mb, 361, 0)),
            Motion::Still,
            Habit::Bottom,
        )
        .more(build(|mb| coral_head(mb, 362, 1)))
        .more(build(|mb| coral_head(mb, 363, 2))),
        "turf_algae" => Recipe::new(
            build(|mb| {
                let mut rng = Rng(371);
                for _ in 0..28 {
                    let a = rng.r(0.0, TAU);
                    let d = rng.f().sqrt() * 0.55;
                    let p = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
                    let c = if rng.f() < 0.5 {
                        rgb(0.45, 0.5, 0.18)
                    } else {
                        rgb(0.5, 0.3, 0.2)
                    };
                    let tip =
                        p + Vec3::new(rng.r(-0.05, 0.05), rng.r(0.08, 0.2), rng.r(-0.05, 0.05));
                    mb.spike(p, tip, 0.03, 3, Paint::new(jitter(c, &mut rng, 0.15)), 1.0);
                }
            }),
            Motion::Sway {
                amp: 0.04,
                speed: 1.5,
                k: 1.0,
            },
            Habit::Bottom,
        ),
        "parrotfish" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.0,
                        height: 0.36,
                        width: 0.22,
                        peak: 0.35,
                        snout: 0.42,
                        peduncle: 0.25,
                        tail: Tail::Round(1.0),
                        dorsal: vec![(0.25, 0.8, 0.3, 0.05)],
                        anal: vec![(0.55, 0.8, 0.3, 0.05)],
                        back: rgb(0.15, 0.7, 0.62),
                        belly: rgb(0.45, 0.85, 0.75),
                        fin: rgb(0.85, 0.45, 0.6),
                        fin_tip: Some(rgb(0.2, 0.5, 0.85)),
                        pattern: Pattern::Scales(rgb(0.9, 0.5, 0.65)),
                        ..default()
                    },
                    381,
                );
                mb.blob(
                    Vec3::new(0.0, -0.02, 0.5),
                    Vec3::new(0.07, 0.06, 0.05),
                    6,
                    3,
                    Paint::new(rgb(0.9, 0.9, 0.8)),
                );
            }),
            swim(0.05, 4.0, 5.0, 0.15),
            SWIM,
        ),
        "crown_of_thorns" => Recipe::new(
            build(|mb| {
                star(
                    mb,
                    14,
                    0.55,
                    0.08,
                    rgb(0.55, 0.2, 0.38),
                    rgb(0.7, 0.45, 0.5),
                    Some(rgb(0.95, 0.55, 0.45)),
                    391,
                )
            }),
            Motion::Arms {
                amp: 0.05,
                speed: 0.7,
                k: 2.0,
                lobes: 2.0,
            },
            CRAWL,
        ),
        "sea_cucumber" => Recipe::new(
            build(|mb| {
                let path: Vec<Vec3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        Vec3::new((t * 4.0).sin() * 0.06, 0.1, 0.45 - t * 0.9)
                    })
                    .collect();
                let mut rng = Rng(401);
                mb.tube(
                    &path,
                    |u| 0.11 * (0.75 + 0.35 * (u * PI).sin()) * (1.0 + 0.08 * (u * 30.0).sin()),
                    7,
                    true,
                    |_, a| {
                        let c = if a.cos() > -0.3 {
                            rgb(0.3, 0.2, 0.14)
                        } else {
                            rgb(0.55, 0.42, 0.3)
                        };
                        Paint::new(jitter(c, &mut rng, 0.12))
                    },
                    |u| u,
                );
                for i in 0..10 {
                    let t = 0.1 + i as f32 * 0.08;
                    let p = Vec3::new(rng.r(-0.06, 0.06), 0.19, 0.45 - t * 0.9);
                    mb.spike(
                        p,
                        p + Vec3::new(rng.r(-0.05, 0.05), 0.07, 0.0),
                        0.025,
                        3,
                        Paint::new(rgb(0.6, 0.45, 0.3)),
                        t,
                    );
                }
            }),
            swim(0.04, 0.8, 4.0, 0.3),
            CRAWL,
        ),
        "reef_sponge" => Recipe::new(
            build(|mb| tube_sponge(mb, 4, rgb(0.55, 0.32, 0.68), 431)),
            Motion::Still,
            Habit::Bottom,
        )
        .more(build(|mb| tube_sponge(mb, 3, rgb(0.85, 0.45, 0.6), 433)))
        .more(build(|mb| tube_sponge(mb, 5, rgb(0.35, 0.45, 0.75), 435)))
        .tall(0.9),
        // White, yellow, orange and (rarely seen) green morphs, all with black specks.
        "sea_bunny" => {
            let speck = rgb(0.07, 0.07, 0.09);
            Recipe::new(
                build(|mb| sea_bunny(mb, 0.42, rgb(0.97, 0.96, 0.93), speck, 441)),
                swim(0.025, 1.4, 3.0, 0.7),
                BUNNY_HOP,
            )
            .more(build(|mb| {
                sea_bunny(mb, 0.42, rgb(0.98, 0.86, 0.4), speck, 443)
            }))
            .more(build(|mb| {
                sea_bunny(mb, 0.42, rgb(0.97, 0.72, 0.38), speck, 445)
            }))
            .more(build(|mb| {
                sea_bunny(mb, 0.42, rgb(0.72, 0.85, 0.55), speck, 447)
            }))
        }
        "giant_triton" => {
            Recipe::new(build(|mb| triton_shell(mb, 411)), Motion::Still, CRAWL).shiny(0.35)
        }
        "humphead_wrasse" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.6,
                        height: 0.6,
                        width: 0.32,
                        peak: 0.4,
                        snout: 0.4,
                        peduncle: 0.22,
                        hump: 0.35,
                        tail: Tail::Round(0.9),
                        dorsal: vec![(0.3, 0.82, 0.3, 0.05)],
                        anal: vec![(0.58, 0.82, 0.3, 0.05)],
                        back: rgb(0.2, 0.5, 0.45),
                        belly: rgb(0.35, 0.65, 0.6),
                        fin: rgb(0.2, 0.42, 0.5),
                        fin_tip: Some(rgb(0.9, 0.75, 0.3)),
                        pattern: Pattern::Squiggles(rgb(0.15, 0.3, 0.4)),
                        eye: 0.1,
                        ..default()
                    },
                    421,
                );
                mb.blob(
                    Vec3::new(0.0, -0.08, 0.8),
                    Vec3::new(0.09, 0.07, 0.07),
                    6,
                    3,
                    Paint::new(rgb(0.25, 0.55, 0.5)),
                );
            }),
            swim(0.06, 2.5, 4.0, 0.15),
            SWIM_SLOW,
        ),
        "reef_shark" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 2.8,
                        height: 0.5,
                        width: 0.45,
                        peak: 0.33,
                        snout: 0.15,
                        peduncle: 0.12,
                        tail: Tail::Shark(1.0),
                        dorsal: vec![(0.3, 0.45, 0.85, 0.6), (0.72, 0.78, 0.3, 0.3)],
                        anal: vec![(0.72, 0.78, 0.25, 0.3)],
                        pectoral: 0.3,
                        back: rgb(0.5, 0.52, 0.55),
                        belly: rgb(0.9, 0.9, 0.88),
                        fin: rgb(0.5, 0.52, 0.55),
                        fin_tip: Some(rgb(0.08, 0.08, 0.1)),
                        eye: 0.07,
                        ..default()
                    },
                    431,
                );
                // Gill slits.
                for side in [-1.0f32, 1.0] {
                    for k in 0..4 {
                        let z = 0.62 - k as f32 * 0.06;
                        mb.fan(
                            &[
                                Vec3::new(side * 0.2, 0.08, z),
                                Vec3::new(side * 0.205, -0.06, z - 0.02),
                                Vec3::new(side * 0.2, 0.08, z - 0.02),
                            ],
                            |_| Paint::new(rgb(0.3, 0.3, 0.32)),
                            |_| 0.25,
                        );
                    }
                }
            }),
            swim(0.1, 2.2, 3.5, 0.05),
            SWIM_WIDE,
        )
        .shiny(0.45),

        // ---------------- Tier 5: large predators ----------------
        "giant_squid" => Recipe::new(
            build(|mb| {
                big_squid(
                    mb,
                    rgb(0.62, 0.2, 0.17),
                    rgb(0.88, 0.62, 0.5),
                    3.2,
                    2.4,
                    571,
                )
            }),
            swim(0.05, 1.6, 3.0, 0.0),
            CRUISE,
        )
        .shiny(0.4)
        .crowd(2),
        "elephant_seal" => Recipe::new(
            build(|mb| {
                pinniped(
                    mb,
                    &Pinniped {
                        len: 3.4,
                        girth: 1.0,
                        back: rgb(0.42, 0.36, 0.3),
                        belly: rgb(0.6, 0.54, 0.46),
                        trunk: true,
                        ears: false,
                        flipper: 0.15,
                    },
                    581,
                )
            }),
            swim(0.08, 1.6, 3.0, 0.15),
            CRUISE,
        )
        .shiny(0.5)
        .crowd(3),
        "swordfish" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 2.6,
                        height: 0.5,
                        width: 0.4,
                        peak: 0.3,
                        snout: 0.25,
                        peduncle: 0.08,
                        tail: Tail::Lunate(1.2),
                        dorsal: vec![(0.22, 0.3, 0.95, 0.3), (0.86, 0.9, 0.2, 0.2)],
                        anal: vec![(0.8, 0.86, 0.25, 0.2)],
                        pectoral: 0.18,
                        back: rgb(0.24, 0.2, 0.32),
                        belly: rgb(0.72, 0.72, 0.74),
                        fin: rgb(0.2, 0.18, 0.26),
                        eye: 0.17,
                        ..default()
                    },
                    591,
                );
                // The sword: a long, flat bill.
                mb.tube(
                    &[Vec3::new(0.0, 0.02, 1.28), Vec3::new(0.0, 0.02, 2.4)],
                    |u| 0.07 * (1.0 - u * 0.85),
                    6,
                    true,
                    |_, _| Paint::new(rgb(0.26, 0.22, 0.3)),
                    |_| 0.0,
                );
            }),
            swim(0.06, 3.5, 4.0, 0.05),
            CRUISE,
        )
        .shiny(0.3)
        .crowd(4),
        "mahi_mahi" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 1.5,
                        height: 0.42,
                        width: 0.16,
                        peak: 0.18,
                        snout: 0.8,
                        peduncle: 0.12,
                        hump: 0.25,
                        tail: Tail::Fork(1.1),
                        dorsal: vec![(0.08, 0.86, 0.45, 0.15)],
                        anal: vec![(0.5, 0.86, 0.35, 0.15)],
                        pectoral: 0.1,
                        back: rgb(0.1, 0.55, 0.45),
                        belly: rgb(0.95, 0.85, 0.25),
                        fin: rgb(0.15, 0.45, 0.7),
                        pattern: Pattern::Spots(rgb(0.15, 0.35, 0.6), 0.25),
                        eye: 0.1,
                        ..default()
                    },
                    601,
                )
            }),
            swim(0.06, 4.5, 4.5, 0.1),
            SWIM_WIDE,
        )
        .shiny(0.25)
        .crowd(5),
        "sea_lion" => Recipe::new(
            build(|mb| {
                pinniped(
                    mb,
                    &Pinniped {
                        len: 2.2,
                        girth: 0.55,
                        back: rgb(0.42, 0.3, 0.18),
                        belly: rgb(0.55, 0.42, 0.28),
                        trunk: false,
                        ears: true,
                        flipper: 0.28,
                    },
                    611,
                )
            }),
            swim(0.08, 2.8, 3.0, 0.15),
            CRUISE,
        )
        .shiny(0.35)
        .crowd(4),

        // ---------------- Tier 6: the apex ----------------
        "sperm_whale" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 7.5,
                        girth: 1.4,
                        width: 1.25,
                        peak: 0.12,
                        snout: 0.88,
                        back: rgb(0.27, 0.26, 0.27),
                        belly: rgb(0.36, 0.35, 0.35),
                        coat: Coat::Wrinkled,
                        dorsal: (0.62, 0.03, 0.4),
                        flipper: 0.07,
                        fluke: 0.32,
                        beak: 0.0,
                        jaw: true,
                    },
                    701,
                )
            }),
            fluke(0.15, 1.0, 2.6, 0.05),
            CRUISE,
        )
        .shiny(0.45)
        .crowd(2),
        "cuvier_beaked_whale" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 5.0,
                        girth: 0.95,
                        width: 0.9,
                        peak: 0.35,
                        snout: 0.25,
                        back: rgb(0.45, 0.38, 0.33),
                        belly: rgb(0.7, 0.65, 0.58),
                        coat: Coat::Scarred(rgb(0.9, 0.88, 0.82)),
                        dorsal: (0.66, 0.035, 0.6),
                        flipper: 0.07,
                        fluke: 0.25,
                        beak: 0.04,
                        jaw: false,
                    },
                    711,
                )
            }),
            fluke(0.12, 1.4, 2.8, 0.05),
            CRUISE,
        )
        .shiny(0.45)
        .crowd(2),
        "blue_whale" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 9.0,
                        girth: 1.15,
                        width: 1.1,
                        peak: 0.3,
                        snout: 0.22,
                        back: rgb(0.36, 0.45, 0.55),
                        belly: rgb(0.55, 0.6, 0.66),
                        coat: Coat::Baleen {
                            mottle: rgb(0.6, 0.67, 0.74),
                            pleats: rgb(0.78, 0.78, 0.76),
                        },
                        dorsal: (0.75, 0.012, 0.5),
                        flipper: 0.1,
                        fluke: 0.25,
                        beak: 0.0,
                        jaw: false,
                    },
                    721,
                )
            }),
            fluke(0.12, 0.8, 2.4, 0.04),
            CRUISE,
        )
        .shiny(0.5)
        .crowd(2),
        "humpback_whale" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 6.5,
                        girth: 1.35,
                        width: 1.2,
                        peak: 0.32,
                        snout: 0.3,
                        back: rgb(0.13, 0.14, 0.16),
                        belly: rgb(0.85, 0.85, 0.83),
                        coat: Coat::Baleen {
                            mottle: rgb(0.65, 0.65, 0.64),
                            pleats: rgb(0.9, 0.9, 0.88),
                        },
                        dorsal: (0.66, 0.025, 0.3),
                        flipper: 0.32,
                        fluke: 0.32,
                        beak: 0.0,
                        jaw: false,
                    },
                    731,
                );
                // Knobbly tubercles on the head.
                let mut rng = Rng(732);
                for _ in 0..14 {
                    let z = 3.25 - rng.r(0.1, 1.0);
                    let x = rng.r(-0.35, 0.35);
                    mb.blob(
                        Vec3::new(x, 0.42 - x.abs() * 0.4, z),
                        Vec3::splat(0.06),
                        4,
                        2,
                        Paint::new(rgb(0.2, 0.2, 0.22)),
                    );
                }
            }),
            fluke(0.14, 1.0, 2.6, 0.05),
            CRUISE,
        )
        .shiny(0.5)
        .crowd(2),
        "common_dolphin" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 2.2,
                        girth: 0.42,
                        width: 0.38,
                        peak: 0.33,
                        snout: 0.3,
                        back: rgb(0.14, 0.15, 0.2),
                        belly: rgb(0.92, 0.92, 0.9),
                        coat: Coat::Hourglass(rgb(0.72, 0.62, 0.42)),
                        dorsal: (0.45, 0.09, 0.6),
                        flipper: 0.12,
                        fluke: 0.25,
                        beak: 0.12,
                        jaw: false,
                    },
                    741,
                )
            }),
            fluke(0.08, 3.2, 3.2, 0.05),
            SWIM_WIDE,
        )
        .shiny(0.25)
        .crowd(5),
        "bottlenose_dolphin" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 2.8,
                        girth: 0.58,
                        width: 0.52,
                        peak: 0.33,
                        snout: 0.32,
                        back: rgb(0.4, 0.43, 0.47),
                        belly: rgb(0.82, 0.83, 0.84),
                        coat: Coat::Plain,
                        dorsal: (0.45, 0.085, 0.6),
                        flipper: 0.12,
                        fluke: 0.25,
                        beak: 0.08,
                        jaw: false,
                    },
                    751,
                )
            }),
            fluke(0.08, 2.8, 3.2, 0.05),
            SWIM_WIDE,
        )
        .shiny(0.25)
        .crowd(4),
        "orca" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 4.6,
                        girth: 0.95,
                        width: 0.85,
                        peak: 0.33,
                        snout: 0.3,
                        back: rgb(0.05, 0.05, 0.06),
                        belly: rgb(0.95, 0.95, 0.93),
                        coat: Coat::Orca,
                        dorsal: (0.45, 0.2, 0.08),
                        flipper: 0.14,
                        fluke: 0.26,
                        beak: 0.0,
                        jaw: false,
                    },
                    761,
                )
            }),
            fluke(0.1, 1.8, 3.0, 0.05),
            CRUISE,
        )
        .shiny(0.2)
        .crowd(3),
        "mako_shark" => Recipe::new(
            build(|mb| {
                shark(
                    mb,
                    &Fish {
                        len: 2.6,
                        height: 0.5,
                        width: 0.44,
                        peak: 0.35,
                        snout: 0.08,
                        peduncle: 0.1,
                        tail: Tail::Lunate(1.1),
                        dorsal: vec![(0.3, 0.42, 0.75, 0.5), (0.74, 0.77, 0.18, 0.3)],
                        anal: vec![(0.74, 0.77, 0.15, 0.3)],
                        pectoral: 0.2,
                        back: rgb(0.16, 0.25, 0.5),
                        belly: rgb(0.93, 0.93, 0.92),
                        fin: rgb(0.16, 0.25, 0.5),
                        eye: 0.1,
                        ..default()
                    },
                    771,
                )
            }),
            swim(0.07, 3.0, 3.5, 0.05),
            CRUISE,
        )
        .shiny(0.3)
        .crowd(3),
        "blue_shark" => Recipe::new(
            build(|mb| {
                shark(
                    mb,
                    &Fish {
                        len: 3.0,
                        height: 0.42,
                        width: 0.38,
                        peak: 0.38,
                        snout: 0.08,
                        peduncle: 0.1,
                        tail: Tail::Shark(1.0),
                        dorsal: vec![(0.36, 0.48, 0.6, 0.5), (0.74, 0.77, 0.18, 0.3)],
                        anal: vec![(0.74, 0.77, 0.15, 0.3)],
                        pectoral: 0.36,
                        back: rgb(0.13, 0.32, 0.72),
                        belly: rgb(0.93, 0.94, 0.95),
                        fin: rgb(0.15, 0.32, 0.68),
                        eye: 0.1,
                        ..default()
                    },
                    781,
                )
            }),
            swim(0.1, 2.0, 3.5, 0.05),
            CRUISE,
        )
        .shiny(0.35)
        .crowd(3),
        "great_white" => Recipe::new(
            build(|mb| {
                shark(
                    mb,
                    &Fish {
                        len: 4.2,
                        height: 0.95,
                        width: 0.85,
                        peak: 0.38,
                        snout: 0.12,
                        peduncle: 0.1,
                        tail: Tail::Lunate(1.0),
                        dorsal: vec![(0.32, 0.45, 0.6, 0.4), (0.76, 0.79, 0.12, 0.3)],
                        anal: vec![(0.76, 0.79, 0.1, 0.3)],
                        pectoral: 0.2,
                        back: rgb(0.38, 0.4, 0.43),
                        belly: rgb(0.95, 0.95, 0.94),
                        fin: rgb(0.36, 0.38, 0.41),
                        fin_tip: Some(rgb(0.1, 0.1, 0.12)),
                        eye: 0.06,
                        ..default()
                    },
                    791,
                )
            }),
            swim(0.09, 1.8, 3.0, 0.05),
            CRUISE,
        )
        .shiny(0.4)
        .crowd(2),
        "tiger_shark" => Recipe::new(
            build(|mb| {
                let mut bands = Vec::new();
                for i in 0..9 {
                    let t = 0.3 + i as f32 * 0.065;
                    bands.push((t, t + 0.022, rgb(0.24, 0.24, 0.22)));
                }
                shark(
                    mb,
                    &Fish {
                        len: 3.8,
                        height: 0.75,
                        width: 0.72,
                        peak: 0.3,
                        snout: 0.35,
                        peduncle: 0.1,
                        tail: Tail::Shark(1.15),
                        dorsal: vec![(0.32, 0.45, 0.55, 0.5), (0.74, 0.77, 0.15, 0.3)],
                        anal: vec![(0.74, 0.77, 0.12, 0.3)],
                        pectoral: 0.22,
                        back: rgb(0.48, 0.47, 0.42),
                        belly: rgb(0.9, 0.89, 0.84),
                        fin: rgb(0.45, 0.44, 0.4),
                        pattern: Pattern::Bands(bands),
                        eye: 0.07,
                        ..default()
                    },
                    801,
                )
            }),
            swim(0.1, 1.6, 3.0, 0.05),
            CRUISE,
        )
        .shiny(0.45)
        .crowd(2),

        // ---------------- Whale fall ----------------
        "whalefall_bacteria" => Recipe::new(
            build(|mb| mat(mb, 1.2, rgb(0.96, 0.95, 0.9), rgb(0.85, 0.9, 0.95), 13)),
            Motion::Still,
            Habit::Bottom,
        ),
        "osedax" => {
            // A fuzz of short pale tubes with red-tipped plumes, rooted in bone.
            let worms = |seed: u32, n: usize| {
                build(move |mb| {
                    tube_cluster(
                        mb,
                        n,
                        0.3,
                        (0.25, 0.5),
                        0.03,
                        rgb(0.95, 0.88, 0.85),
                        seed,
                        |mb, top, dir, _rng| {
                            plume(
                                mb,
                                top - dir * 0.02,
                                dir,
                                0.12,
                                5,
                                rgb(0.9, 0.2, 0.25),
                                rgb(1.0, 0.5, 0.5),
                                1.0,
                            );
                        },
                    )
                })
            };
            Recipe::new(
                worms(1201, 14),
                Motion::Sway {
                    amp: 0.05,
                    speed: 1.2,
                    k: 3.0,
                },
                Habit::Bottom,
            )
            .more(worms(1202, 10))
        }
        "whalefall_amphipod" => Recipe::new(
            build(|mb| {
                school(mb, 9, Vec3::new(0.5, 0.15, 0.5), 1211, |mb, s| {
                    shrimp(mb, 0.18, rgb(0.92, 0.75, 0.6), false, false, s)
                })
            }),
            swim(0.02, 7.0, 4.0, 0.2),
            Habit::Swim {
                range: 0.8,
                speed: 0.6,
            },
        ),
        "whalefall_mussel" => Recipe::new(
            build(|mb| {
                shell_bed(
                    mb,
                    14,
                    0.35,
                    0.18,
                    rgb(0.3, 0.27, 0.2),
                    rgb(0.62, 0.55, 0.4),
                    0.08,
                    1221,
                )
            }),
            Motion::Still,
            Habit::Bottom,
        )
        .shiny(0.4),
        "king_crab" => Recipe::new(
            build(|mb| {
                crab(
                    mb,
                    &Crab {
                        width: 0.7,
                        depth: 0.6,
                        height: 0.28,
                        shell: rgb(0.75, 0.2, 0.12),
                        under: rgb(0.92, 0.78, 0.6),
                        legs: rgb(0.7, 0.2, 0.12),
                        claw: rgb(0.8, 0.28, 0.16),
                        claw_size: 0.2,
                        long_arms: true,
                        hairy: None,
                        tail: false,
                    },
                    1231,
                )
            }),
            Motion::Arms {
                amp: 0.05,
                speed: 2.0,
                k: 1.0,
                lobes: 3.0,
            },
            CRAWL,
        ),
        "sleeper_shark" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 3.4,
                        height: 0.62,
                        width: 0.6,
                        peak: 0.4,
                        snout: 0.2,
                        peduncle: 0.16,
                        tail: Tail::Shark(0.7),
                        dorsal: vec![(0.45, 0.55, 0.3, 0.3), (0.68, 0.76, 0.28, 0.3)],
                        anal: vec![],
                        pectoral: 0.25,
                        back: rgb(0.28, 0.27, 0.27),
                        belly: rgb(0.42, 0.4, 0.4),
                        fin: rgb(0.26, 0.25, 0.25),
                        fin_tip: None,
                        eye: 0.05,
                        ..default()
                    },
                    1241,
                );
            }),
            swim(0.06, 0.8, 3.0, 0.05),
            SWIM_SLOW,
        ),
        // ---------------- The deep water column ----------------
        "bristlemouth" => Recipe::new(
            build(|mb| {
                school(mb, 5, Vec3::new(0.45, 0.25, 0.45), 1301, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.4,
                            height: 0.08,
                            width: 0.05,
                            peak: 0.3,
                            snout: 0.7,
                            peduncle: 0.25,
                            dorsal: vec![(0.5, 0.62, 0.4, 0.2)],
                            anal: vec![(0.5, 0.75, 0.4, 0.2)],
                            back: rgb(0.1, 0.1, 0.12),
                            belly: rgb(0.2, 0.2, 0.24),
                            fin: rgb(0.15, 0.15, 0.18),
                            eye: 0.12,
                            photophores: 6,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.04, 6.0, 5.0, 0.15),
            SWIM,
        )
        .glow(LinearRgba::rgb(0.3, 1.6, 3.0), 0.5),
        "vampire_squid" => Recipe::new(
            build(|mb| vampire_squid(mb, 1311)),
            Motion::Pulse {
                amp: 0.1,
                speed: 0.9,
                k: 2.0,
            },
            Habit::Drift,
        )
        .shiny(0.5)
        .glow(LinearRgba::rgb(0.4, 1.4, 3.5), 0.7)
        .crowd(3),
        "anglerfish" => Recipe::new(
            build(|mb| anglerfish(mb, 1321)),
            swim(0.03, 1.5, 3.0, 0.2),
            SWIM_SLOW,
        )
        .shiny(0.3)
        .glow(LinearRgba::rgb(0.6, 2.8, 3.4), 0.6)
        .crowd(3),
        "stoplight_loosejaw" => Recipe::new(
            build(|mb| loosejaw(mb, 1331)),
            swim(0.06, 3.5, 6.0, 0.05),
            SWIM,
        )
        .shiny(0.3)
        .glow(LinearRgba::rgb(3.5, 0.3, 0.2), 0.4)
        .crowd(4),

        // ---------------- Polar seas ----------------
        // Ice algae and Phaeocystis are drawn as plankton haze, like the other drifting algae.
        "arctic_copepod" => Recipe::new(
            build(|mb| copepod_swarm(mb, 10, rgb(0.92, 0.32, 0.18), 1401)),
            swim(0.015, 8.0, 3.0, 1.0),
            Habit::Drift,
        ),
        "ice_amphipod" => Recipe::new(
            build(|mb| {
                school(mb, 4, Vec3::new(0.4, 0.15, 0.4), 1411, |mb, s| {
                    shrimp(mb, 0.32, rgb(0.95, 0.62, 0.42), false, true, s)
                })
            }),
            swim(0.02, 5.0, 4.0, 0.2),
            Habit::Swim {
                range: 0.8,
                speed: 0.3,
            },
        ),
        "arctic_clam" => Recipe::new(
            build(|mb| {
                shell_bed(
                    mb,
                    7,
                    0.42,
                    0.3,
                    rgb(0.86, 0.83, 0.76),
                    rgb(0.58, 0.52, 0.44),
                    0.35,
                    1421,
                );
                // Siphons poking up out of the mud.
                let mut rng = Rng(1422);
                for _ in 0..7 {
                    let a = rng.r(0.0, TAU);
                    let r = rng.r(0.05, 0.42);
                    let base = Vec3::new(a.cos() * r, 0.0, a.sin() * r);
                    let h = rng.r(0.18, 0.34);
                    mb.tube(
                        &[
                            base,
                            base + Vec3::new(rng.r(-0.03, 0.03), h, rng.r(-0.03, 0.03)),
                        ],
                        |u| 0.035 * (1.0 - 0.2 * u),
                        5,
                        true,
                        |u, _| Paint::new(rgb(0.78, 0.68, 0.6).lerp(rgb(0.5, 0.38, 0.32), u)),
                        |u| u,
                    );
                }
            }),
            Motion::Sway {
                amp: 0.02,
                speed: 0.8,
                k: 2.0,
            },
            Habit::Bottom,
        ),
        "arctic_cod" => Recipe::new(
            build(|mb| {
                school(mb, 4, Vec3::new(0.45, 0.2, 0.45), 1431, |mb, s| {
                    fish(
                        mb,
                        &Fish {
                            len: 0.6,
                            height: 0.12,
                            width: 0.08,
                            peak: 0.3,
                            snout: 0.35,
                            peduncle: 0.1,
                            tail: Tail::Round(0.7),
                            dorsal: vec![
                                (0.25, 0.38, 0.35, 0.1),
                                (0.42, 0.58, 0.3, 0.1),
                                (0.62, 0.8, 0.3, 0.1),
                            ],
                            anal: vec![(0.42, 0.6, 0.3, 0.1), (0.62, 0.8, 0.3, 0.1)],
                            back: rgb(0.45, 0.4, 0.32),
                            belly: rgb(0.85, 0.85, 0.82),
                            fin: rgb(0.4, 0.38, 0.33),
                            pattern: Pattern::Spots(rgb(0.25, 0.22, 0.18), 0.3),
                            eye: 0.18,
                            lite: true,
                            ..default()
                        },
                        s,
                    )
                })
            }),
            swim(0.05, 5.0, 5.0, 0.12),
            SWIM,
        )
        .shiny(0.35),
        "ringed_seal" => Recipe::new(
            build(|mb| {
                pinniped(
                    mb,
                    &Pinniped {
                        len: 1.5,
                        girth: 0.5,
                        back: rgb(0.34, 0.36, 0.38),
                        belly: rgb(0.7, 0.7, 0.68),
                        trunk: false,
                        ears: false,
                        flipper: 0.14,
                    },
                    1441,
                );
                // The pale rings on the back that give the seal its name.
                let mut rng = Rng(1442);
                for _ in 0..26 {
                    let z = rng.r(-0.55, 0.45);
                    let a = rng.r(-1.1, 1.1);
                    let r = 0.23 * (1.0 - (z / 0.75).powi(2)).max(0.2).sqrt();
                    let c = Vec3::new(a.sin() * r, a.cos() * r, z);
                    let n = c.normalize_or_zero();
                    for k in 0..5 {
                        let b = k as f32 / 5.0 * TAU;
                        let tangent = n.cross(Vec3::Z).normalize_or_zero();
                        let off = (tangent * b.cos() + Vec3::Z * b.sin()) * 0.035;
                        mb.blob(
                            c + off + n * 0.01,
                            Vec3::splat(0.012),
                            4,
                            2,
                            Paint::new(rgb(0.78, 0.78, 0.76)),
                        );
                    }
                }
            }),
            swim(0.08, 2.6, 3.0, 0.15),
            SWIM_WIDE,
        )
        .shiny(0.35)
        .crowd(5),
        "beluga" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 3.0,
                        girth: 0.82,
                        width: 0.78,
                        peak: 0.38,
                        snout: 0.35,
                        back: rgb(0.93, 0.94, 0.93),
                        belly: rgb(0.96, 0.96, 0.95),
                        coat: Coat::Plain,
                        // No dorsal fin, only a low ridge: handy under sea ice.
                        dorsal: (0.5, 0.0, 0.0),
                        flipper: 0.12,
                        fluke: 0.26,
                        beak: 0.03,
                        jaw: false,
                    },
                    1451,
                );
                // The round, squishy melon on the forehead.
                mb.blob(
                    Vec3::new(0.0, 0.16, 1.3),
                    Vec3::new(0.25, 0.24, 0.24),
                    8,
                    5,
                    Paint::new(rgb(0.95, 0.96, 0.95)),
                );
            }),
            fluke(0.08, 1.8, 3.0, 0.08),
            CRUISE,
        )
        .shiny(0.3)
        .crowd(4),
        "narwhal" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 3.0,
                        girth: 0.72,
                        width: 0.68,
                        peak: 0.36,
                        snout: 0.3,
                        back: rgb(0.32, 0.33, 0.35),
                        belly: rgb(0.88, 0.88, 0.86),
                        coat: Coat::Mottled(rgb(0.86, 0.86, 0.84)),
                        dorsal: (0.5, 0.0, 0.0),
                        flipper: 0.1,
                        fluke: 0.27,
                        beak: 0.0,
                        jaw: false,
                    },
                    1461,
                );
                // The tusk: the left canine, spiralling forward out of the upper lip.
                let path: Vec<Vec3> = (0..=10)
                    .map(|i| {
                        let u = i as f32 / 10.0;
                        Vec3::new(0.06 - 0.02 * u, 0.02 + 0.06 * u, 1.45 + 1.5 * u)
                    })
                    .collect();
                mb.tube(
                    &path,
                    |u| 0.05 * (1.0 - 0.8 * u),
                    6,
                    true,
                    |u, a| {
                        let groove = ((u * 40.0 + a) * 1.0).sin() > 0.3;
                        Paint::new(if groove {
                            rgb(0.8, 0.75, 0.62)
                        } else {
                            rgb(0.95, 0.92, 0.82)
                        })
                    },
                    |_| 0.0,
                );
            }),
            fluke(0.08, 1.8, 3.0, 0.08),
            CRUISE,
        )
        .shiny(0.35)
        .crowd(4),
        "walrus" => Recipe::new(
            build(|mb| {
                pinniped(
                    mb,
                    &Pinniped {
                        len: 2.6,
                        girth: 1.05,
                        back: rgb(0.62, 0.44, 0.36),
                        belly: rgb(0.72, 0.52, 0.44),
                        trunk: false,
                        ears: false,
                        flipper: 0.2,
                    },
                    1471,
                );
                // Whisker pad and tusks.
                let nose = 1.3;
                mb.blob(
                    Vec3::new(0.0, -0.08, nose - 0.04),
                    Vec3::new(0.26, 0.17, 0.14),
                    8,
                    4,
                    Paint::new(rgb(0.7, 0.55, 0.47)),
                );
                let mut rng = Rng(1472);
                for side in [-1.0f32, 1.0] {
                    mb.spike(
                        Vec3::new(side * 0.1, -0.2, nose),
                        Vec3::new(side * 0.13, -0.78, nose - 0.08),
                        0.045,
                        6,
                        Paint::new(rgb(0.95, 0.92, 0.82)),
                        0.0,
                    );
                    for _ in 0..6 {
                        let y = rng.r(-0.18, -0.02);
                        let x = side * rng.r(0.08, 0.24);
                        mb.spike(
                            Vec3::new(x, y, nose + 0.08),
                            Vec3::new(x * 1.3, y - 0.04, nose + 0.16),
                            0.008,
                            3,
                            Paint::new(rgb(0.9, 0.85, 0.7)),
                            0.0,
                        );
                    }
                }
            }),
            swim(0.06, 1.6, 3.0, 0.2),
            SWIM_WIDE,
        )
        .shiny(0.45)
        .crowd(3),
        "bowhead_whale" => Recipe::new(
            build(|mb| {
                whale(
                    mb,
                    &Whale {
                        len: 6.8,
                        girth: 1.9,
                        width: 1.7,
                        peak: 0.42,
                        snout: 0.45,
                        back: rgb(0.06, 0.06, 0.07),
                        belly: rgb(0.1, 0.1, 0.11),
                        coat: Coat::Bowhead(rgb(0.93, 0.93, 0.9)),
                        // No dorsal fin at all.
                        dorsal: (0.5, 0.0, 0.0),
                        flipper: 0.12,
                        fluke: 0.36,
                        beak: 0.0,
                        jaw: false,
                    },
                    1481,
                )
            }),
            fluke(0.12, 0.8, 2.4, 0.05),
            CRUISE,
        )
        .shiny(0.45)
        .crowd(2),
        "polar_bear" => Recipe::new(
            build(|mb| polar_bear(mb, 1491)),
            swim(0.04, 1.4, 2.0, 0.5),
            Habit::Surface,
        )
        .crowd(2),
        "greenland_shark" => Recipe::new(
            build(|mb| {
                fish(
                    mb,
                    &Fish {
                        len: 3.8,
                        height: 0.7,
                        width: 0.68,
                        peak: 0.4,
                        snout: 0.25,
                        peduncle: 0.16,
                        tail: Tail::Shark(0.65),
                        dorsal: vec![(0.42, 0.5, 0.2, 0.3), (0.62, 0.7, 0.2, 0.3)],
                        anal: vec![],
                        pectoral: 0.2,
                        back: rgb(0.33, 0.3, 0.28),
                        belly: rgb(0.43, 0.4, 0.38),
                        fin: rgb(0.3, 0.28, 0.26),
                        pattern: Pattern::Spots(rgb(0.24, 0.22, 0.2), 0.2),
                        eye: 0.05,
                        ..default()
                    },
                    1501,
                );
                // A pale copepod hanging off each eye, as on many real Greenland sharks.
                for side in [-1.0f32, 1.0] {
                    mb.tube(
                        &[
                            Vec3::new(side * 0.17, 0.08, 1.55),
                            Vec3::new(side * 0.22, 0.03, 1.45),
                            Vec3::new(side * 0.24, -0.03, 1.36),
                        ],
                        |u| 0.018 * (1.0 - 0.5 * u),
                        4,
                        true,
                        |_, _| Paint::new(rgb(0.95, 0.9, 0.7)),
                        |_| 0.1,
                    );
                }
            }),
            swim(0.05, 0.6, 3.0, 0.05),
            SWIM_SLOW,
        )
        .crowd(2),
        _ => return None,
    };
    Some(r)
}

/// A swarm of copepods: teardrop bodies, long antennae and a red eye spot.
fn copepod_swarm(mb: &mut Mb, n: usize, body: Vec3, seed: u32) {
    school(mb, n, Vec3::new(0.5, 0.35, 0.5), seed, |mb, s| {
        let mut rng = Rng(s);
        let c = jitter(body, &mut rng, 0.1);
        mb.with(
            Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            |mb| {
                mb.lathe(
                    &[
                        (-0.07, 0.0),
                        (-0.05, 0.03),
                        (0.0, 0.042),
                        (0.035, 0.03),
                        (0.06, 0.0),
                    ],
                    5,
                    false,
                    |_, _| Paint::new(c),
                    |_| 0.5,
                )
            },
        );
        // The oil sac that carries them through the winter.
        mb.blob(
            Vec3::new(0.0, 0.012, 0.0),
            Vec3::new(0.018, 0.016, 0.04),
            4,
            2,
            Paint::new(rgb(1.0, 0.75, 0.25)),
        );
        for side in [-1.0f32, 1.0] {
            mb.tube(
                &[
                    Vec3::new(0.0, 0.0, 0.05),
                    Vec3::new(side * 0.07, 0.02, 0.06),
                    Vec3::new(side * 0.16, 0.0, 0.0),
                ],
                |_| 0.004,
                3,
                false,
                |_, _| Paint::new(c * 0.9),
                |_| 0.5,
            );
        }
    })
}

/// Vampire squid: a dark red cape of webbed arms, big blue eyes and two ear-like fins.
fn vampire_squid(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let skin = rgb(0.38, 0.06, 0.08);
    let web = rgb(0.18, 0.03, 0.05);
    // Mantle, pointing up.
    mb.blob_painted(
        Vec3::new(0.0, 0.3, 0.0),
        Vec3::new(0.17, 0.26, 0.17),
        9,
        6,
        |u, _| Paint::new(jitter(skin.lerp(skin * 1.3, u), &mut rng, 0.05)),
        0.0,
    );
    for side in [-1.0f32, 1.0] {
        // Fins like ears.
        mb.fan(
            &[
                Vec3::new(side * 0.12, 0.42, 0.0),
                Vec3::new(side * 0.32, 0.5, -0.04),
                Vec3::new(side * 0.3, 0.38, 0.03),
                Vec3::new(side * 0.13, 0.32, 0.0),
            ],
            |_| Paint::new(skin * 1.1),
            |_| 0.4,
        );
        // Big blue eyes.
        mb.blob(
            Vec3::new(side * 0.12, 0.12, 0.08),
            Vec3::splat(0.055),
            6,
            4,
            Paint::new(rgb(0.25, 0.55, 0.95)),
        );
    }
    // Light organs on the fin bases and arm tips glow blue.
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.15, 0.36, 0.0),
            Vec3::splat(0.03),
            4,
            2,
            Paint::glowing(rgb(0.5, 0.85, 1.0), 1.0),
        );
    }
    // The cape: eight arms joined by a web, spread like an umbrella.
    let arms = 8;
    let mut tips = Vec::new();
    for i in 0..arms {
        let a = i as f32 / arms as f32 * TAU;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let path: Vec<Vec3> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                dir * (0.08 + t * 0.48) + Vec3::Y * (0.08 - t * 0.3 + 0.1 * (t * 3.0).sin())
            })
            .collect();
        tips.push(*path.last().unwrap());
        mb.tube(
            &path,
            |u| 0.035 * (1.0 - 0.7 * u),
            4,
            false,
            |_, _| Paint::new(web),
            |u| u,
        );
        mb.blob(
            *path.last().unwrap(),
            Vec3::splat(0.02),
            4,
            2,
            Paint::glowing(rgb(0.5, 0.85, 1.0), 1.0),
        );
    }
    for i in 0..arms {
        let (a, b) = (tips[i], tips[(i + 1) % arms]);
        mb.fan(
            &[Vec3::new(0.0, 0.08, 0.0), a * 0.92, (a + b) * 0.4, b * 0.92],
            |_| Paint::new(web).alpha(0.9),
            |_| 0.8,
        );
    }
    // One of the two long sticky filaments it fishes with.
    let path: Vec<Vec3> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            Vec3::new(
                0.05 + t * 0.9,
                -0.05 - t * 0.5 + (t * 6.0).sin() * 0.05,
                0.1,
            )
        })
        .collect();
    mb.tube(
        &path,
        |_| 0.006,
        3,
        false,
        |_, _| Paint::new(rgb(0.9, 0.85, 0.85)),
        |u| u,
    );
}

/// A female deep-sea anglerfish: a round black body, a huge toothy jaw and a glowing lure.
fn anglerfish(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    fish(
        mb,
        &Fish {
            len: 0.9,
            height: 0.62,
            width: 0.5,
            peak: 0.38,
            snout: 0.75,
            peduncle: 0.18,
            tail: Tail::Round(0.7),
            dorsal: vec![(0.66, 0.78, 0.2, 0.2)],
            anal: vec![(0.66, 0.78, 0.2, 0.2)],
            pectoral: 0.12,
            back: rgb(0.08, 0.07, 0.08),
            belly: rgb(0.12, 0.1, 0.11),
            fin: rgb(0.1, 0.09, 0.1),
            eye: 0.05,
            ..default()
        },
        seed,
    );
    // Lower jaw, jutting up and forward, lined with needle teeth.
    let jz = 0.45;
    mb.blob(
        Vec3::new(0.0, -0.12, jz),
        Vec3::new(0.24, 0.1, 0.14),
        8,
        3,
        Paint::new(rgb(0.1, 0.09, 0.1)),
    );
    for i in 0..14 {
        let a = i as f32 / 13.0 * PI;
        let base = Vec3::new(a.cos() * 0.2, rng.r(-0.06, -0.02), jz + a.sin() * 0.1);
        let up = if i % 2 == 0 { 0.13 } else { -0.13 };
        mb.spike(
            base + Vec3::Y * (if up > 0.0 { 0.0 } else { 0.14 }),
            base + Vec3::new(0.0, up + 0.07, 0.02),
            0.012,
            3,
            Paint::new(rgb(0.92, 0.9, 0.85)),
            0.0,
        );
    }
    // The fishing rod and its glowing bait.
    let rod = [
        Vec3::new(0.0, 0.28, 0.25),
        Vec3::new(0.0, 0.48, 0.32),
        Vec3::new(0.0, 0.5, 0.52),
        Vec3::new(0.0, 0.4, 0.64),
    ];
    mb.tube(
        &rod,
        |u| 0.014 * (1.0 - 0.4 * u),
        4,
        false,
        |_, _| Paint::new(rgb(0.12, 0.1, 0.1)),
        |_| 0.0,
    );
    mb.blob(
        rod[3] + Vec3::new(0.0, -0.04, 0.0),
        Vec3::splat(0.045),
        6,
        4,
        Paint::glowing(rgb(0.7, 1.0, 1.0), 1.0),
    );
}

/// Stoplight loosejaw: a long black dragonfish with a red light under the eye and a jaw with no
/// floor.
fn loosejaw(mb: &mut Mb, seed: u32) {
    fish(
        mb,
        &Fish {
            len: 1.0,
            height: 0.14,
            width: 0.1,
            peak: 0.22,
            snout: 0.6,
            peduncle: 0.25,
            tail: Tail::Fork(0.6),
            dorsal: vec![(0.78, 0.9, 0.6, 0.2)],
            anal: vec![(0.76, 0.9, 0.6, 0.2)],
            pectoral: 0.05,
            back: rgb(0.05, 0.04, 0.05),
            belly: rgb(0.08, 0.06, 0.08),
            fin: rgb(0.1, 0.08, 0.1),
            eye: 0.25,
            photophores: 4,
            ..default()
        },
        seed,
    );
    // Long open jaws.
    for (y, dy) in [(0.02f32, 0.08f32), (-0.03, -0.1)] {
        mb.tube(
            &[Vec3::new(0.0, y, 0.42), Vec3::new(0.0, y + dy, 0.66)],
            |u| 0.018 * (1.0 - 0.5 * u),
            4,
            true,
            |_, _| Paint::new(rgb(0.08, 0.06, 0.08)),
            |_| 0.0,
        );
    }
    // The red searchlight under the eye, and a smaller green-blue one behind it.
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.045, -0.02, 0.42),
            Vec3::new(0.012, 0.022, 0.03),
            5,
            3,
            Paint::glowing(rgb(1.0, 0.15, 0.1), 1.0),
        );
        mb.blob(
            Vec3::new(side * 0.045, 0.01, 0.38),
            Vec3::splat(0.012),
            4,
            2,
            Paint::glowing(rgb(0.4, 1.0, 0.9), 0.8),
        );
    }
}

/// A polar bear swimming at the surface: a long cream body, head up, paddling with the forepaws.
fn polar_bear(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let fur = rgb(0.93, 0.91, 0.84);
    let rings: Vec<_> = (0..=10)
        .map(|i| {
            let t = i as f32 / 10.0;
            let r = 0.3 * (1.0 - (2.0 * t - 0.9).powi(2) * 0.55).max(0.25);
            (
                Vec3::new(0.0, 0.0, 0.8 - t * 1.6),
                Vec3::X * r * 0.95,
                Vec3::Y * r,
            )
        })
        .collect();
    mb.rings(
        &rings,
        10,
        true,
        |_, _| Paint::new(jitter(fur, &mut rng, 0.04)),
        |u| u,
    );
    // Neck and head, held up out of the water.
    mb.tube(
        &[
            Vec3::new(0.0, 0.02, 0.7),
            Vec3::new(0.0, 0.12, 0.92),
            Vec3::new(0.0, 0.2, 1.05),
        ],
        |u| 0.2 - 0.06 * u,
        8,
        false,
        |_, _| Paint::new(fur),
        |_| 0.0,
    );
    mb.blob(
        Vec3::new(0.0, 0.22, 1.12),
        Vec3::new(0.15, 0.14, 0.2),
        8,
        5,
        Paint::new(fur),
    );
    mb.blob(
        Vec3::new(0.0, 0.2, 1.3),
        Vec3::new(0.08, 0.07, 0.08),
        6,
        3,
        Paint::new(fur * 0.97),
    );
    mb.blob(
        Vec3::new(0.0, 0.23, 1.37),
        Vec3::new(0.04, 0.03, 0.025),
        4,
        2,
        Paint::new(rgb(0.05, 0.05, 0.05)),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.08, 0.3, 1.2),
            Vec3::splat(0.022),
            4,
            3,
            Paint::new(rgb(0.04, 0.04, 0.04)),
        );
        mb.blob(
            Vec3::new(side * 0.11, 0.35, 1.05),
            Vec3::new(0.04, 0.04, 0.025),
            5,
            3,
            Paint::new(fur * 0.95),
        );
        // Big paddling forepaws and trailing hind legs.
        mb.tube(
            &[
                Vec3::new(side * 0.2, -0.08, 0.55),
                Vec3::new(side * 0.32, -0.25, 0.65),
                Vec3::new(side * 0.36, -0.36, 0.5),
            ],
            |u| 0.09 * (1.0 - 0.2 * u),
            6,
            true,
            |_, _| Paint::new(fur * 0.96),
            |u| 0.3 + 0.2 * u,
        );
        mb.tube(
            &[
                Vec3::new(side * 0.16, -0.08, -0.6),
                Vec3::new(side * 0.24, -0.16, -0.85),
                Vec3::new(side * 0.25, -0.18, -1.05),
            ],
            |u| 0.09 * (1.0 - 0.25 * u),
            6,
            true,
            |_, _| Paint::new(fur * 0.94),
            |u| 0.8 + 0.2 * u,
        );
    }
}

fn octopus(mb: &mut Mb, skin: Vec3, under: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    // Mantle, lifted and tipped back.
    mb.blob_painted(
        Vec3::new(0.0, 0.32, -0.12),
        Vec3::new(0.2, 0.22, 0.26),
        9,
        6,
        |u, _| Paint::new(jitter(under.lerp(skin, u), &mut rng, 0.05)),
        0.0,
    );
    mb.blob(
        Vec3::new(0.0, 0.2, 0.05),
        Vec3::new(0.16, 0.13, 0.15),
        8,
        4,
        Paint::new(skin),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.12, 0.27, 0.1),
            Vec3::splat(0.045),
            6,
            4,
            Paint::new(rgb(0.15, 0.12, 0.15)),
        );
    }
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.2;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let curl = rng.r(-1.0, 1.0);
        let path: Vec<Vec3> = (0..=7)
            .map(|k| {
                let t = k as f32 / 7.0;
                let bend = Quat::from_rotation_y(curl * t * t * 2.0);
                bend * dir * (0.1 + t * 0.6)
                    + Vec3::Y * (0.14 * (1.0 - t) + 0.03 + 0.06 * (t * 9.0).sin().max(0.0) * t)
            })
            .collect();
        mb.tube(
            &path,
            |u| 0.06 * (1.0 - 0.85 * u),
            5,
            false,
            |_, ang| Paint::new(if ang.cos() < -0.2 { under } else { skin }),
            |u| u,
        );
    }
}

fn squid(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let red = rgb(0.78, 0.22, 0.2);
    let pale = rgb(0.92, 0.6, 0.5);
    // Mantle points +Z (squid jet backward, mantle first).
    let rings: Vec<_> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let r = 0.2
                * if t < 0.2 {
                    (t / 0.2).sqrt()
                } else {
                    1.0 - (t - 0.2) * 0.2
                };
            (Vec3::new(0.0, 0.0, 0.9 - t * 1.1), Vec3::X * r, Vec3::Y * r)
        })
        .collect();
    mb.rings(
        &rings,
        8,
        true,
        |u, a| {
            Paint::new(jitter(
                pale.lerp(red, (0.6 + 0.4 * a.cos()) * (1.0 - u * 0.3)),
                &mut rng,
                0.08,
            ))
        },
        |u| u * 0.6,
    );
    // Fins at the mantle tip.
    for side in [-1.0f32, 1.0] {
        mb.fan(
            &[
                Vec3::new(0.0, 0.0, 0.88),
                Vec3::new(side * 0.35, 0.0, 0.62),
                Vec3::new(side * 0.12, 0.0, 0.5),
                Vec3::new(0.0, 0.0, 0.55),
            ],
            |_| Paint::new(red * 0.9),
            |_| 0.2,
        );
    }
    // Head with eyes.
    mb.blob(
        Vec3::new(0.0, 0.0, -0.25),
        Vec3::new(0.16, 0.15, 0.16),
        8,
        4,
        Paint::new(red),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.13, 0.03, -0.25),
            Vec3::splat(0.06),
            6,
            4,
            Paint::new(rgb(0.95, 0.9, 0.5)),
        );
        mb.blob(
            Vec3::new(side * 0.17, 0.03, -0.25),
            Vec3::splat(0.035),
            5,
            3,
            Paint::new(rgb(0.05, 0.05, 0.05)),
        );
    }
    // Arms trail behind the head.
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let long = i == 2 || i == 7;
        let l = if long { 1.0 } else { 0.6 };
        let root = Vec3::new(a.cos() * 0.08, a.sin() * 0.08, -0.35);
        let path: Vec<Vec3> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                root + Vec3::new(a.cos() * 0.08 * t, a.sin() * 0.08 * t, -l * t)
            })
            .collect();
        mb.tube(
            &path,
            |u| 0.03 * (1.0 - 0.7 * u),
            4,
            false,
            |_, _| Paint::new(red * 0.95),
            |u| 0.6 + 0.6 * u,
        );
    }
}

fn turtle(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let dark = rgb(0.14, 0.15, 0.18);
    let ridge = rgb(0.35, 0.37, 0.4);
    // Shell: long teardrop with ridges.
    let rings: Vec<_> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let s = (1.0 - (2.0 * t - 0.7).powi(2) / 1.69).max(0.05).sqrt();
            let w = 0.55 * s * (1.0 - t * 0.4);
            (
                Vec3::new(0.0, 0.0, 0.7 - t * 1.6),
                Vec3::X * w,
                Vec3::Y * 0.28 * s,
            )
        })
        .collect();
    mb.rings(
        &rings,
        14,
        true,
        |_, a| {
            let r = (a * 7.0 / TAU * 2.0).fract() < 0.18 && a.cos() > -0.2;
            let spot = rng.f() < 0.08;
            Paint::new(if a.cos() < -0.5 {
                rgb(0.75, 0.72, 0.7)
            } else if r {
                ridge
            } else if spot {
                rgb(0.8, 0.8, 0.82)
            } else {
                dark
            })
        },
        |_| 0.0,
    );
    // Head.
    mb.blob(
        Vec3::new(0.0, 0.05, 0.88),
        Vec3::new(0.15, 0.14, 0.2),
        8,
        4,
        Paint::new(dark),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.1, 0.09, 0.98),
            Vec3::splat(0.03),
            5,
            3,
            Paint::new(rgb(0.02, 0.02, 0.02)),
        );
        // Front flippers: long wings.
        let root = Vec3::new(side * 0.4, -0.02, 0.45);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * 0.4, 0.0, 0.15),
                root + Vec3::new(side * 1.05, -0.05, -0.25),
                root + Vec3::new(side * 0.6, 0.0, -0.2),
                root + Vec3::new(0.0, 0.0, -0.18),
            ],
            |k| Paint::new(if k == 2 { ridge } else { dark }),
            |p| ((p.x.abs() - 0.35) / 1.0).clamp(0.0, 1.0),
        );
        // Rear flippers.
        let root = Vec3::new(side * 0.25, -0.03, -0.75);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * 0.25, 0.0, -0.05),
                root + Vec3::new(side * 0.15, 0.0, -0.3),
            ],
            |_| Paint::new(dark),
            |p| ((p.x.abs() - 0.2) / 1.5).clamp(0.0, 0.3),
        );
    }
}

fn kelp(mb: &mut Mb, seed: u32, stipes: usize) {
    let mut rng = Rng(seed);
    let h = 3.2;
    mb.blob(
        Vec3::Y * 0.05,
        Vec3::new(0.25, 0.12, 0.25),
        7,
        3,
        Paint::new(rgb(0.35, 0.28, 0.12)),
    );
    for s in 0..stipes {
        let base = Vec3::new(rng.r(-0.15, 0.15), 0.0, rng.r(-0.15, 0.15));
        let hh = h * rng.r(0.8, 1.0);
        let lean = Vec3::new(rng.r(-0.3, 0.3), 0.0, rng.r(-0.3, 0.3));
        let at = |t: f32| {
            base + Vec3::Y * hh * t
                + lean * t * t
                + Vec3::new((t * 7.0 + s as f32).sin() * 0.05, 0.0, 0.0)
        };
        let path: Vec<Vec3> = (0..=8).map(|i| at(i as f32 / 8.0)).collect();
        mb.tube(
            &path,
            |_| 0.025,
            4,
            false,
            |_, _| Paint::new(rgb(0.38, 0.3, 0.1)),
            |u| u * hh / h,
        );
        // Blades with gas bladders, alternating sides.
        let n = 12;
        for i in 0..n {
            let t = 0.12 + 0.85 * i as f32 / n as f32;
            let p = at(t);
            let ang = i as f32 * 2.4 + rng.r(-0.3, 0.3);
            let out = Vec3::new(ang.cos(), 0.0, ang.sin());
            let len = rng.r(0.45, 0.7) * (1.0 - 0.3 * t);
            let w = 0.08;
            let side = out.cross(Vec3::Y).normalize() * w;
            let bladder = p + out * 0.06;
            mb.blob(
                bladder,
                Vec3::splat(0.035),
                4,
                2,
                Paint::new(rgb(0.6, 0.5, 0.15)),
            );
            let blade: Vec<Vec3> = (0..=4)
                .map(|k| {
                    let u = k as f32 / 4.0;
                    bladder + out * len * u + Vec3::Y * (len * 0.5 * u + 0.05 * (u * 9.0).sin())
                })
                .collect();
            let a: Vec<Vec3> = blade
                .iter()
                .enumerate()
                .map(|(k, &q)| q + side * (k as f32 / 4.0 * PI).sin().max(0.3))
                .collect();
            let b: Vec<Vec3> = blade
                .iter()
                .enumerate()
                .map(|(k, &q)| q - side * (k as f32 / 4.0 * PI).sin().max(0.3))
                .collect();
            let c1 = jitter(rgb(0.45, 0.36, 0.1), &mut rng, 0.12);
            let c2 = jitter(rgb(0.58, 0.48, 0.14), &mut rng, 0.12);
            let bt = (t * hh) / h;
            mb.ribbon(
                &a,
                &b,
                |u, v| {
                    Paint::new(if v < 0.5 {
                        c1.lerp(c2, u)
                    } else {
                        c2.lerp(c1, u)
                    })
                },
                |u| bt + 0.08 * u,
            );
        }
    }
}

fn lettuce(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    for i in 0..7 {
        let ang = i as f32 / 7.0 * TAU + rng.r(-0.3, 0.3);
        let out = Vec3::new(ang.cos(), 0.0, ang.sin());
        let side = out.cross(Vec3::Y).normalize();
        let len = rng.r(0.35, 0.6);
        let n = 5;
        let spine: Vec<Vec3> = (0..=n)
            .map(|k| {
                let u = k as f32 / n as f32;
                out * len * u * 0.6 + Vec3::Y * (len * u * 0.9)
            })
            .collect();
        let w = |u: f32| (u * PI).sin().max(0.15) * 0.18;
        let a: Vec<Vec3> = spine
            .iter()
            .enumerate()
            .map(|(k, &p)| {
                let u = k as f32 / n as f32;
                p + side * w(u) + out * 0.05 * (u * 13.0).sin()
            })
            .collect();
        let b: Vec<Vec3> = spine
            .iter()
            .enumerate()
            .map(|(k, &p)| {
                let u = k as f32 / n as f32;
                p - side * w(u) + out * 0.05 * (u * 11.0 + 1.0).sin()
            })
            .collect();
        let c = jitter(rgb(0.35, 0.8, 0.3), &mut rng, 0.12);
        mb.ribbon(&a, &b, |u, _| Paint::new(c * (0.75 + 0.3 * u)), |u| u);
    }
}

fn urchin(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let body = rgb(0.38, 0.12, 0.42);
    let r = 0.14;
    mb.blob(
        Vec3::Y * r * 0.8,
        Vec3::new(r, r * 0.8, r),
        8,
        5,
        Paint::new(body),
    );
    let n = 36;
    for i in 0..n {
        // Fibonacci sphere, upper part mostly.
        let y = 1.0 - (i as f32 + 0.5) / n as f32 * 1.4;
        let rr = (1.0 - y * y).max(0.0).sqrt();
        let a = i as f32 * 2.39996;
        let d = Vec3::new(a.cos() * rr, y, a.sin() * rr);
        let p = Vec3::Y * r * 0.8 + d * r * 0.9;
        let c = jitter(rgb(0.48, 0.18, 0.55), &mut rng, 0.15);
        mb.spike(p, p + d * rng.r(0.16, 0.24), 0.022, 3, Paint::new(c), 0.0);
    }
}

fn abalone(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    // Mantle fringe.
    mb.with(Transform::from_scale(Vec3::new(1.0, 1.0, 1.35)), |mb| {
        mb.lathe(
            &[(0.0, 0.26), (0.03, 0.27), (0.04, 0.2)],
            12,
            false,
            |_, _| Paint::new(rgb(0.15, 0.25, 0.15)),
            |_| 0.0,
        );
        // Shell: low, off-center dome.
        mb.with(Transform::from_xyz(0.0, 0.03, -0.03), |mb| {
            mb.lathe(
                &[
                    (0.0, 0.25),
                    (0.05, 0.23),
                    (0.1, 0.16),
                    (0.13, 0.08),
                    (0.14, 0.0),
                ],
                12,
                false,
                |u, a| {
                    let hole =
                        u < 0.3 && ((a + 0.6).rem_euclid(TAU) < 1.6) && ((a * 10.0).fract() < 0.35);
                    let c = if hole {
                        rgb(0.12, 0.1, 0.1)
                    } else {
                        jitter(
                            rgb(0.62, 0.3, 0.24).lerp(rgb(0.45, 0.4, 0.3), u),
                            &mut rng,
                            0.12,
                        )
                    };
                    Paint::new(c)
                },
                |_| 0.0,
            )
        });
    });
}

fn otter(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    let fur = rgb(0.36, 0.25, 0.16);
    let face = rgb(0.75, 0.68, 0.55);
    // Floating on its back: belly up, head +Z.
    let rings: Vec<_> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let r = 0.17 * (1.0 - (2.0 * t - 0.8).powi(2) * 0.5).max(0.2);
            (
                Vec3::new(0.0, 0.0, 0.5 - t * 1.0),
                Vec3::X * r,
                Vec3::Y * r * 0.85,
            )
        })
        .collect();
    mb.rings(
        &rings,
        8,
        true,
        |_, a| {
            Paint::new(jitter(
                if a.cos() > 0.3 { fur * 1.15 } else { fur },
                &mut rng,
                0.08,
            ))
        },
        |u| u,
    );
    // Head.
    mb.blob(
        Vec3::new(0.0, 0.05, 0.62),
        Vec3::new(0.13, 0.12, 0.13),
        8,
        5,
        Paint::new(face),
    );
    mb.blob(
        Vec3::new(0.0, 0.08, 0.73),
        Vec3::new(0.05, 0.04, 0.04),
        5,
        3,
        Paint::new(rgb(0.1, 0.08, 0.08)),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * 0.06, 0.15, 0.66),
            Vec3::splat(0.022),
            4,
            3,
            Paint::new(rgb(0.05, 0.05, 0.05)),
        );
        mb.blob(
            Vec3::new(side * 0.1, 0.12, 0.56),
            Vec3::splat(0.03),
            4,
            3,
            Paint::new(fur),
        );
        // Paws on the chest.
        mb.blob(
            Vec3::new(side * 0.06, 0.16, 0.32),
            Vec3::new(0.04, 0.03, 0.05),
            5,
            3,
            Paint::new(fur * 0.8),
        );
        // Hind feet up.
        mb.fan(
            &[
                Vec3::new(side * 0.08, 0.05, -0.45),
                Vec3::new(side * 0.16, 0.12, -0.6),
                Vec3::new(side * 0.06, 0.14, -0.62),
            ],
            |_| Paint::new(fur * 0.7),
            |_| 1.0,
        );
    }
    // Tail.
    mb.fan(
        &[
            Vec3::new(-0.05, 0.0, -0.48),
            Vec3::new(0.05, 0.0, -0.48),
            Vec3::new(0.04, 0.03, -0.8),
            Vec3::new(-0.04, 0.03, -0.8),
        ],
        |_| Paint::new(fur * 0.85),
        |_| 1.1,
    );
}

fn seal(mb: &mut Mb, seed: u32) {
    fish(
        mb,
        &Fish {
            len: 2.0,
            height: 0.5,
            width: 0.5,
            peak: 0.4,
            snout: 0.35,
            peduncle: 0.15,
            tail: Tail::Fork(0.0),
            dorsal: vec![],
            anal: vec![],
            pectoral: 0.0,
            back: rgb(0.45, 0.45, 0.42),
            belly: rgb(0.75, 0.74, 0.7),
            fin: rgb(0.35, 0.35, 0.33),
            pattern: Pattern::Spots(rgb(0.2, 0.2, 0.2), 0.25),
            eye: 0.12,
            ..default()
        },
        seed,
    );
    let dark = rgb(0.3, 0.3, 0.28);
    // Snout and whiskers.
    mb.blob(
        Vec3::new(0.0, -0.02, 1.0),
        Vec3::new(0.09, 0.07, 0.07),
        6,
        3,
        Paint::new(rgb(0.5, 0.5, 0.47)),
    );
    mb.blob(
        Vec3::new(0.0, 0.0, 1.06),
        Vec3::new(0.03, 0.025, 0.02),
        4,
        2,
        Paint::new(rgb(0.05, 0.05, 0.05)),
    );
    for side in [-1.0f32, 1.0] {
        // Fore flippers.
        let root = Vec3::new(side * 0.2, -0.12, 0.45);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * 0.22, -0.1, -0.12),
                root + Vec3::new(side * 0.12, -0.12, -0.28),
                root + Vec3::new(0.0, -0.02, -0.15),
            ],
            |_| Paint::new(dark),
            |_| 0.3,
        );
        // Hind flippers, paired like a tail.
        let root = Vec3::new(side * 0.04, 0.0, -0.98);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * 0.22, 0.0, -0.32),
                root + Vec3::new(side * 0.05, 0.0, -0.38),
            ],
            |_| Paint::new(dark),
            |_| 1.25,
        );
    }
}

fn branch(
    mb: &mut Mb,
    from: Vec3,
    dir: Vec3,
    len: f32,
    r: f32,
    depth: u32,
    c: Vec3,
    tip: Vec3,
    rng: &mut Rng,
) {
    let to = from + dir * len;
    mb.tube(
        &[
            from,
            (from + to) * 0.5 + Vec3::new(rng.r(-0.03, 0.03), 0.0, rng.r(-0.03, 0.03)),
            to,
        ],
        |u| r * (1.0 - 0.35 * u),
        5,
        depth == 0,
        |u, _| Paint::new(c.lerp(tip, if depth == 0 { u } else { 0.0 })),
        |_| 0.0,
    );
    if depth == 0 {
        return;
    }
    let kids = 2 + (rng.f() * 1.5) as u32;
    for _ in 0..kids {
        let d = (dir + Vec3::new(rng.r(-0.8, 0.8), rng.r(0.1, 0.5), rng.r(-0.8, 0.8))).normalize();
        branch(
            mb,
            to,
            d,
            len * rng.r(0.6, 0.85),
            r * 0.72,
            depth - 1,
            c,
            tip,
            rng,
        );
    }
}

fn coral_head(mb: &mut Mb, seed: u32, kind: u32) {
    let mut rng = Rng(seed);
    let palettes = [
        (rgb(0.95, 0.5, 0.45), rgb(1.0, 0.8, 0.7)),
        (rgb(0.6, 0.35, 0.7), rgb(0.85, 0.7, 0.95)),
        (rgb(0.9, 0.7, 0.3), rgb(0.95, 0.9, 0.6)),
        (rgb(0.3, 0.65, 0.6), rgb(0.6, 0.9, 0.85)),
    ];
    let (c, tip) = palettes[(seed as usize + kind as usize) % palettes.len()];
    match kind {
        0 => {
            // Staghorn thicket.
            for _ in 0..4 {
                let p = Vec3::new(rng.r(-0.3, 0.3), 0.0, rng.r(-0.3, 0.3));
                let d = (Vec3::Y + Vec3::new(rng.r(-0.4, 0.4), 0.0, rng.r(-0.4, 0.4))).normalize();
                branch(mb, p, d, rng.r(0.25, 0.35), 0.06, 2, c, tip, &mut rng);
            }
        }
        1 => {
            // Brain coral dome with grooves.
            mb.blob_painted(
                Vec3::ZERO,
                Vec3::new(0.5, 0.42, 0.45),
                14,
                7,
                |u, a| {
                    let groove =
                        ((a * 6.0 + u * 14.0).sin() * (u * 9.0 - a * 2.0).cos()).abs() < 0.25;
                    Paint::new(if groove {
                        c * 0.7
                    } else {
                        jitter(tip.lerp(c, 0.4), &mut rng, 0.05)
                    })
                },
                0.0,
            );
            // A small branching friend.
            let (c2, t2) = palettes[(seed as usize + 3) % palettes.len()];
            branch(
                mb,
                Vec3::new(0.45, 0.0, 0.25),
                Vec3::Y,
                0.18,
                0.04,
                2,
                c2,
                t2,
                &mut rng,
            );
        }
        _ => {
            // Table coral on a stalk, with a little brain coral at its foot.
            mb.tube(
                &[Vec3::ZERO, Vec3::Y * 0.3],
                |_| 0.07,
                6,
                false,
                |_, _| Paint::new(c * 0.8),
                |_| 0.0,
            );
            let plate: Vec<(f32, f32)> = vec![
                (0.28, 0.08),
                (0.33, 0.5),
                (0.36, 0.62),
                (0.38, 0.6),
                (0.37, 0.0),
            ];
            mb.lathe(
                &plate,
                14,
                false,
                |u, a| {
                    Paint::new(if (a * 14.0 / TAU).fract() < 0.5 {
                        c
                    } else {
                        tip.lerp(c, u)
                    })
                },
                |_| 0.0,
            );
            let (c2, t2) = palettes[(seed as usize + 1) % palettes.len()];
            mb.blob_painted(
                Vec3::new(0.35, 0.0, -0.2),
                Vec3::new(0.18, 0.15, 0.17),
                9,
                4,
                |u, a| {
                    Paint::new(if ((a * 5.0 + u * 10.0).sin()).abs() < 0.3 {
                        c2 * 0.7
                    } else {
                        t2
                    })
                },
                0.0,
            );
        }
    }
}

fn triton_shell(mb: &mut Mb, seed: u32) {
    let mut rng = Rng(seed);
    // A tube wound along a tightening spiral, lying on its side.
    let turns = 3.0;
    let n = 30;
    let path: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = t * turns * TAU;
            let r = 0.1 * (1.0 - t) + 0.01;
            Vec3::new(a.cos() * r, a.sin() * r, t * 1.0)
        })
        .collect();
    let mut k = 0;
    mb.with(
        Transform::from_xyz(0.0, 0.18, -0.3).with_rotation(Quat::from_rotation_y(PI)),
        |mb| {
            mb.tube(
                &path,
                |u| 0.2 * (1.0 - u).powf(1.1) + 0.012,
                8,
                true,
                |u, a| {
                    k += 1;
                    let check = ((u * 40.0) as i32 + (a * 2.0) as i32) % 2 == 0;
                    let c = if check {
                        rgb(0.55, 0.33, 0.2)
                    } else {
                        rgb(0.92, 0.85, 0.7)
                    };
                    Paint::new(jitter(c, &mut rng, 0.08))
                },
                |_| 0.0,
            );
            // Orange aperture lip.
            mb.blob(
                Vec3::new(0.2, 0.0, 0.0),
                Vec3::new(0.06, 0.15, 0.1),
                6,
                4,
                Paint::new(rgb(0.95, 0.55, 0.3)),
            );
        },
    );
}

fn smooth01(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A shark: a fish body plus five gill slits a side.
fn shark(mb: &mut Mb, f: &Fish, seed: u32) {
    fish(mb, f, seed);
    let gill = f.back.lerp(rgb(0.1, 0.1, 0.12), 0.3);
    for side in [-1.0f32, 1.0] {
        for k in 0..5 {
            let t = 0.22 + k as f32 * 0.022;
            let z = f.len * (0.5 - t);
            let x = side * f.width * 0.5 * 0.97;
            let h = f.height * 0.11;
            mb.fan(
                &[
                    Vec3::new(x, h, z),
                    Vec3::new(x * 1.005, -h, z - f.len * 0.005),
                    Vec3::new(x, h, z - f.len * 0.005),
                ],
                |_| Paint::new(gill),
                |_| t,
            );
        }
    }
}

/// How a whale or dolphin is painted.
#[derive(Clone, Copy)]
enum Coat {
    /// Dark back, pale belly.
    Plain,
    /// Sperm whale: wrinkled skin and a white mouth.
    Wrinkled,
    /// Pale head and the long white scars males give each other (beaked whales).
    Scarred(Vec3),
    /// Mottled back and pale throat pleats (rorquals).
    Baleen { mottle: Vec3, pleats: Vec3 },
    /// Tan-and-grey hourglass on the flank (common dolphin).
    Hourglass(Vec3),
    /// Black with a white belly, eye patch and grey saddle.
    Orca,
    /// Pale blotches scattered over a dark back (narwhal).
    Mottled(Vec3),
    /// All black, with a white chin and a pale band before the flukes (bowhead).
    Bowhead(Vec3),
}

struct Whale {
    len: f32,
    girth: f32,
    width: f32,
    /// Where the body is thickest, 0 snout .. 1 tail.
    peak: f32,
    /// Radius at the snout as a share of the thickest (high = blunt sperm-whale head).
    snout: f32,
    back: Vec3,
    belly: Vec3,
    coat: Coat,
    /// Dorsal fin: (position, height as a share of length, sweep back).
    dorsal: (f32, f32, f32),
    /// Flipper length as a share of body length.
    flipper: f32,
    /// Fluke span as a share of body length.
    fluke: f32,
    /// Beak length as a share of body length (dolphins).
    beak: f32,
    /// A narrow lower jaw slung under the head (sperm whale).
    jaw: bool,
}

impl Whale {
    fn shape(&self, t: f32) -> f32 {
        let s = if t < self.peak {
            let u = (self.peak - t) / self.peak;
            self.snout + (1.0 - self.snout) * (1.0 - u * u).max(0.0).sqrt()
        } else {
            let u = (t - self.peak) / (1.0 - self.peak);
            1.0 - 0.9 * u.powf(1.7)
        };
        s.max(0.04)
    }
    fn z(&self, t: f32) -> f32 {
        self.len * (0.5 - t)
    }
}

/// Whales and dolphins: a smooth spindle with horizontal flukes, facing +Z.
fn whale(mb: &mut Mb, w: &Whale, seed: u32) {
    let mut rng = Rng(seed);
    let nz = 16;
    let rings: Vec<_> = (0..=nz)
        .map(|i| {
            let t = i as f32 / nz as f32;
            let s = w.shape(t);
            (
                Vec3::new(0.0, 0.0, w.z(t)),
                Vec3::X * w.width * 0.5 * s,
                Vec3::Y * w.girth * 0.5 * s,
            )
        })
        .collect();
    mb.rings(
        &rings,
        12,
        true,
        |u, a| {
            let v = a.cos();
            let side = a.sin().abs();
            let mut c = w.belly.lerp(w.back, smooth01(-0.5, 0.4, v));
            match w.coat {
                Coat::Plain => {}
                Coat::Wrinkled => {
                    if (u * 70.0 + a * 2.0).sin() > 0.8 {
                        c *= 0.78;
                    }
                    if u < 0.32 && v < -0.8 {
                        c = rgb(0.85, 0.84, 0.8);
                    }
                }
                Coat::Scarred(scar) => {
                    if u < 0.16 {
                        c = c.lerp(scar, 0.65);
                    }
                    if v > -0.6 && rng.f() < 0.09 {
                        c = c.lerp(scar, 0.8);
                    }
                }
                Coat::Baleen { mottle, pleats } => {
                    if v < -0.35 && u < 0.5 {
                        c = if (a * 26.0).sin() > 0.2 {
                            pleats
                        } else {
                            w.belly
                        };
                    } else if v > -0.3 && rng.f() < 0.18 {
                        c = c.lerp(mottle, 0.7);
                    }
                }
                Coat::Hourglass(tan) => {
                    if side > 0.55 && v.abs() < 0.5 {
                        if (0.2..0.46).contains(&u) {
                            c = tan;
                        } else if (0.46..0.74).contains(&u) && v < 0.3 {
                            c = rgb(0.62, 0.63, 0.66);
                        }
                    }
                }
                Coat::Mottled(spot) => {
                    if v > -0.5 && rng.f() < 0.22 {
                        c = c.lerp(spot, 0.75);
                    }
                }
                Coat::Bowhead(white) => {
                    let chin = u < 0.16 && v < -0.2;
                    let band = (0.8..0.86).contains(&u) && rng.f() < 0.7;
                    if chin || band {
                        c = white;
                    }
                }
                Coat::Orca => {
                    c = w.back;
                    let belly = v < -0.4 && (0.05..0.62).contains(&u);
                    let flank = (0.52..0.74).contains(&u) && v < 0.15 && side > 0.55;
                    let patch = (0.1..0.23).contains(&u) && (0.1..0.62).contains(&v) && side > 0.5;
                    if belly || flank || patch {
                        c = w.belly;
                    }
                    if (0.43..0.56).contains(&u) && v > 0.78 {
                        c = rgb(0.55, 0.56, 0.58);
                    }
                }
            }
            Paint::new(jitter(c, &mut rng, 0.04))
        },
        |u| u,
    );
    let len = w.len;
    let skin = |p: Paint| p;
    let dark = Paint::new(w.back * 0.85);

    // Flukes, flat and horizontal.
    let z_end = w.z(1.0);
    let span = w.fluke * len;
    let fluke_body = |p: Vec3| 1.0 + (z_end - p.z).max(0.0) / len;
    for side in [-1.0f32, 1.0] {
        mb.fan(
            &[
                Vec3::new(0.0, 0.0, z_end + len * 0.03),
                Vec3::new(side * span * 0.08, 0.0, z_end),
                Vec3::new(side * span * 0.5, 0.0, z_end - span * 0.32),
                Vec3::new(side * span * 0.38, 0.0, z_end - span * 0.38),
                Vec3::new(side * span * 0.12, 0.0, z_end - span * 0.28),
                Vec3::new(0.0, 0.0, z_end - span * 0.2),
            ],
            |_| skin(dark),
            fluke_body,
        );
    }

    // Dorsal fin.
    let (dt, dh, sweep) = w.dorsal;
    if dh > 0.0 {
        let top = |t: f32| w.girth * 0.5 * w.shape(t) * 0.95;
        let base = len * 0.06;
        let h = dh * len;
        let z = w.z(dt);
        mb.fan(
            &[
                Vec3::new(0.0, top(dt) * 0.98, z + base),
                Vec3::new(0.0, top(dt) + h, z - sweep * h),
                Vec3::new(0.0, top(dt) + h * 0.85, z - sweep * h - h * 0.12),
                Vec3::new(0.0, top(dt + 0.05), z - base * 0.7),
            ],
            |_| dark,
            |_| dt,
        );
    }

    // Flippers.
    let ft = 0.24;
    let fl = w.flipper * len;
    let fr = w.width * 0.5 * w.shape(ft) * 0.85;
    let fy = -w.girth * 0.25 * w.shape(ft);
    let flipper_paint = match w.coat {
        Coat::Baleen { .. } if w.flipper > 0.2 => Paint::new(w.belly.lerp(w.back, 0.35)),
        _ => dark,
    };
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(side * fr, fy, w.z(ft));
        mb.fan(
            &[
                root + Vec3::new(0.0, 0.0, fl * 0.1),
                root + Vec3::new(side * fl * 0.6, -fl * 0.28, -fl * 0.25),
                root + Vec3::new(side * fl * 0.8, -fl * 0.36, -fl * 0.45),
                root + Vec3::new(side * fl * 0.35, -fl * 0.15, -fl * 0.3),
                root + Vec3::new(0.0, 0.0, -fl * 0.2),
            ],
            |_| flipper_paint,
            |_| ft,
        );
    }

    // Beak.
    let z0 = w.z(0.0);
    let r0 = w.width * 0.5 * w.snout;
    if w.beak > 0.0 {
        mb.tube(
            &[
                Vec3::new(0.0, -w.girth * 0.08, z0 - len * 0.02),
                Vec3::new(0.0, -w.girth * 0.1, z0 + w.beak * len),
            ],
            |u| r0 * (0.8 - 0.45 * u),
            8,
            true,
            |_, a| {
                let c = if a.cos() > 0.0 { w.back } else { w.belly };
                Paint::new(c)
            },
            |_| 0.0,
        );
    }
    // Narrow lower jaw.
    if w.jaw {
        let y = -w.girth * 0.5 * w.shape(0.15) * 0.85;
        mb.tube(
            &[
                Vec3::new(0.0, y, w.z(0.33)),
                Vec3::new(0.0, y - w.girth * 0.02, w.z(0.02)),
            ],
            |u| w.girth * (0.09 - 0.04 * u),
            6,
            true,
            |_, _| Paint::new(rgb(0.82, 0.81, 0.78)),
            |_| 0.1,
        );
    }
    // Eyes and blowhole.
    let et = if w.snout > 0.6 { 0.28 } else { 0.14 };
    let er = w.girth * 0.045;
    let ex = w.width * 0.5 * w.shape(et) * 0.94;
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * ex, -w.girth * 0.08, w.z(et)),
            Vec3::splat(er),
            5,
            3,
            Paint::new(rgb(0.03, 0.03, 0.04)),
        );
    }
    let bt = if w.snout > 0.6 { 0.03 } else { 0.18 };
    mb.blob(
        Vec3::new(
            if w.snout > 0.6 { -w.width * 0.12 } else { 0.0 },
            w.girth * 0.5 * w.shape(bt) * 0.97,
            w.z(bt),
        ),
        Vec3::new(er * 1.4, er * 0.5, er * 0.8),
        5,
        2,
        Paint::new(rgb(0.05, 0.05, 0.06)),
    );
}

struct Pinniped {
    len: f32,
    girth: f32,
    back: Vec3,
    belly: Vec3,
    /// The elephant seal's drooping nose.
    trunk: bool,
    /// Little external ears (sea lions).
    ears: bool,
    /// Fore flipper length as a share of body length.
    flipper: f32,
}

/// Seals and sea lions: a plump torpedo with flippers, facing +Z.
fn pinniped(mb: &mut Mb, p: &Pinniped, seed: u32) {
    let g = p.girth;
    let l = p.len;
    fish(
        mb,
        &Fish {
            len: l,
            height: g,
            width: g,
            peak: 0.4,
            snout: 0.38,
            peduncle: 0.15,
            tail: Tail::Fork(0.0),
            dorsal: vec![],
            anal: vec![],
            pectoral: 0.0,
            back: p.back,
            belly: p.belly,
            fin: p.back * 0.8,
            eye: 0.11,
            ..default()
        },
        seed,
    );
    let dark = Paint::new(p.back * 0.7);
    // Muzzle and nose.
    let nose_z = l * 0.5;
    mb.blob(
        Vec3::new(0.0, -g * 0.04, nose_z - g * 0.02),
        Vec3::new(g * 0.17, g * 0.13, g * 0.14),
        6,
        3,
        Paint::new(p.back.lerp(p.belly, 0.4)),
    );
    if p.trunk {
        mb.tube(
            &[
                Vec3::new(0.0, g * 0.06, nose_z - g * 0.05),
                Vec3::new(0.0, g * 0.02, nose_z + g * 0.12),
                Vec3::new(0.0, -g * 0.16, nose_z + g * 0.2),
            ],
            |u| g * (0.13 - 0.04 * u),
            6,
            true,
            |_, _| Paint::new(p.back * 0.9),
            |_| 0.0,
        );
    } else {
        mb.blob(
            Vec3::new(0.0, 0.0, nose_z + g * 0.1),
            Vec3::new(g * 0.06, g * 0.045, g * 0.04),
            4,
            2,
            Paint::new(rgb(0.05, 0.05, 0.05)),
        );
    }
    if p.ears {
        for side in [-1.0f32, 1.0] {
            mb.spike(
                Vec3::new(side * g * 0.2, g * 0.12, nose_z - g * 0.45),
                Vec3::new(side * g * 0.27, g * 0.14, nose_z - g * 0.58),
                g * 0.03,
                4,
                dark,
                0.05,
            );
        }
    }
    let fl = p.flipper * l;
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(side * g * 0.38, -g * 0.22, l * 0.22);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * fl * 0.6, -fl * 0.25, -fl * 0.2),
                root + Vec3::new(side * fl * 0.4, -fl * 0.3, -fl * 0.6),
                root + Vec3::new(0.0, -fl * 0.05, -fl * 0.35),
            ],
            |_| dark,
            |_| 0.3,
        );
        let root = Vec3::new(side * g * 0.05, 0.0, -l * 0.49);
        mb.fan(
            &[
                root,
                root + Vec3::new(side * l * 0.11, 0.0, -l * 0.15),
                root + Vec3::new(side * l * 0.03, 0.0, -l * 0.19),
            ],
            |_| dark,
            |_| 1.25,
        );
    }
}

/// A deep-sea squid with huge eyes and two long feeding tentacles. Mantle points +Z.
fn big_squid(mb: &mut Mb, red: Vec3, pale: Vec3, mantle: f32, arms: f32, seed: u32) {
    let mut rng = Rng(seed);
    let m = mantle;
    let rings: Vec<_> = (0..=9)
        .map(|i| {
            let t = i as f32 / 9.0;
            let r = m
                * 0.15
                * if t < 0.25 {
                    (t / 0.25).sqrt()
                } else {
                    1.0 - (t - 0.25) * 0.25
                };
            (Vec3::new(0.0, 0.0, m * (0.8 - t)), Vec3::X * r, Vec3::Y * r)
        })
        .collect();
    mb.rings(
        &rings,
        10,
        true,
        |u, a| {
            Paint::new(jitter(
                pale.lerp(red, (0.55 + 0.45 * a.cos()) * (1.0 - u * 0.25)),
                &mut rng,
                0.08,
            ))
        },
        |u| u * 0.6,
    );
    // Small fins at the tip.
    for side in [-1.0f32, 1.0] {
        mb.fan(
            &[
                Vec3::new(0.0, 0.0, m * 0.8),
                Vec3::new(side * m * 0.18, 0.0, m * 0.62),
                Vec3::new(0.0, 0.0, m * 0.5),
            ],
            |_| Paint::new(red * 0.9),
            |_| 0.15,
        );
    }
    // Head with dinner-plate eyes.
    let hz = -m * 0.28;
    mb.blob(
        Vec3::new(0.0, 0.0, hz),
        Vec3::new(m * 0.13, m * 0.12, m * 0.12),
        8,
        4,
        Paint::new(red),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            Vec3::new(side * m * 0.11, m * 0.02, hz),
            Vec3::new(m * 0.04, m * 0.075, m * 0.075),
            8,
            4,
            Paint::new(rgb(0.92, 0.9, 0.82)),
        );
        mb.blob(
            Vec3::new(side * m * 0.145, m * 0.02, hz),
            Vec3::new(m * 0.02, m * 0.05, m * 0.05),
            6,
            3,
            Paint::new(rgb(0.03, 0.03, 0.05)),
        );
    }
    // Eight arms and two long tentacles with clubs.
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let long = i == 2 || i == 7;
        let l = if long { arms } else { arms * 0.38 };
        let root = Vec3::new(a.cos() * m * 0.06, a.sin() * m * 0.06, hz - m * 0.1);
        let path: Vec<Vec3> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                root + Vec3::new(
                    a.cos() * m * 0.08 * t + (t * 5.0 + a).sin() * m * 0.03 * t,
                    a.sin() * m * 0.08 * t,
                    -l * t,
                )
            })
            .collect();
        let rr = m * 0.025;
        mb.tube(
            &path,
            |u| {
                if long && u > 0.8 {
                    rr * 1.4
                } else {
                    rr * (1.0 - 0.7 * u)
                }
            },
            4,
            false,
            |_, _| Paint::new(red * 0.95),
            |u| 0.6 + 0.6 * u,
        );
    }
}
