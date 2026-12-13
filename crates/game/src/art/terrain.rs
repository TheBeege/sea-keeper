//! The seafloor: a faceted heightfield over the whole map, built in chunks. Each zone keeps a flat-ish
//! plateau at its sim depth so zones still read as tiles, with sloped, rocky edges between
//! them, scattered boulders, and layered cliffs around the map's edge.

use super::meshgen::{Mb, Paint, Rng, h1, jitter, rgb};
use crate::view::{COL, depth_to_y};
use bevy::prelude::*;
use sim::World;

/// Grid cells per zone along each axis.
const SUB: usize = 5;
/// Bottom of the map's cut-away sides.
pub const BASE_Y: f32 = -95.0;

fn smooth(t: f32) -> f32 {
    // Flat for the inner part of each zone, a smooth ramp near the edges.
    let t = ((t - 0.28) / 0.44).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, z: f32, seed: u32) -> f32 {
    let (xi, zi) = (x.floor(), z.floor());
    let (fx, fz) = (x - xi, z - zi);
    let h = |a: f32, b: f32| {
        h1((a as i32 as u32).wrapping_mul(73_856_093)
            ^ (b as i32 as u32).wrapping_mul(19_349_663)
            ^ seed)
    };
    let (a, b, c, d) = (
        h(xi, zi),
        h(xi + 1.0, zi),
        h(xi, zi + 1.0),
        h(xi + 1.0, zi + 1.0),
    );
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uz
}

pub fn fbm(x: f32, z: f32) -> f32 {
    value_noise(x * 0.25, z * 0.25, 1) * 0.6
        + value_noise(x * 0.6, z * 0.6, 2) * 0.3
        + value_noise(x * 1.5, z * 1.5, 3) * 0.1
}

/// Column-space coordinates (0.5 = center of the first zone) of a world point.
fn grid_coords(world: &World, x: f32, z: f32) -> (f32, f32) {
    (
        x / COL + world.width as f32 / 2.0,
        z / COL + world.height as f32 / 2.0,
    )
}

fn col_y(world: &World, cx: i32, cz: i32) -> f32 {
    let cx = cx.clamp(0, world.width as i32 - 1) as usize;
    let cz = cz.clamp(0, world.height as i32 - 1) as usize;
    depth_to_y(world.columns[world.col_index(cx, cz)].depth)
}

/// Seafloor height without the bumps.
fn base_height(world: &World, x: f32, z: f32) -> f32 {
    let (gx, gz) = grid_coords(world, x, z);
    let (gx, gz) = (gx - 0.5, gz - 0.5);
    let (ix, iz) = (gx.floor(), gz.floor());
    let (tx, tz) = (smooth(gx - ix), smooth(gz - iz));
    let (ix, iz) = (ix as i32, iz as i32);
    let a = col_y(world, ix, iz);
    let b = col_y(world, ix + 1, iz);
    let c = col_y(world, ix, iz + 1);
    let d = col_y(world, ix + 1, iz + 1);
    let top = a + (b - a) * tx;
    let bot = c + (d - c) * tx;
    top + (bot - top) * tz
}

/// The seafloor height at a world point, the same surface the mesh shows.
pub fn height_at(world: &World, x: f32, z: f32) -> f32 {
    let y = base_height(world, x, z);
    // Bumps grow with depth so the shelf stays smooth sand and the abyss gets lumpy.
    let amp = 0.15 + (-y).min(60.0) * 0.012;
    y + (fbm(x, z) - 0.5) * amp * 2.0
}

fn ground_color(y: f32, slope: f32, x: f32, z: f32, ridge: bool) -> Vec3 {
    let depth_m = -y / crate::view::DEPTH_SCALE;
    let n = fbm(x * 2.0, z * 2.0);
    let sand = rgb(0.86, 0.78, 0.58).lerp(rgb(0.78, 0.7, 0.52), n);
    let silt = rgb(0.52, 0.48, 0.42).lerp(rgb(0.45, 0.42, 0.38), n);
    let ooze = rgb(0.36, 0.37, 0.4).lerp(rgb(0.42, 0.42, 0.44), n);
    let mut c = if depth_m < 250.0 {
        sand.lerp(silt, (depth_m / 250.0).powi(3))
    } else if depth_m < 2000.0 {
        silt.lerp(ooze, (depth_m - 250.0) / 1750.0)
    } else {
        ooze
    };
    if ridge {
        let basalt = rgb(0.2, 0.19, 0.2).lerp(rgb(0.28, 0.24, 0.22), n);
        c = basalt;
    }
    // Steep faces show layered rock.
    if slope > 0.6 {
        let band = ((y * 1.3 + n * 2.0).sin() * 0.5 + 0.5) * 0.25;
        let rock = rgb(0.42, 0.36, 0.32) * (0.75 + band);
        c = c.lerp(rock, ((slope - 0.6) * 1.5).min(1.0));
    }
    // Darken with depth so the abyss reads as deep even in sunlight.
    let dim = 1.0 - 0.2 * (depth_m / 4500.0).min(1.0);
    c * dim
}

