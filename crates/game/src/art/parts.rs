//! Reusable body plans: fish, crustaceans, stars, shells, worms, mats, jellies.
//! All face +Z, with +Y up. Swimmers are centered on their body; bottom dwellers stand on y = 0.

#![allow(clippy::too_many_arguments)] // builders take many shape knobs

use super::meshgen::{Mb, Paint, Rng, jitter, rgb};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
pub enum Tail {
    /// Forked tail; the number scales it.
    Fork(f32),
    /// Tall crescent (tuna).
    Lunate(f32),
    /// Rounded paddle.
    Round(f32),
    /// Body tapers to a point with a thin fringe (grenadier, eels).
    Point,
    /// Long upper lobe (sharks).
    Shark(f32),
}

#[derive(Clone)]
pub enum Pattern {
    Plain,
    /// Bands across the body between t0 and t1 (0 = snout, 1 = tail base).
    Bands(Vec<(f32, f32, Vec3)>),
    /// A stripe along the side at height v (-1 belly .. 1 back) and half-width w.
    Stripe(Vec3, f32, f32),
    /// Scattered spots on the upper sides.
    Spots(Vec3, f32),
    /// Scale edges: every other facet tinted.
    Scales(Vec3),
    /// Wavy lines over the head and body.
    Squiggles(Vec3),
}

#[derive(Clone)]
pub struct Fish {
    pub len: f32,
    pub height: f32,
    pub width: f32,
    /// Where the body is deepest, 0 snout .. 1 tail base.
    pub peak: f32,
    /// Radius at the snout as a share of the deepest radius.
    pub snout: f32,
    /// Radius at the tail base as a share of the deepest radius.
    pub peduncle: f32,
    /// Forehead hump (humphead wrasse).
    pub hump: f32,
    pub tail: Tail,
    /// (start, end, height as a share of body height, sweep back) along the back.
    pub dorsal: Vec<(f32, f32, f32, f32)>,
    pub anal: Vec<(f32, f32, f32, f32)>,
    /// Pectoral fin length as a share of body length.
    pub pectoral: f32,
    pub back: Vec3,
    pub belly: Vec3,
    pub fin: Vec3,
    pub fin_tip: Option<Vec3>,
    pub pattern: Pattern,
    /// Eye radius as a share of body height.
    pub eye: f32,
    pub photophores: usize,
    /// Small triangles along the back and belly toward the tail (tuna).
    pub finlets: Option<Vec3>,
    /// Fewer facets, for fish drawn in schools.
    pub lite: bool,
}

impl Default for Fish {
    fn default() -> Self {
        Fish {
            len: 1.0,
            height: 0.3,
            width: 0.16,
            peak: 0.35,
            snout: 0.2,
            peduncle: 0.18,
            hump: 0.0,
            tail: Tail::Fork(1.0),
            dorsal: vec![(0.3, 0.6, 0.45, 0.3)],
            anal: vec![(0.6, 0.8, 0.3, 0.2)],
            pectoral: 0.15,
            back: rgb(0.3, 0.4, 0.5),
            belly: rgb(0.9, 0.9, 0.88),
            fin: rgb(0.5, 0.55, 0.6),
            fin_tip: None,
            pattern: Pattern::Plain,
            eye: 0.13,
            photophores: 0,
            finlets: None,
            lite: false,
        }
    }
}

impl Fish {
    /// Body radius share at t.
    fn shape(&self, t: f32) -> f32 {
        if t < self.peak {
            let u = (self.peak - t) / self.peak;
            self.snout + (1.0 - self.snout) * (1.0 - u * u).max(0.0).sqrt()
        } else {
            let u = (t - self.peak) / (1.0 - self.peak);
            1.0 - (1.0 - self.peduncle) * u.powf(1.4)
        }
    }
    fn z(&self, t: f32) -> f32 {
        self.len * (0.5 - t)
    }
    fn hump_at(&self, t: f32) -> f32 {
        self.hump * self.height * (-((t - 0.12) / 0.12).powi(2)).exp()
    }
    /// Top and bottom of the body at t.
    fn top(&self, t: f32) -> f32 {
        self.height * 0.5 * self.shape(t) + self.hump_at(t)
    }
    fn bottom(&self, t: f32) -> f32 {
        -self.height * 0.5 * self.shape(t)
    }
}

fn fin_paint(f: &Fish, u_out: f32) -> Paint {
    let c = match f.fin_tip {
        Some(tip) if u_out > 0.6 => tip,
        _ => f.fin,
    };
    Paint::new(c)
}

