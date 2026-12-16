//! Non-living scenery: vent chimneys, smoke, seep mounds, bubbles, light shafts, marine snow.

use super::meshgen::{Mb, Paint, Rng, jitter, rgb};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// A black-smoker chimney, about 5 units tall, standing on y = 0. The mouth glows.
pub fn chimney(seed: u32) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(seed);
    // Rubble mound.
    mb.blob(
        Vec3::Y * 0.2,
        Vec3::new(2.2, 0.7, 1.9),
        9,
        4,
        Paint::new(rgb(0.16, 0.14, 0.13)),
    );
    // Main stack plus two smaller spires, each a lumpy lathe.
    let stacks = [
        (Vec3::ZERO, 5.0, 1.0),
        (Vec3::new(1.2, 0.0, 0.6), 2.8, 0.6),
        (Vec3::new(-0.9, 0.0, -0.8), 2.0, 0.5),
    ];
    for (k, &(at, h, r)) in stacks.iter().enumerate() {
        let n = 9;
        let profile: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let lump = 1.0 + rng.r(-0.15, 0.2);
                (t * h, r * (1.2 - 0.75 * t) * lump)
            })
            .collect();
        mb.with(Transform::from_translation(at), |mb| {
            mb.lathe(
                &profile,
                8,
                false,
                |u, a| {
                    let sulfur = ((a * 3.0 + u * 11.0).sin() > 0.93) && u > 0.5;
                    let c = if u > 0.9 {
                        // The hot mouth glows.
                        return Paint::glowing(rgb(1.0, 0.55, 0.15), 1.0);
                    } else if sulfur {
                        rgb(0.6, 0.5, 0.2)
                    } else {
                        jitter(
                            rgb(0.12, 0.1, 0.1).lerp(rgb(0.3, 0.18, 0.12), u * 0.7),
                            &mut Rng((u * 97.0 + a * 13.0) as u32),
                            0.25,
                        )
                    };
                    Paint::new(c)
                },
                |_| 0.0,
            );
        });
        let _ = k;
    }
    mb.build()
}

/// A puff of black smoke (unit size; the view scales it).
pub fn smoke_puff() -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(77);
    for _ in 0..3 {
        let c = Vec3::new(rng.r(-0.3, 0.3), rng.r(-0.2, 0.2), rng.r(-0.3, 0.3));
        mb.blob(
            c,
            Vec3::splat(rng.r(0.55, 0.8)),
            7,
            4,
            Paint::new(rgb(0.12, 0.11, 0.1)).alpha(0.5),
        );
    }
    mb.build_smooth()
}

/// A cold seep: a pale mound of methane ice crusted with mats.
pub fn seep_mound(seed: u32) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(seed);
    for i in 0..7 {
        let c = Vec3::new(rng.r(-1.0, 1.0), rng.r(0.0, 0.2), rng.r(-0.8, 0.8));
        let r = Vec3::new(rng.r(0.5, 1.0), rng.r(0.3, 0.6), rng.r(0.5, 0.9));
        let col = if i % 3 == 0 {
            rgb(0.85, 0.78, 0.9)
        } else {
            rgb(0.95, 0.96, 0.97)
        };
        mb.blob(c, r, 7, 4, Paint::new(jitter(col, &mut rng, 0.05)));
    }
    mb.build()
}

pub fn bubble() -> Mesh {
    let mut mb = Mb::new();
    mb.blob(
        Vec3::ZERO,
        Vec3::splat(0.22),
        8,
        5,
        Paint::new(rgb(0.85, 0.95, 1.0)).alpha(0.55),
    );
    mb.build_smooth()
}

/// A shaft of sunlight hanging from the surface, `len` long, fading with depth.
/// Body coordinate runs 1 at the surface to 0 at the bottom so the bottom sways.
pub fn light_shaft(len: f32, width: f32) -> Mesh {
    let mut mb = Mb::new();
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::PI;
        let side = Vec3::new(a.cos(), 0.0, a.sin()) * width * 0.5;
        let n = 6;
        let top: Vec<Vec3> = (0..=n)
            .map(|i| {
                Vec3::new(0.0, -len * i as f32 / n as f32, 0.0)
                    - side * (1.0 + i as f32 / n as f32 * 0.6)
            })
            .collect();
        let bot: Vec<Vec3> = (0..=n)
            .map(|i| {
                Vec3::new(0.0, -len * i as f32 / n as f32, 0.0)
                    + side * (1.0 + i as f32 / n as f32 * 0.6)
            })
            .collect();
        mb.ribbon(
            &top,
            &bot,
            |u, _| {
                let fade = (1.0 - u).powf(1.6);
                Paint::new(rgb(0.55, 0.8, 0.95) * fade).alpha(fade)
            },
            |u| u,
        );
    }
    mb.build_smooth()
}

