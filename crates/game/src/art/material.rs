//! `SeaMaterial`: StandardMaterial plus procedural motion, glow and caustics (see `sea.wesl`).

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

pub type SeaMaterial = ExtendedMaterial<StandardMaterial, SeaExt>;

pub const SHADER: &str = "embedded://sea_keeper/art/sea.wesl";

/// How a mesh moves. Uses the body coordinate the mesh builder writes into uv.y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Still,
    /// Side-to-side wave from head (uv.y = 0) to tail (uv.y = 1). `stiff` is how much the head moves.
    Swim {
        amp: f32,
        speed: f32,
        k: f32,
        stiff: f32,
    },
    /// Up-and-down wave from head to tail, for whales and dolphins, whose flukes beat
    /// vertically. Same knobs as `Swim`.
    Fluke {
        amp: f32,
        speed: f32,
        k: f32,
        stiff: f32,
    },
    /// Bends with height (uv.y = 0 at the base): kelp, plumes, light shafts.
    Sway {
        amp: f32,
        speed: f32,
        k: f32,
    },
    /// Jelly bell (uv.y 0..0.5) and trailing tentacles (0.5..1).
    Pulse {
        amp: f32,
        speed: f32,
        k: f32,
    },
    /// Arms lift and fall with distance from the center (uv.y = 0 center, 1 tip).
    /// `lobes` = 0 makes every arm move together (flippers), 2 or more makes a ripple round the body.
    Arms {
        amp: f32,
        speed: f32,
        k: f32,
        lobes: f32,
    },
    /// Particles fall and wrap inside `height` (uv.y = rest height).
    Snow {
        speed: f32,
        height: f32,
        drift: f32,
    },
}

#[derive(ShaderType, Clone, Copy, Debug, Default, Reflect)]
pub struct SeaParams {
    pub motion: Vec4,
    pub extra: Vec4,
    pub glow: Vec4,
    /// Picked-species highlight: rgb rim color (linear), w strength (0 = off). Set by
    /// `view::highlight`.
    pub mark: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct SeaExt {
    #[uniform(100)]
    pub params: SeaParams,
}

impl SeaExt {
    pub fn new(motion: Motion) -> SeaExt {
        let (m, x) = match motion {
            Motion::Still => (Vec4::ZERO, Vec4::ZERO),
            Motion::Swim {
                amp,
                speed,
                k,
                stiff,
            } => (
                Vec4::new(1.0, amp, speed, k),
                Vec4::new(stiff, 0.0, 0.0, 0.0),
            ),
            Motion::Fluke {
                amp,
                speed,
                k,
                stiff,
            } => (
                Vec4::new(6.0, amp, speed, k),
                Vec4::new(stiff, 0.0, 0.0, 0.0),
            ),
            Motion::Sway { amp, speed, k } => (Vec4::new(2.0, amp, speed, k), Vec4::ZERO),
            Motion::Pulse { amp, speed, k } => (Vec4::new(3.0, amp, speed, k), Vec4::ZERO),
            Motion::Arms {
                amp,
                speed,
                k,
                lobes,
            } => (
                Vec4::new(4.0, amp, speed, k),
                Vec4::new(0.0, lobes, 0.0, 0.0),
            ),
            Motion::Snow {
                speed,
                height,
                drift,
            } => (
                Vec4::new(5.0, drift, speed, 0.0),
                Vec4::new(0.0, height, 0.0, 0.0),
            ),
        };
        SeaExt {
            params: SeaParams {
                motion: m,
                extra: x,
                glow: Vec4::ZERO,
                mark: Vec4::ZERO,
            },
        }
    }
    /// Bioluminescent color for vertices with a glow mask, and how much it flickers (0..1).
    pub fn with_glow(mut self, color: LinearRgba, flicker: f32) -> SeaExt {
        self.params.glow = Vec4::new(color.red, color.green, color.blue, flicker);
        self
    }
    /// Sunlight caustics, strongest in the shallows.
    pub fn with_caustics(mut self, strength: f32) -> SeaExt {
        self.params.extra.z = strength;
        self
    }
}

impl MaterialExtension for SeaExt {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// A vertex-colored base material: the mesh carries the colors, this sets the finish.
pub fn base(alpha: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, alpha),
        perceptual_roughness: roughness,
        reflectance: 0.3,
        alpha_mode: if alpha < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

pub fn sea(
    materials: &mut Assets<SeaMaterial>,
    base: StandardMaterial,
    ext: SeaExt,
) -> Handle<SeaMaterial> {
    materials.add(ExtendedMaterial {
        base,
        extension: ext,
    })
}