pub fn fish(mb: &mut Mb, f: &Fish, seed: u32) {
    let mut rng = Rng(seed);
    let nz = if f.lite { 7 } else { 11 };
    let segs = if f.lite { 6 } else { 8 };
    let mut rings = Vec::new();
    for i in 0..=nz {
        let t = i as f32 / nz as f32;
        let s = f.shape(t).max(0.02);
        let hz = f.hump_at(t);
        rings.push((
            Vec3::new(0.0, hz * 0.5, f.z(t)),
            Vec3::X * f.width * 0.5 * s,
            Vec3::Y * (f.height * 0.5 * s + hz * 0.5),
        ));
    }
    let pattern = f.pattern.clone();
    let mut facet = 0u32;
    mb.rings(
        &rings,
        segs,
        true,
        |u, a| {
            facet += 1;
            let v = a.cos();
            let mut c = f.belly.lerp(f.back, smoothstep(-0.45, 0.45, v));
            match &pattern {
                Pattern::Plain => {}
                Pattern::Bands(bands) => {
                    for &(t0, t1, col) in bands {
                        if u >= t0 && u <= t1 && v > -0.85 {
                            c = col;
                        }
                    }
                }
                Pattern::Stripe(col, y, w) => {
                    if (v - y).abs() < *w && u > 0.15 {
                        c = *col;
                    }
                }
                Pattern::Spots(col, density) => {
                    if v > -0.1 && rng.f() < *density && u > 0.2 {
                        c = *col;
                    }
                }
                Pattern::Scales(col) => {
                    if facet.is_multiple_of(2) && v > -0.6 && u > 0.2 {
                        c = c.lerp(*col, 0.6);
                    }
                }
                Pattern::Squiggles(col) => {
                    if ((u * 40.0 + (a * 3.0).sin() * 1.5).sin()).abs() > 0.8 && v > -0.7 {
                        c = c.lerp(*col, 0.8);
                    }
                }
            }
            Paint::new(jitter(c, &mut rng, 0.06))
        },
        |u| u,
    );

    let z0 = f.z(1.0);
    let ped = f.height * 0.5 * f.peduncle;
    let h = f.height;
    let l = f.len;
    let tail_body = |p: Vec3| 1.0 + (z0 - p.z).max(0.0) / l;
    // Tail fin in the YZ plane.
    let tail: Vec<Vec3> = match f.tail {
        Tail::Fork(s) => vec![
            Vec3::new(0.0, 0.0, z0 + 0.02),
            Vec3::new(0.0, ped, z0),
            Vec3::new(0.0, h * 0.55 * s, z0 - l * 0.2 * s),
            Vec3::new(0.0, h * 0.12 * s, z0 - l * 0.12 * s),
            Vec3::new(0.0, 0.0, z0 - l * 0.08 * s),
            Vec3::new(0.0, -h * 0.12 * s, z0 - l * 0.12 * s),
            Vec3::new(0.0, -h * 0.55 * s, z0 - l * 0.2 * s),
            Vec3::new(0.0, -ped, z0),
        ],
        Tail::Lunate(s) => vec![
            Vec3::new(0.0, 0.0, z0 + 0.02),
            Vec3::new(0.0, ped, z0),
            Vec3::new(0.0, h * 0.75 * s, z0 - l * 0.16 * s),
            Vec3::new(0.0, h * 0.2 * s, z0 - l * 0.08 * s),
            Vec3::new(0.0, 0.0, z0 - l * 0.06 * s),
            Vec3::new(0.0, -h * 0.2 * s, z0 - l * 0.08 * s),
            Vec3::new(0.0, -h * 0.75 * s, z0 - l * 0.16 * s),
            Vec3::new(0.0, -ped, z0),
        ],
        Tail::Round(s) => {
            let mut v = vec![Vec3::new(0.0, 0.0, z0 + 0.02)];
            for i in 0..=6 {
                let a = -FRAC_PI_2 * 0.8 + i as f32 / 6.0 * PI * 0.8;
                v.push(Vec3::new(
                    0.0,
                    a.sin() * h * 0.38 * s,
                    z0 - a.cos() * l * 0.16 * s - 0.01,
                ));
            }
            v
        }
        Tail::Point => vec![
            Vec3::new(0.0, 0.0, z0 + 0.05),
            Vec3::new(0.0, h * 0.08, z0),
            Vec3::new(0.0, 0.0, z0 - l * 0.12),
            Vec3::new(0.0, -h * 0.08, z0),
        ],
        Tail::Shark(s) => vec![
            Vec3::new(0.0, 0.0, z0 + 0.02),
            Vec3::new(0.0, ped, z0),
            Vec3::new(0.0, h * 0.85 * s, z0 - l * 0.22 * s),
            Vec3::new(0.0, h * 0.55 * s, z0 - l * 0.2 * s),
            Vec3::new(0.0, 0.0, z0 - l * 0.06 * s),
            Vec3::new(0.0, -h * 0.4 * s, z0 - l * 0.1 * s),
            Vec3::new(0.0, -ped, z0),
        ],
    };
    let n = tail.len();
    let tail_tip_paint = |i: usize| {
        let out = if i == 0 || i == 1 || i == n - 1 {
            0.0
        } else {
            1.0
        };
        fin_paint(f, out)
    };
    mb.fan(&tail, tail_tip_paint, tail_body);

    // Dorsal and anal fins: ribbons from the body outline outward.
    let fin_strip = |mb: &mut Mb, t0: f32, t1: f32, hh: f32, sweep: f32, up: bool| {
        let steps = 4;
        let mut a = Vec::new();
        let mut b = Vec::new();
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let t = t0 + (t1 - t0) * u;
            let edge = if up { f.top(t) } else { f.bottom(t) } * 0.92;
            let prof = (u / 0.25).min(1.0) * (1.0 - u).powf(0.6);
            let height = hh * h * prof;
            a.push(Vec3::new(0.0, edge, f.z(t)));
            b.push(Vec3::new(
                0.0,
                edge + if up { height } else { -height },
                f.z(t) - sweep * height,
            ));
        }
        mb.ribbon(&a, &b, |_, v| fin_paint(f, v), |u| t0 + (t1 - t0) * u);
    };
    for &(t0, t1, hh, sw) in &f.dorsal {
        fin_strip(mb, t0, t1, hh, sw, true);
    }
    for &(t0, t1, hh, sw) in &f.anal {
        fin_strip(mb, t0, t1, hh, sw, false);
    }

    // Pectoral fins.
    if f.pectoral > 0.0 {
        let t = 0.3;
        let r = f.width * 0.5 * f.shape(t);
        let y = -f.height * 0.15 * f.shape(t);
        for side in [-1.0f32, 1.0] {
            let root = Vec3::new(side * r * 0.9, y, f.z(t));
            let pl = f.pectoral * l;
            mb.fan(
                &[
                    root,
                    root + Vec3::new(side * pl * 0.6, -pl * 0.25, -pl * 0.5),
                    root + Vec3::new(side * pl * 0.3, -pl * 0.35, -pl * 0.9),
                    root + Vec3::new(0.0, 0.0, -pl * 0.4),
                ],
                |i| fin_paint(f, if i == 1 || i == 2 { 1.0 } else { 0.0 }),
                |_| t,
            );
        }
    }

    // Finlets.
    if let Some(c) = f.finlets {
        for i in 0..5 {
            let t = 0.68 + i as f32 * 0.06;
            for up in [true, false] {
                let edge = if up { f.top(t) } else { f.bottom(t) } * 0.9;
                let s = if up { 1.0 } else { -1.0 };
                let z = f.z(t);
                mb.fan(
                    &[
                        Vec3::new(0.0, edge, z),
                        Vec3::new(0.0, edge + s * h * 0.08, z - l * 0.03),
                        Vec3::new(0.0, edge, z - l * 0.04),
                    ],
                    |_| Paint::new(c),
                    |_| t,
                );
            }
        }
    }

    // Eyes.
    if f.eye > 0.0 {
        let t = 0.1 + f.eye * 0.3;
        let r = f.eye * f.height;
        let x = f.width * 0.5 * f.shape(t) * 0.78;
        let y = f.height * 0.5 * f.shape(t) * 0.25 + f.hump_at(t) * 0.3;
        for side in [-1.0f32, 1.0] {
            let c = Vec3::new(side * x, y, f.z(t));
            if f.lite {
                mb.blob(c, Vec3::splat(r), 5, 3, Paint::new(rgb(0.05, 0.05, 0.06)));
            } else {
                mb.blob(
                    c,
                    Vec3::new(r * 0.6, r, r),
                    6,
                    4,
                    Paint::new(rgb(0.85, 0.82, 0.7)),
                );
                mb.blob(
                    c + Vec3::X * side * r * 0.35,
                    Vec3::new(r * 0.45, r * 0.65, r * 0.65),
                    6,
                    3,
                    Paint::new(rgb(0.03, 0.03, 0.04)),
                );
            }
        }
    }

    // Photophores: glowing dots along the belly.
    for i in 0..f.photophores {
        let t = 0.2 + 0.65 * i as f32 / f.photophores.max(1) as f32;
        let r = f.height * 0.08;
        for side in [-1.0f32, 1.0] {
            let c = Vec3::new(
                side * f.width * 0.42 * f.shape(t),
                -f.height * 0.3 * f.shape(t),
                f.z(t),
            );
            mb_dot(mb, c, r, t);
        }
    }
}