/// Marine snow: drifting specks spread through a box. The shader makes them fall and wrap.
/// `seed` picks one of several independent scatterings (0 is the original one).
pub fn marine_snow(half: Vec2, depth: f32, count: usize, seed: u32) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(555 + seed * 7919);
    for _ in 0..count {
        let x = rng.r(-half.x, half.x);
        let z = rng.r(-half.y, half.y);
        let y = rng.r(-depth, -0.5);
        let s = rng.r(0.03, 0.07);
        let c = jitter(rgb(0.8, 0.85, 0.85), &mut rng, 0.15);
        let body = y + depth;
        let a = rng.r(0.0, TAU);
        let p = |d: Vec3| Vec3::new(x, y, z) + Quat::from_rotation_y(a) * d * s;
        let ids = [
            mb.vert(p(Vec3::new(0.0, 1.0, 0.0)), Paint::new(c), body),
            mb.vert(p(Vec3::new(0.9, -0.5, 0.0)), Paint::new(c), body),
            mb.vert(p(Vec3::new(-0.5, -0.5, 0.8)), Paint::new(c), body),
            mb.vert(p(Vec3::new(-0.5, -0.5, -0.8)), Paint::new(c), body),
        ];
        mb.tri(ids[0], ids[1], ids[2]);
        mb.tri(ids[0], ids[2], ids[3]);
        mb.tri(ids[0], ids[3], ids[1]);
        mb.tri(ids[1], ids[3], ids[2]);
    }
    mb.build_smooth()
}

/// The sea surface seen from above or below: a subdivided sheet (caustics ripple across it).
pub fn surface(size: Vec2) -> Mesh {
    let mut mb = Mb::new();
    let n = 24;
    let mut ids = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let x = -size.x / 2.0 + size.x * i as f32 / n as f32;
            let z = -size.y / 2.0 + size.y * j as f32 / n as f32;
            ids.push(mb.vert(
                Vec3::new(x, 0.0, z),
                Paint::new(rgb(0.25, 0.5, 0.7)).alpha(0.14),
                0.0,
            ));
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = ids[j * (n + 1) + i];
            let b = ids[j * (n + 1) + i + 1];
            let c = ids[(j + 1) * (n + 1) + i + 1];
            let d = ids[(j + 1) * (n + 1) + i];
            mb.quad(a, d, c, b);
        }
    }
    mb.build_smooth()
}

/// A flat, gently mottled sand patch (for the gallery).
pub fn sand_patch(size: Vec2) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(808);
    let n = 30;
    let mut ids = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let x = -size.x / 2.0 + size.x * i as f32 / n as f32;
            let z = -size.y / 2.0 + size.y * j as f32 / n as f32;
            let y = rng.r(-0.04, 0.04);
            ids.push(mb.vert(
                Vec3::new(x, y, z),
                Paint::new(jitter(rgb(0.8, 0.73, 0.56), &mut rng, 0.05)),
                0.0,
            ));
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = ids[j * (n + 1) + i];
            let b = ids[j * (n + 1) + i + 1];
            let c = ids[(j + 1) * (n + 1) + i + 1];
            let d = ids[(j + 1) * (n + 1) + i];
            mb.quad(a, d, c, b);
        }
    }
    mb.build()
}

/// A whale skeleton lying on the seafloor, about 9 units long along z, standing on y = 0:
/// a curved spine of vertebrae, arched ribs and a long skull.
pub fn whale_bones(seed: u32) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(seed);
    let bone = rgb(0.9, 0.87, 0.78);
    let spine = |t: f32| Vec3::new((t * 2.4).sin() * 0.5, 0.35, -4.5 + t * 9.0);
    // Vertebrae, shrinking toward the tail.
    for i in 0..22 {
        let t = i as f32 / 21.0;
        let r = 0.32 * (1.0 - t * 0.7);
        mb.blob(
            spine(t),
            Vec3::new(r, r * 0.9, 0.18),
            6,
            3,
            Paint::new(jitter(bone, &mut rng, 0.05)),
        );
    }
    // Skull and jaw at the head end (t = 1).
    let head = spine(1.0);
    mb.blob(
        head + Vec3::new(0.0, 0.1, 1.2),
        Vec3::new(0.9, 0.45, 1.4),
        8,
        4,
        Paint::new(jitter(bone, &mut rng, 0.04)),
    );
    for side in [-1.0f32, 1.0] {
        mb.blob(
            head + Vec3::new(side * 0.7, -0.2, 2.0),
            Vec3::new(0.12, 0.12, 1.6),
            6,
            3,
            Paint::new(bone),
        );
    }
    // Ribs: arcs off the front half of the spine, slumped toward the floor.
    for i in 0..9 {
        let t = 0.45 + i as f32 / 8.0 * 0.45;
        let base = spine(t);
        let len = 1.4 * (1.0 - (t - 0.68).abs());
        for side in [-1.0f32, 1.0] {
            for k in 0..6 {
                let a = k as f32 / 5.0;
                let p = base
                    + Vec3::new(
                        side * (0.25 + len * a.sin().min(1.0) * 1.1),
                        0.45 * (1.0 - a * a) - 0.3 * a,
                        0.0,
                    );
                mb.blob(p, Vec3::splat(0.09), 4, 2, Paint::new(bone));
            }
        }
    }
    mb.build()
}