/// Columns on the mid-ocean ridge: mid-depth, away from the shelf.
fn is_ridge(world: &World, x: f32, z: f32) -> bool {
    let (gx, gz) = grid_coords(world, x, z);
    let cx = (gx as i32).clamp(0, world.width as i32 - 1) as usize;
    let cz = (gz as i32).clamp(0, world.height as i32 - 1) as usize;
    let d = world.columns[world.col_index(cx, cz)].depth;
    (300.0..3000.0).contains(&d) && cx > world.width / 4
}

/// Zones per seafloor chunk along each axis. The seafloor is one mesh per chunk, so raising
/// the seabed rebuilds a few chunks rather than the whole map, and off-screen chunks are
/// culled.
pub const CHUNK: usize = 16;

/// A rectangle of zones, `x0..x1` by `z0..z1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkRect {
    pub x0: usize,
    pub z0: usize,
    pub x1: usize,
    pub z1: usize,
}

impl ChunkRect {
    /// Does a depth change in zone (x, z) reshape this chunk? Heights blend with the
    /// neighboring zones, so a change reaches one zone past its own.
    pub fn touched_by(&self, x: usize, z: usize) -> bool {
        x + 1 >= self.x0 && x < self.x1 + 1 && z + 1 >= self.z0 && z < self.z1 + 1
    }
}

/// The chunks covering the map.
pub fn chunks(world: &World) -> Vec<ChunkRect> {
    let mut out = Vec::new();
    for z0 in (0..world.height).step_by(CHUNK) {
        for x0 in (0..world.width).step_by(CHUNK) {
            out.push(ChunkRect {
                x0,
                z0,
                x1: (x0 + CHUNK).min(world.width),
                z1: (z0 + CHUNK).min(world.height),
            });
        }
    }
    out
}

/// Build one chunk of seafloor surface, boulders included. Neighboring chunks compute the
/// same heights and colors along their shared edge, so they meet without a seam.
pub fn build_chunk(world: &World, rect: ChunkRect) -> Mesh {
    let mut mb = Mb::new();
    let (hw, hh) = (
        world.width as f32 * COL / 2.0,
        world.height as f32 * COL / 2.0,
    );
    let step = COL / SUB as f32;
    // Grid points of the whole map are (I, J) for I in 0..=width*SUB; this chunk covers
    // I in x0*SUB..=x1*SUB. Local (i, j) = (I - x0*SUB, J - z0*SUB).
    let (gi, gj) = (rect.x0 * SUB, rect.z0 * SUB);
    let (map_nx, map_nz) = (world.width * SUB, world.height * SUB);
    let nx = (rect.x1 - rect.x0) * SUB;
    let nz = (rect.z1 - rect.z0) * SUB;
    let pos = |i: usize, j: usize| Vec2::new(-hw + i as f32 * step, -hh + j as f32 * step);
    // Heights one grid point past the chunk on every side, for slopes at the border.
    let (pi0, pj0) = (gi.saturating_sub(1), gj.saturating_sub(1));
    let (pi1, pj1) = ((gi + nx + 1).min(map_nx), (gj + nz + 1).min(map_nz));
    let pw = pi1 - pi0 + 1;
    let mut heights = vec![0.0f32; pw * (pj1 - pj0 + 1)];
    for j in pj0..=pj1 {
        for i in pi0..=pi1 {
            let p = pos(i, j);
            heights[(j - pj0) * pw + (i - pi0)] = height_at(world, p.x, p.y);
        }
    }
    let hgt = |i: usize, j: usize| heights[(j - pj0) * pw + (i - pi0)];
    let mut ids = vec![0u32; (nx + 1) * (nz + 1)];
    for j in 0..=nz {
        for i in 0..=nx {
            let (gx, gz) = (gi + i, gj + j);
            let p = pos(gx, gz);
            let y = hgt(gx, gz);
            let dx = hgt((gx + 1).min(map_nx), gz) - hgt(gx.saturating_sub(1), gz);
            let dz = hgt(gx, (gz + 1).min(map_nz)) - hgt(gx, gz.saturating_sub(1));
            let slope = (dx * dx + dz * dz).sqrt() / (2.0 * step);
            let c = ground_color(y, slope, p.x, p.y, is_ridge(world, p.x, p.y));
            ids[j * (nx + 1) + i] = mb.vert(Vec3::new(p.x, y, p.y), Paint::new(c), 0.0);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let a = ids[j * (nx + 1) + i];
            let b = ids[j * (nx + 1) + i + 1];
            let c = ids[(j + 1) * (nx + 1) + i + 1];
            let d = ids[(j + 1) * (nx + 1) + i];
            // Alternate the diagonal for a less regular facet pattern.
            if (gi + i + gj + j) % 2 == 0 {
                mb.tri(a, d, c);
                mb.tri(a, c, b);
            } else {
                mb.tri(a, d, b);
                mb.tri(b, d, c);
            }
        }
    }

    // Boulders, denser on slopes and in the deep, seeded per chunk so a rebuild puts them
    // back in the same places.
    let mut rng = Rng(9001 + (rect.z0 * world.width + rect.x0) as u32 * 7919);
    let (lx, lz) = (-hw + rect.x0 as f32 * COL, -hh + rect.z0 as f32 * COL);
    let (ux, uz) = (-hw + rect.x1 as f32 * COL, -hh + rect.z1 as f32 * COL);
    let count = (rect.x1 - rect.x0) * (rect.z1 - rect.z0);
    for _ in 0..count {
        let x = rng.r(lx.max(-hw + 1.0), ux.min(hw - 1.0));
        let z = rng.r(lz.max(-hh + 1.0), uz.min(hh - 1.0));
        let y = height_at(world, x, z);
        if y > -4.0 && rng.f() < 0.85 {
            continue; // keep the shallows mostly sandy
        }
        let s = rng.r(0.2, 0.7) * if y < -20.0 { 1.5 } else { 1.0 };
        let c = jitter(
            ground_color(y, 1.0, x, z, is_ridge(world, x, z)) * 0.85,
            &mut rng,
            0.15,
        );
        let r = Vec3::new(
            s * rng.r(0.8, 1.3),
            s * rng.r(0.4, 0.8),
            s * rng.r(0.8, 1.3),
        );
        mb.with(
            Transform::from_xyz(x, y - r.y * 0.25, z)
                .with_rotation(Quat::from_rotation_y(rng.r(0.0, std::f32::consts::TAU))),
            |mb| mb.blob(Vec3::ZERO, r, 6, 3, Paint::new(c)),
        );
    }
    mb.build()
}