fn mb_dot(mb: &mut Mb, c: Vec3, r: f32, body: f32) {
    mb.blob_painted(
        c,
        Vec3::splat(r),
        4,
        2,
        |_, _| Paint::glowing(rgb(0.6, 0.95, 1.0), 1.0),
        body,
    );
}

/// Several copies of a part in a loose school, all facing +Z.
pub fn school(mb: &mut Mb, n: usize, spread: Vec3, seed: u32, mut part: impl FnMut(&mut Mb, u32)) {
    let mut rng = Rng(seed);
    for i in 0..n {
        let p = Vec3::new(
            rng.r(-1.0, 1.0) * spread.x,
            rng.r(-1.0, 1.0) * spread.y,
            rng.r(-1.0, 1.0) * spread.z,
        );
        let yaw = rng.r(-0.15, 0.15);
        let s = rng.r(0.85, 1.1);
        mb.with(
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(s)),
            |mb| part(mb, seed.wrapping_add(i as u32 * 31)),
        );
    }
}

/// A jointed leg from `root` out to `foot` with the knee raised.
pub fn leg(mb: &mut Mb, root: Vec3, foot: Vec3, lift: f32, r: f32, paint: Paint) {
    let knee = (root + foot) * 0.5 + Vec3::Y * lift;
    let body_of = |p: Vec3| (p.xz().length() / foot.xz().length().max(0.01)).min(1.0);
    let pts = [root, knee, foot];
    let bodies: Vec<f32> = pts.iter().map(|&p| body_of(p)).collect();
    mb.tube(
        &pts,
        |u| r * (1.0 - 0.5 * u),
        4,
        false,
        |_, _| paint,
        |u| bodies[((u * 2.0).round() as usize).min(2)],
    );
}