/// The soft body of a fresh carcass, draped over the bones (the view shrinks it as scavengers
/// strip it).
pub fn whale_flesh(seed: u32) -> Mesh {
    let mut mb = Mb::new();
    let mut rng = Rng(seed);
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let r = 1.1 * (1.0 - t * 0.6);
        mb.blob(
            Vec3::new((t * 2.4).sin() * 0.5, 0.5, -4.0 + t * 8.5),
            Vec3::new(r, r * 0.6, 1.0),
            8,
            4,
            Paint::new(jitter(rgb(0.4, 0.36, 0.38), &mut rng, 0.08)),
        );
    }
    mb.build_smooth()
}

/// Pack ice for one zone of `size` units across, centered on the origin with the waterline at
/// y = 0. `(zx, zy)` is the zone's place on the map: the floes sit on one jittered grid that
/// runs across the whole map, so the leads between them wander from zone to zone instead of
/// repeating a pattern in every zone. Thick, ragged slabs with blue sides read as a lid on the
/// sea, not as spots on the seabed below.
pub fn pack_ice(size: f32, zx: usize, zy: usize) -> Mesh {
    let mut mb = Mb::new();
    let n = 2;
    let cell = size / n as f32;
    let snow = rgb(0.9, 0.95, 0.99);
    let rim = rgb(0.62, 0.8, 0.9);
    let under = rgb(0.38, 0.6, 0.74);
    for j in 0..n {
        for i in 0..n {
            let (gx, gy) = ((zx * n + i) as u32, (zy * n + j) as u32);
            let mut rng = Rng(gx.wrapping_mul(73_856_093) ^ gy.wrapping_mul(19_349_663));
            // Now and then a lead opens where a floe would be.
            if rng.f() < 0.1 {
                continue;
            }
            let c = Vec3::new(
                (i as f32 + 0.5 + rng.r(-0.2, 0.2)) * cell - size / 2.0,
                0.0,
                (j as f32 + 0.5 + rng.r(-0.2, 0.2)) * cell - size / 2.0,
            );
            let sides = 7 + (rng.f() * 3.0) as usize;
            let spin = rng.r(0.0, TAU);
            let top = rng.r(0.15, 0.32);
            let bottom = -rng.r(0.25, 0.4);
            let snow = jitter(snow, &mut rng, 0.04);
            let ring: Vec<Vec3> = (0..sides)
                .map(|k| {
                    let a = spin + k as f32 / sides as f32 * TAU + rng.r(-0.2, 0.2);
                    let r = cell * rng.r(0.5, 0.7);
                    c + Vec3::new(a.cos() * r, 0.0, a.sin() * r)
                })
                .collect();
            let mid = mb.vert(c + Vec3::Y * top, Paint::new(snow), 0.0);
            let tops: Vec<u32> = ring
                .iter()
                .map(|&p| mb.vert(p + Vec3::Y * top, Paint::new(snow), 0.0))
                .collect();
            for k in 0..sides {
                mb.tri(mid, tops[(k + 1) % sides], tops[k]);
            }
            // Sides only: nothing looks at the underside, and the cutaway hides the ice.
            for k in 0..sides {
                let (p, q) = (ring[k], ring[(k + 1) % sides]);
                let a = mb.vert(p + Vec3::Y * top, Paint::new(rim), 0.0);
                let b = mb.vert(q + Vec3::Y * top, Paint::new(rim), 0.0);
                let d = mb.vert(p + Vec3::Y * bottom, Paint::new(under), 0.0);
                let e = mb.vert(q + Vec3::Y * bottom, Paint::new(under), 0.0);
                mb.quad(a, b, e, d);
            }
        }
    }
    mb.build()
}
