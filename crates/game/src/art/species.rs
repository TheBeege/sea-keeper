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
        }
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
        _ => return None,
    };
    Some(r)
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