pub struct Crab {
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub shell: Vec3,
    pub under: Vec3,
    pub legs: Vec3,
    pub claw: Vec3,
    pub claw_size: f32,
    /// Long, slim arms reaching forward (squat lobsters, yeti crabs).
    pub long_arms: bool,
    pub hairy: Option<Vec3>,
    pub tail: bool,
}

/// Crabs and their cousins, standing on y = 0.
pub fn crab(mb: &mut Mb, c: &Crab, seed: u32) {
    let mut rng = Rng(seed);
    let body_y = c.height * 0.9;
    // Carapace.
    let shell = c.shell;
    let under = c.under;
    mb.blob_painted(
        Vec3::new(0.0, body_y, 0.0),
        Vec3::new(c.width * 0.5, c.height * 0.5, c.depth * 0.5),
        9,
        5,
        |u, _| {
            Paint::new(jitter(
                under.lerp(shell, smoothstep(0.3, 0.6, u)),
                &mut rng,
                0.08,
            ))
        },
        0.0,
    );
    // Abdomen for squat lobsters and yeti crabs.
    if c.tail {
        let rings: Vec<_> = (0..5)
            .map(|i| {
                let t = i as f32 / 4.0;
                let r = (1.0 - t * 0.5) * c.width * 0.33;
                (
                    Vec3::new(
                        0.0,
                        body_y - t * c.height * 0.4,
                        -c.depth * 0.45 - t * c.depth * 0.5,
                    ),
                    Vec3::X * r,
                    Vec3::Y * r * 0.5,
                )
            })
            .collect();
        mb.rings(
            &rings,
            6,
            true,
            |u, _| {
                Paint::new(if (u * 8.0) as i32 % 2 == 0 {
                    shell
                } else {
                    shell * 0.85
                })
            },
            |_| 0.0,
        );
    }
    // Walking legs.
    for side in [-1.0f32, 1.0] {
        for i in 0..4 {
            let z = c.depth * (0.25 - i as f32 * 0.2);
            let root = Vec3::new(side * c.width * 0.42, body_y, z);
            let spread = c.width * (0.68 + 0.1 * (1.5 - i as f32).abs());
            let foot = Vec3::new(side * spread, 0.0, z * 1.6 - c.depth * 0.1);
            leg(
                mb,
                root,
                foot,
                c.height * 1.1,
                c.width * 0.06,
                Paint::new(jitter(c.legs, &mut rng, 0.05)),
            );
            if let Some(hair) = c.hairy {
                for k in 0..3 {
                    let p = root.lerp(foot, 0.3 + 0.2 * k as f32) + Vec3::Y * c.height * 0.4;
                    mb.spike(
                        p,
                        p + Vec3::new(side * 0.03, -0.06, -0.02),
                        0.015,
                        3,
                        Paint::new(hair),
                        0.7,
                    );
                }
            }
        }
        // Claw arm.
        let root = Vec3::new(side * c.width * 0.35, body_y, c.depth * 0.4);
        let (elbow, hand) = if c.long_arms {
            (
                root + Vec3::new(side * c.width * 0.35, c.height * 0.3, c.depth * 0.5),
                root + Vec3::new(side * c.width * 0.2, c.height * 0.1, c.depth * 1.4),
            )
        } else {
            (
                root + Vec3::new(side * c.width * 0.35, c.height * 0.2, c.depth * 0.15),
                root + Vec3::new(side * c.width * 0.1, 0.0, c.depth * 0.45),
            )
        };
        let r = c.width * if c.long_arms { 0.05 } else { 0.07 };
        mb.tube(
            &[root, elbow, hand],
            |u| r * (1.0 - 0.3 * u),
            5,
            false,
            |_, _| Paint::new(c.legs),
            |u| u * 0.8,
        );
        if let Some(hair) = c.hairy {
            for k in 0..8 {
                let p = elbow.lerp(hand, k as f32 / 8.0);
                let d = Vec3::new(rng.r(-0.6, 0.6), rng.r(-0.8, 0.2), rng.r(-0.4, 0.4))
                    .normalize_or(Vec3::Y);
                mb.spike(p, p + d * c.width * 0.18, r * 0.5, 3, Paint::new(hair), 0.8);
            }
        }
        // Pincer.
        let s = c.claw_size;
        let fwd = (hand - elbow).normalize();
        mb.blob(
            hand + fwd * s * 0.3,
            Vec3::new(s * 0.35, s * 0.28, s * 0.5),
            6,
            4,
            Paint::new(c.claw),
        );
        mb.spike(
            hand + fwd * s * 0.6,
            hand + fwd * s * 1.3 + Vec3::X * side * s * 0.1,
            s * 0.12,
            3,
            Paint::new(c.claw),
            0.9,
        );
        mb.spike(
            hand + fwd * s * 0.6 - Vec3::Y * s * 0.1,
            hand + fwd * s * 1.15 - Vec3::Y * s * 0.2,
            s * 0.1,
            3,
            Paint::new(c.claw * 0.9),
            0.9,
        );
        // Eye stalks.
        let e = Vec3::new(
            side * c.width * 0.15,
            body_y + c.height * 0.35,
            c.depth * 0.45,
        );
        mb.spike(
            e - Vec3::Y * 0.03,
            e + Vec3::Y * 0.04,
            0.025,
            3,
            Paint::new(c.shell),
            0.0,
        );
    }
}

