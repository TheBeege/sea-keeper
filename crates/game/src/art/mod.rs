//! Procedural art: every creature, the seafloor and the scenery are built in code at startup.
//! No model or texture files. See `species.rs` for one recipe per species.

pub mod material;
pub mod meshgen;
pub mod parts;
pub mod scenery;
pub mod species;
pub mod terrain;

use bevy::asset::embedded_asset;
use bevy::prelude::*;
pub use material::{Motion, SeaExt, SeaMaterial};
pub use species::Habit;

pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sea.wesl");
        app.add_plugins(MaterialPlugin::<SeaMaterial>::default());
    }
}

/// Meshes, material and placement for one species.
#[derive(Clone)]
pub struct Look {
    pub variants: Vec<Handle<Mesh>>,
    pub material: Handle<SeaMaterial>,
    pub habit: Habit,
    /// Natural height of tall growths (0 for everything else).
    pub height: f32,
    /// Most models shown in one zone and band.
    pub crowd: usize,
}

pub fn species_look(
    id: &str,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SeaMaterial>,
) -> Option<Look> {
    let r = species::recipe(id)?;
    let mut ext = SeaExt::new(r.motion);
    if let Some((c, f)) = r.glow {
        ext = ext.with_glow(c, f);
    }
    let base = material::base(if r.translucent { 0.99 } else { 1.0 }, r.roughness);
    Some(Look {
        variants: r.variants.into_iter().map(|m| meshes.add(m)).collect(),
        material: material::sea(materials, base, ext),
        habit: r.habit,
        height: r.height,
        crowd: r.crowd,
    })
}