/// The map's cut-away sides: layered sediment and rock down to the base.
pub fn build_edges(world: &World) -> Mesh {
    let mut mb = Mb::new();
    let nx = world.width * SUB;
    let nz = world.height * SUB;
    let (hw, hh) = (
        world.width as f32 * COL / 2.0,
        world.height as f32 * COL / 2.0,
    );
    let step = COL / SUB as f32;
    let pos = |i: usize, j: usize| Vec2::new(-hw + i as f32 * step, -hh + j as f32 * step);
    let hgt = |i: usize, j: usize| {
        let p = pos(i, j);
        height_at(world, p.x, p.y)
    };
    let strata = |y: f32, x: f32| {
        let n = fbm(x * 0.7, y * 3.0);
        let band = (y * 0.45 + n * 1.5).sin() * 0.5 + 0.5;
        let a = rgb(0.32, 0.27, 0.24);
        let b = rgb(0.45, 0.38, 0.32);
        a.lerp(b, band) * (0.6 + 0.4 * ((y - BASE_Y) / -BASE_Y).clamp(0.0, 1.0))
    };
    let mut edge = |pts: Vec<(Vec3, f32)>, outward: Vec3| {
        let rows = 8;
        let mut grid: Vec<Vec<u32>> = Vec::new();
        for &(p, top) in &pts {
            let mut col = Vec::new();
            for r in 0..=rows {
                let t = r as f32 / rows as f32;
                let y = top + (BASE_Y - top) * t;
                let wobble = if r == 0 || r == rows {
                    0.0
                } else {
                    (fbm(p.x + p.z, y) - 0.5) * 0.8
                };
                let v = Vec3::new(p.x, y, p.z) + outward * wobble;
                col.push(mb.vert(v, Paint::new(strata(y, p.x + p.z)), 0.0));
            }
            grid.push(col);
        }
        for k in 0..grid.len() - 1 {
            for r in 0..rows {
                let (a, b, c, d) = (
                    grid[k][r],
                    grid[k + 1][r],
                    grid[k + 1][r + 1],
                    grid[k][r + 1],
                );
                mb.quad(a, b, c, d);
                mb.quad(a, d, c, b);
            }
        }
    };
    edge(
        (0..=nx)
            .map(|i| (pos(i, 0), hgt(i, 0)))
            .map(|(p, y)| (Vec3::new(p.x, 0.0, p.y), y))
            .collect(),
        -Vec3::Z,
    );
    edge(
        (0..=nx)
            .map(|i| (pos(i, nz), hgt(i, nz)))
            .map(|(p, y)| (Vec3::new(p.x, 0.0, p.y), y))
            .collect(),
        Vec3::Z,
    );
    edge(
        (0..=nz)
            .map(|j| (pos(0, j), hgt(0, j)))
            .map(|(p, y)| (Vec3::new(p.x, 0.0, p.y), y))
            .collect(),
        -Vec3::X,
    );
    edge(
        (0..=nz)
            .map(|j| (pos(nx, j), hgt(nx, j)))
            .map(|(p, y)| (Vec3::new(p.x, 0.0, p.y), y))
            .collect(),
        Vec3::X,
    );

    mb.build()
}