/// Swimming shrimp or krill: a curved, segmented body along +Z.
pub fn shrimp(mb: &mut Mb, len: f32, body: Vec3, glow: bool, lite: bool, seed: u32) {
    let mut rng = Rng(seed);
    let n = if lite { 6 } else { 9 };
    let path: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            Vec3::new(
                0.0,
                -0.25 * len * (t - 0.4).powi(2) + 0.04 * len,
                len * (0.5 - t),
            )
        })
        .collect();
    let r = len * 0.11;
    mb.tube(
        &path,
        |u| {
            r * if u < 0.35 {
                0.8 + u
            } else {
                (1.0 - u) * 1.4 + 0.15
            }
        },
        if lite { 5 } else { 6 },
        true,
        |u, a| {
            let seg = (u * 10.0) as i32 % 2 == 0;
            let c = if seg { body } else { body * 0.85 };
            if glow && (u * 10.0).fract() < 0.25 && a.cos() < -0.3 {
                Paint::glowing(rgb(0.6, 0.9, 1.0), 1.0)
            } else {
                Paint::new(jitter(c, &mut rng, 0.05))
            }
        },
        |u| u,
    );
    // Tail fan.
    let z = len * -0.5;
    let y = path[n].y;
    mb.fan(
        &[
            Vec3::new(0.0, y, z + len * 0.05),
            Vec3::new(-len * 0.12, y - len * 0.03, z - len * 0.12),
            Vec3::new(0.0, y - len * 0.02, z - len * 0.15),
            Vec3::new(len * 0.12, y - len * 0.03, z - len * 0.12),
        ],
        |_| Paint::new(body * 0.95),
        |_| 1.1,
    );
    // Antennae and legs.
    let head = Vec3::new(0.0, path[0].y, len * 0.5);
    for side in [-1.0f32, 1.0] {
        let tip = head + Vec3::new(side * len * 0.4, len * 0.15, -len * 0.5);
        mb.tube(
            &[
                head,
                head + Vec3::new(side * len * 0.1, len * 0.12, len * 0.1),
                tip,
            ],
            |_| len * 0.012,
            3,
            false,
            |_, _| Paint::new(body * 0.9),
            |_| 0.0,
        );
        if !lite {
            for i in 0..4 {
                let t = 0.2 + i as f32 * 0.1;
                let p = Vec3::new(side * r * 0.4, path[2].y - r * 0.6, len * (0.5 - t));
                mb.spike(
                    p,
                    p + Vec3::new(side * len * 0.08, -len * 0.18, len * 0.03),
                    len * 0.015,
                    3,
                    Paint::new(body * 0.9),
                    t,
                );
            }
        }
    }
}

/// A star lying on y = 0. `bumps` adds spines (crown-of-thorns).
pub fn star(
    mb: &mut Mb,
    arms: usize,
    radius: f32,
    arm_width: f32,
    top: Vec3,
    under: Vec3,
    spines: Option<Vec3>,
    seed: u32,
) {
    let mut rng = Rng(seed);
    let disk = arm_width * 1.3;
    mb.blob_painted(
        Vec3::new(0.0, arm_width * 0.4, 0.0),
        Vec3::new(disk, arm_width * 0.45, disk),
        arms * 2,
        3,
        |u, _| Paint::new(under.lerp(top, smoothstep(0.3, 0.6, u))),
        0.0,
    );
    for i in 0..arms {
        let a = i as f32 / arms as f32 * TAU + rng.r(-0.05, 0.05);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos());
        let rings: Vec<_> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                let w = arm_width * (1.0 - 0.75 * t);
                let lift = arm_width * 0.4 + t * t * arm_width * 0.6;
                (
                    dir * radius * t + Vec3::Y * lift * (0.6 + 0.4 * t),
                    side * w,
                    Vec3::Y * w * 0.55,
                )
            })
            .collect();
        mb.rings(
            &rings,
            6,
            true,
            |u, ang| {
                let up = ang.cos();
                let c = under.lerp(top, smoothstep(-0.3, 0.2, up));
                Paint::new(jitter(c, &mut rng, 0.1 * u + 0.03))
            },
            |u| u,
        );
        if let Some(sp) = spines {
            for k in 0..4 {
                let t = 0.15 + k as f32 * 0.2;
                let p = dir * radius * t + Vec3::Y * arm_width * 0.8;
                let d = (Vec3::Y + dir * 0.3 + side * rng.r(-0.6, 0.6)).normalize();
                mb.spike(
                    p,
                    p + d * arm_width * 1.4,
                    arm_width * 0.18,
                    3,
                    Paint::new(sp),
                    t,
                );
            }
        }
    }
    if let Some(sp) = spines {
        for _ in 0..8 {
            let a = rng.r(0.0, TAU);
            let p = Vec3::new(a.cos() * disk * 0.6, arm_width * 0.8, a.sin() * disk * 0.6);
            mb.spike(
                p,
                p + Vec3::new(a.cos() * 0.3, 1.0, a.sin() * 0.3).normalize() * arm_width * 1.3,
                arm_width * 0.18,
                3,
                Paint::new(sp),
                0.0,
            );
        }
    }
}

