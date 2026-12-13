//! A small mesh builder for low-poly, vertex-colored creatures and scenery.
//!
//! Every vertex carries a color, a glow mask (uv.x) and a body coordinate (uv.y) that the sea
//! shader uses to animate it. Meshes come out flat-shaded for a faceted, stylized look.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Vertex paint: linear-ish RGB in 0..1, glow mask, body coordinate.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub rgb: Vec3,
    pub alpha: f32,
    pub glow: f32,
}

impl Paint {
    pub fn new(rgb: Vec3) -> Paint {
        Paint {
            rgb,
            alpha: 1.0,
            glow: 0.0,
        }
    }
    pub fn glowing(rgb: Vec3, glow: f32) -> Paint {
        Paint {
            rgb,
            alpha: 1.0,
            glow,
        }
    }
    pub fn alpha(mut self, a: f32) -> Paint {
        self.alpha = a;
        self
    }
}

/// sRGB hex-ish helper: `rgb(0.9, 0.2, 0.1)`.
pub fn rgb(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

/// Cheap deterministic hash in 0..1.
pub fn h1(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Seeded random stream for scattering parts.
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(1);
        h1(self.0.wrapping_mul(7919))
    }
    /// Uniform in a..b.
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Shift a color's brightness a little at random, for hand-made unevenness.
pub fn jitter(c: Vec3, rng: &mut Rng, amount: f32) -> Vec3 {
    (c * (1.0 + rng.r(-amount, amount))).clamp(Vec3::ZERO, Vec3::ONE)
}

#[derive(Default, Clone)]
pub struct Mb {
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
    idx: Vec<u32>,
    /// Transform applied to everything added (set with `with`).
    xf: Mat4,
    /// Added to the body coordinate of everything added.
    body_offset: f32,
    body_scale: f32,
}

impl Mb {
    pub fn new() -> Mb {
        Mb {
            xf: Mat4::IDENTITY,
            body_scale: 1.0,
            ..default()
        }
    }

    pub fn vert(&mut self, p: Vec3, paint: Paint, body: f32) -> u32 {
        let p = self.xf.transform_point3(p);
        self.pos.push(p.into());
        // Colors go through as linear values so the palette below reads as sRGB-ish intent.
        let c = Color::srgb(paint.rgb.x, paint.rgb.y, paint.rgb.z).to_linear();
        self.col.push([c.red, c.green, c.blue, paint.alpha]);
        self.uv
            .push([paint.glow, self.body_offset + body * self.body_scale]);
        (self.pos.len() - 1) as u32
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend_from_slice(&[a, b, c]);
    }

    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// Run `f` with an extra transform (and body-coordinate remap) applied to what it adds.
    pub fn with(&mut self, xf: Transform, f: impl FnOnce(&mut Mb)) {
        self.with_body(xf, 0.0, 1.0, f)
    }

    pub fn with_body(&mut self, xf: Transform, offset: f32, scale: f32, f: impl FnOnce(&mut Mb)) {
        let (old_xf, old_o, old_s) = (self.xf, self.body_offset, self.body_scale);
        self.xf = old_xf * xf.to_matrix();
        self.body_offset = old_o + offset * old_s;
        self.body_scale = old_s * scale;
        f(self);
        self.xf = old_xf;
        self.body_offset = old_o;
        self.body_scale = old_s;
    }

    /// A tube through rings. Each ring: center, the frame's side and up axes scaled by radii.
    /// `paint(u, a)` gets u in 0..1 along the rings and the angle around (0 = up).
    /// Caps both ends with fans when `cap` is set.
    pub fn rings(
        &mut self,
        rings: &[(Vec3, Vec3, Vec3)],
        segs: usize,
        cap: bool,
        mut paint: impl FnMut(f32, f32) -> Paint,
        mut body: impl FnMut(f32) -> f32,
    ) {
        let n = rings.len();
        let base = self.pos.len() as u32;
        for (i, &(c, side, up)) in rings.iter().enumerate() {
            let u = i as f32 / (n - 1).max(1) as f32;
            for s in 0..segs {
                let a = s as f32 / segs as f32 * TAU;
                let p = c + side * a.sin() + up * a.cos();
                let paint = paint(u, a);
                let b = body(u);
                self.vert(p, paint, b);
            }
        }
        let segs32 = segs as u32;
        for i in 0..(n - 1) as u32 {
            for s in 0..segs32 {
                let a = base + i * segs32 + s;
                let b = base + i * segs32 + (s + 1) % segs32;
                let c = a + segs32;
                let d = b + segs32;
                self.quad(a, c, d, b);
            }
        }
        if cap {
            for (end, u) in [(0usize, 0.0f32), (n - 1, 1.0)] {
                let c = rings[end].0;
                let ci = self.vert(c, paint(u, 0.0), body(u));
                let r0 = base + (end as u32) * segs32;
                for s in 0..segs32 {
                    let a = r0 + s;
                    let b = r0 + (s + 1) % segs32;
                    if end == 0 {
                        self.tri(ci, b, a);
                    } else {
                        self.tri(ci, a, b);
                    }
                }
            }
        }
    }

    /// Surface of revolution around +Y. `profile` is (y, radius) from bottom to top.
    pub fn lathe(
        &mut self,
        profile: &[(f32, f32)],
        segs: usize,
        cap: bool,
        paint: impl FnMut(f32, f32) -> Paint,
        body: impl FnMut(f32) -> f32,
    ) {
        let rings: Vec<_> = profile
            .iter()
            .map(|&(y, r)| (Vec3::Y * y, Vec3::X * r, Vec3::Z * r))
            .collect();
        self.rings(&rings, segs, cap, paint, body);
    }

    /// Ellipsoid centered at `c`.
    pub fn blob(&mut self, c: Vec3, r: Vec3, segs: usize, stacks: usize, paint: Paint) {
        let rings: Vec<_> = (0..=stacks)
            .map(|i| {
                let t = i as f32 / stacks as f32;
                let a = -PI / 2.0 + t * PI;
                let rr = a.cos().max(0.0001);
                (
                    c + Vec3::Y * a.sin() * r.y,
                    Vec3::X * rr * r.x,
                    Vec3::Z * rr * r.z,
                )
            })
            .collect();
        self.rings(&rings, segs, false, |_, _| paint, |_| 0.0);
    }

    /// Ellipsoid with a paint function by (height 0..1, angle).
    pub fn blob_painted(
        &mut self,
        c: Vec3,
        r: Vec3,
        segs: usize,
        stacks: usize,
        paint: impl FnMut(f32, f32) -> Paint,
        body: f32,
    ) {
        let rings: Vec<_> = (0..=stacks)
            .map(|i| {
                let t = i as f32 / stacks as f32;
                let a = -PI / 2.0 + t * PI;
                let rr = a.cos().max(0.0001);
                (
                    c + Vec3::Y * a.sin() * r.y,
                    Vec3::X * rr * r.x,
                    Vec3::Z * rr * r.z,
                )
            })
            .collect();
        self.rings(&rings, segs, false, paint, |_| body);
    }

    /// Tube along a path with a radius per point (parallel-transport frames).
    pub fn tube(
        &mut self,
        path: &[Vec3],
        radius: impl Fn(f32) -> f32,
        segs: usize,
        cap: bool,
        paint: impl FnMut(f32, f32) -> Paint,
        body: impl FnMut(f32) -> f32,
    ) {
        let n = path.len();
        let mut rings = Vec::with_capacity(n);
        let mut up = {
            let d = (path[1] - path[0]).normalize_or(Vec3::Y);
            let ref_axis = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            d.cross(ref_axis).cross(d).normalize()
        };
        for i in 0..n {
            let d = if i == 0 {
                path[1] - path[0]
            } else if i == n - 1 {
                path[n - 1] - path[n - 2]
            } else {
                path[i + 1] - path[i - 1]
            }
            .normalize_or(Vec3::Y);
            up = (up - d * up.dot(d)).normalize_or(Vec3::X);
            let side = d.cross(up);
            let r = radius(i as f32 / (n - 1) as f32);
            rings.push((path[i], side * r, up * r));
        }
        self.rings(&rings, segs, cap, paint, body);
    }

    /// Flat polygon (fan from the first point), both sides.
    pub fn fan(
        &mut self,
        pts: &[Vec3],
        paint: impl Fn(usize) -> Paint,
        body: impl Fn(Vec3) -> f32,
    ) {
        let ids: Vec<u32> = pts
            .iter()
            .enumerate()
            .map(|(i, &p)| self.vert(p, paint(i), body(p)))
            .collect();
        for i in 1..ids.len() - 1 {
            self.tri(ids[0], ids[i], ids[i + 1]);
            self.tri(ids[0], ids[i + 1], ids[i]);
        }
    }

    /// A ribbon between two polylines (both sides): fins along a body, kelp blades, sheets.
    pub fn ribbon(
        &mut self,
        a: &[Vec3],
        b: &[Vec3],
        paint: impl Fn(f32, f32) -> Paint,
        body: impl Fn(f32) -> f32,
    ) {
        let n = a.len();
        let base = self.pos.len() as u32;
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            self.vert(a[i], paint(u, 0.0), body(u));
            self.vert(b[i], paint(u, 1.0), body(u));
        }
        for i in 0..(n - 1) as u32 {
            let (a0, b0, a1, b1) = (
                base + 2 * i,
                base + 2 * i + 1,
                base + 2 * i + 2,
                base + 2 * i + 3,
            );
            self.quad(a0, a1, b1, b0);
            self.quad(a0, b0, b1, a1);
        }
    }

    /// A cone spike from `base` toward `tip`.
    pub fn spike(&mut self, base: Vec3, tip: Vec3, r: f32, segs: usize, paint: Paint, body: f32) {
        self.tube(
            &[base, tip],
            |u| r * (1.0 - u),
            segs,
            false,
            |_, _| paint,
            |_| body,
        );
    }

    /// Finish as a flat-shaded mesh.
    pub fn build(self) -> Mesh {
        self.finish(true)
    }

    /// Finish as a smooth-shaded mesh (jellies, salps).
    pub fn build_smooth(self) -> Mesh {
        self.finish(false)
    }

    fn finish(self, flat: bool) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh.insert_indices(Indices::U32(self.idx));
        if flat {
            mesh.duplicate_vertices();
            mesh.compute_flat_normals();
        } else {
            mesh.compute_smooth_normals();
        }
        mesh
    }
}
