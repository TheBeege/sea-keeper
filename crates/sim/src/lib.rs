//! Sea Keeper ocean simulation: a headless, deterministic ecosystem model.
//!
//! See the technical design doc for the math and rules. This crate must never depend on Bevy.

pub mod achievements;
pub mod challenge;
pub mod data;
pub mod defs;
pub mod diag;
pub mod endgame;
pub mod engine;
pub mod flow;
pub mod gazette;
pub mod goals;
pub mod gods;
pub mod history;
pub mod mods;
mod rules;
mod tick;
pub mod wander;
pub mod world;

pub use defs::*;
pub use diag::{Cause, Need, Report};
pub use engine::*;
pub use rules::{Wait, Waiting};
pub use world::{SEAFLOOR, SLOTS, World};