/// An irregular microbial mat on y = 0 with blotchy color.
pub fn mat(mb: &mut Mb, radius: f32, a: Vec3, b: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    let rings = 4;
    let segs = 14;
    let mut ids: Vec<Vec<u32>> = Vec::new();
    let wobble: Vec<f32> = (0..segs).map(|_| rng.r(0.65, 1.15)).collect::<Vec<_>>();
    let center = mb.vert(Vec3::Y * 0.06, Paint::new(a), 0.0);
    for r in 1..=rings {
        let t = r as f32 / rings as f32;
        let mut row = Vec::new();
        for (s, w) in wobble.iter().enumerate() {
            let ang = s as f32 / segs as f32 * TAU;
            let rr = radius * t * (1.0 - t + t * w);
            let y = 0.06 * (1.0 - t * t) + rng.r(0.0, 0.03);
            let c = if rng.f() < 0.4 { b } else { a };
            row.push(mb.vert(
                Vec3::new(ang.cos() * rr, y, ang.sin() * rr),
                Paint::new(jitter(c, &mut rng, 0.1)),
                t,
            ));
        }
        ids.push(row);
    }
    for s in 0..segs {
        let n = (s + 1) % segs;
        mb.tri(center, ids[0][n], ids[0][s]);
        for r in 0..rings - 1 {
            mb.quad(ids[r][s], ids[r][n], ids[r + 1][n], ids[r + 1][s]);
        }
    }
    // A few raised tufts.
    for _ in 0..6 {
        let ang = rng.r(0.0, TAU);
        let rr = rng.r(0.0, radius * 0.7);
        let p = Vec3::new(ang.cos() * rr, 0.03, ang.sin() * rr);
        mb.blob(
            p,
            Vec3::new(rng.r(0.06, 0.14), 0.05, rng.r(0.06, 0.14)),
            5,
            2,
            Paint::new(jitter(b, &mut rng, 0.1)),
        );
    }
}

/// A bivalve shell: two flattened half-ovals meeting at a seam, lying along +Z.
pub fn bivalve(mb: &mut Mb, len: f32, c: Vec3, edge: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    for side in [-1.0f32, 1.0] {
        mb.blob_painted(
            Vec3::new(side * len * 0.06, 0.0, 0.0),
            Vec3::new(len * 0.17, len * 0.22, len * 0.5),
            7,
            4,
            |u, _| {
                Paint::new(jitter(
                    if !(0.25..=0.75).contains(&u) { edge } else { c },
                    &mut rng,
                    0.07,
                ))
            },
            0.0,
        );
    }
}

/// A clump of shells piled on y = 0.
pub fn shell_bed(
    mb: &mut Mb,
    n: usize,
    radius: f32,
    len: f32,
    c: Vec3,
    edge: Vec3,
    buried: f32,
    seed: u32,
) {
    let mut rng = Rng(seed);
    for i in 0..n {
        let a = rng.r(0.0, TAU);
        let r = radius * rng.f().sqrt();
        let s = rng.r(0.7, 1.15);
        let p = Vec3::new(a.cos() * r, len * 0.15 * s - buried * len, a.sin() * r);
        let rot = Quat::from_rotation_y(rng.r(0.0, TAU))
            * Quat::from_rotation_x(rng.r(-0.9, -0.2))
            * Quat::from_rotation_z(rng.r(-0.5, 0.5));
        mb.with(
            Transform::from_translation(p)
                .with_rotation(rot)
                .with_scale(Vec3::splat(s)),
            |mb| bivalve(mb, len, jitter(c, &mut rng, 0.1), edge, seed + i as u32),
        );
    }
}

/// Upright tubes rising from y = 0, with a crown on each; `crown` draws it at the tube top.
#[allow(clippy::too_many_arguments)]
pub fn tube_cluster(
    mb: &mut Mb,
    n: usize,
    spread: f32,
    height: (f32, f32),
    r: f32,
    tube: Vec3,
    seed: u32,
    mut crown: impl FnMut(&mut Mb, Vec3, Vec3, &mut Rng),
) {
    let mut rng = Rng(seed);
    for _ in 0..n {
        let a = rng.r(0.0, TAU);
        let d = spread * rng.f().sqrt();
        let base = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        let h = rng.r(height.0, height.1);
        let lean = Vec3::new(rng.r(-0.25, 0.25), 0.0, rng.r(-0.25, 0.25)) * h;
        let path: Vec<Vec3> = (0..=4)
            .map(|i| {
                let t = i as f32 / 4.0;
                base + Vec3::Y * h * t + lean * t * t
            })
            .collect();
        let tc = jitter(tube, &mut rng, 0.08);
        mb.tube(
            &path,
            |u| r * (1.1 - 0.2 * u),
            5,
            false,
            |u, _| Paint::new(tc * (0.8 + 0.2 * u)),
            |u| u * h / height.1,
        );
        let top = path[4];
        let dir = (path[4] - path[3]).normalize();
        crown(mb, top, dir, &mut rng);
    }
}

/// Feathery plume: a ring of blades opening upward from `at`.
pub fn plume(
    mb: &mut Mb,
    at: Vec3,
    dir: Vec3,
    len: f32,
    blades: usize,
    c: Vec3,
    tip: Vec3,
    body: f32,
) {
    let side0 = dir.any_orthonormal_vector();
    for i in 0..blades {
        let a = i as f32 / blades as f32 * TAU;
        let side = Quat::from_axis_angle(dir, a) * side0;
        let out = (dir + side * 0.55).normalize();
        let perp = side.cross(dir).normalize() * len * 0.12;
        mb.fan(
            &[
                at - perp,
                at + out * len * 0.6 - perp * 0.5,
                at + out * len,
                at + out * len * 0.6 + perp * 0.5,
                at + perp,
            ],
            |k| Paint::new(if k == 2 { tip } else { c }),
            |_| body,
        );
    }
}

/// Bell jelly with frilly edge and oral arms. Uses the Pulse body coordinate (bell 0..0.5, arms 0.5..1).
pub fn jelly(mb: &mut Mb, r: f32, bell: Vec3, gonad: Vec3, alpha: f32, seed: u32) {
    let mut rng = Rng(seed);
    let profile: Vec<(f32, f32)> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            let a = t * FRAC_PI_2;
            (r * 0.55 * a.cos(), r * a.sin().max(0.02))
        })
        .collect();
    let rings: Vec<_> = profile
        .iter()
        .map(|&(y, rr)| (Vec3::Y * y, Vec3::X * rr, Vec3::Z * rr))
        .collect();
    mb.rings(
        &rings,
        16,
        false,
        |u, a| {
            let petal = (2.0 * a).cos().abs();
            if u > 0.25 && u < 0.55 && petal > 0.6 {
                Paint::new(gonad).alpha(alpha * 1.8)
            } else {
                Paint::new(bell).alpha(alpha)
            }
        },
        |u| u * 0.5,
    );
    // Fringe tentacles around the rim.
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        let p = Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let l = r * rng.r(0.5, 0.8);
        mb.tube(
            &[
                p,
                p + Vec3::new(0.0, -l * 0.5, 0.0),
                p + Vec3::new(a.cos() * 0.05, -l, a.sin() * 0.05),
            ],
            |_| r * 0.015,
            3,
            false,
            |_, _| Paint::new(bell).alpha(alpha * 1.4),
            |u| 0.5 + 0.5 * u,
        );
    }
    // Oral arms.
    for i in 0..4 {
        let a = i as f32 / 4.0 * TAU + 0.4;
        let path: Vec<Vec3> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                Vec3::new(
                    a.cos() * r * 0.15 * (1.0 + t),
                    -t * r * 1.1,
                    a.sin() * r * 0.15 * (1.0 + t),
                )
            })
            .collect();
        mb.tube(
            &path,
            |u| r * 0.07 * (1.0 - 0.6 * u),
            4,
            false,
            |_, _| Paint::new(gonad).alpha(alpha * 1.6),
            |u| 0.5 + 0.5 * u,
        );
    }
}

/// Segmented worm lying along a wavy path on y = 0.
pub fn worm(mb: &mut Mb, len: f32, r: f32, c: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    let ph = rng.r(0.0, TAU);
    let path: Vec<Vec3> = (0..=7)
        .map(|i| {
            let t = i as f32 / 7.0;
            Vec3::new((t * 6.0 + ph).sin() * len * 0.12, r, len * (0.5 - t))
        })
        .collect();
    mb.tube(
        &path,
        |u| r * (0.7 + 0.3 * (u * PI).sin()),
        5,
        true,
        |u, _| {
            Paint::new(if (u * 14.0) as i32 % 2 == 0 {
                c
            } else {
                c * 0.88
            })
        },
        |u| u,
    );
}

/// Sea bunny (Jorunna parva): a soft oval dorid with two striped rhinophore "ears", a fuzz of
/// caryophyllidia over its back and a gill tuft for a tail. About `len` long, standing on y = 0.
/// Body coordinate runs head (0) to tail (1) so the Swim motion gives a slow slug wiggle.
pub fn sea_bunny(mb: &mut Mb, len: f32, body: Vec3, speck: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    let half = len * 0.5;
    // Width and height of the body along its length (u = 0 head, 1 tail).
    let w = |u: f32| len * 0.28 * (PI * (0.06 + 0.88 * u)).sin().powf(0.55);
    let h = |u: f32| len * 0.21 * (PI * (0.06 + 0.88 * u)).sin().powf(0.7) * (1.0 - 0.15 * u);
    let at = |u: f32| Vec3::new(0.0, h(u) * 0.85, half - u * len);
    // A point on the body surface and its outward normal; `a` = 0 is straight up.
    let surf = |u: f32, a: f32| {
        let p = at(u) + Vec3::X * w(u) * a.sin() + Vec3::Y * h(u) * a.cos();
        let n = Vec3::new(a.sin() / w(u).max(1e-3), a.cos() / h(u).max(1e-3), 0.0).normalize();
        (p, n)
    };
    let n = 12;
    let rings: Vec<_> = (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            (at(u), Vec3::X * w(u).max(0.004), Vec3::Y * h(u).max(0.004))
        })
        .collect();
    let mut prng = Rng(seed ^ 0x5eed);
    mb.rings(
        &rings,
        12,
        true,
        |_, a| {
            // Dark mottling sits on the back, the sole underneath stays pale.
            let c = if a.cos() > -0.2 && prng.f() < 0.22 {
                speck
            } else {
                jitter(body, &mut prng, 0.05)
            };
            Paint::new(c)
        },
        |u| u,
    );
    // The fur: little knobs bristling with rods (caryophyllidia), some tipped black.
    for _ in 0..85 {
        let u = rng.r(0.04, 0.93);
        let a = rng.r(-1.45, 1.45);
        let (p, nrm) = surf(u, a);
        let tip = p
            + (nrm + Vec3::new(rng.r(-0.3, 0.3), 0.0, rng.r(-0.3, 0.3))).normalize()
                * len
                * rng.r(0.03, 0.055);
        let c = if rng.f() < 0.2 {
            speck
        } else {
            jitter(body * 1.04, &mut rng, 0.06)
        };
        mb.spike(p - nrm * 0.004, tip, len * 0.032, 3, Paint::new(c), u);
    }
    // Ears: rhinophores, pale at the base and banded black and white where the lamellae sit.
    for side in [-1.0f32, 1.0] {
        let (base, _) = surf(0.14, side * 0.45);
        let lean = Vec3::new(side * 0.28, 1.0, 0.22).normalize();
        let tall = len * 0.42;
        let path: Vec<Vec3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                base + lean * tall * t + Vec3::Z * -0.08 * tall * t * t
            })
            .collect();
        mb.tube(
            &path,
            |u| len * (0.055 + 0.04 * (u * PI * 0.9).sin()) * (1.0 - u * u * 0.85),
            6,
            true,
            |u, _| {
                let c = if u < 0.3 {
                    body
                } else if ((u * 9.0) as i32) % 2 == 0 {
                    speck
                } else {
                    rgb(0.96, 0.96, 0.94)
                };
                Paint::new(c)
            },
            |_| 0.12,
        );
    }
    // Tail: the gill tuft, which in a dorid rings the anus.
    let (gill, _) = surf(0.86, 0.0);
    plume(
        mb,
        gill - Vec3::Y * 0.004,
        Vec3::new(0.0, 1.0, -0.7).normalize(),
        len * 0.26,
        8,
        jitter(body, &mut rng, 0.04),
        speck,
        0.9,
    );
}

/// Tube sponge clump: a few hollow chimneys with dark openings on top, standing on y = 0.
pub fn tube_sponge(mb: &mut Mb, n: usize, c: Vec3, seed: u32) {
    let mut rng = Rng(seed);
    for i in 0..n {
        let a = rng.r(0.0, TAU);
        let d = if i == 0 { 0.0 } else { rng.r(0.12, 0.3) };
        let foot = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        let tall = rng.r(0.35, 0.8) * if i == 0 { 1.2 } else { 1.0 };
        let r = rng.r(0.07, 0.12);
        let tint = jitter(c, &mut rng, 0.12);
        mb.with(
            Transform::from_translation(foot).with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                rng.r(-0.18, 0.18),
                0.0,
                rng.r(-0.18, 0.18),
            )),
            |mb| {
                let profile: Vec<(f32, f32)> = (0..=6)
                    .map(|k| {
                        let t = k as f32 / 6.0;
                        (t * tall, r * (0.85 + 0.3 * t + 0.08 * (t * 13.0).sin()))
                    })
                    .collect();
                let mut prng = Rng(seed.wrapping_add(i as u32 * 31));
                mb.lathe(
                    &profile,
                    9,
                    false,
                    |u, _| {
                        // Pores show as darker pits scattered over the wall.
                        let pit = prng.f() < 0.18;
                        Paint::new(if pit {
                            tint * 0.55
                        } else {
                            tint * (0.8 + 0.25 * u)
                        })
                    },
                    |u| u,
                );
                // The osculum, the big exhaust hole, as a dark disc just inside the rim.
                let top = tall * 0.97;
                let rim = r * 1.1;
                let disc: Vec<Vec3> = (0..10)
                    .map(|k| {
                        let a = k as f32 / 10.0 * TAU;
                        Vec3::new(a.cos() * rim, top, a.sin() * rim)
                    })
                    .collect();
                mb.fan(&disc, |_| Paint::new(tint * 0.25), |_| 1.0);
            },
        );
    }
}
