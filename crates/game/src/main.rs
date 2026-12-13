//! Poseidon: shape the sea, and life will come.
//!
//! The Bevy app. The ecosystem itself lives in the `sim` crate; this binary drives it
//! on a timer, sends it player commands, and draws it.

// No console window behind the game on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod audio;
mod camera;
mod devshot;
mod i18n;
mod sim_plugin;
mod triton;
mod ui;
mod view;

use bevy::prelude::*;

/// Top-level app state.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
}

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Poseidon".into(),
                        resolution: (1600, 900).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: sim_plugin::assets_root(),
                    ..default()
                }),
        )
        .init_state::<AppState>()
        .insert_resource(ClearColor(Color::srgb(0.02, 0.06, 0.12)))
        .add_plugins((
            i18n::I18nPlugin,
            sim_plugin::SimPlugin,
            camera::CameraPlugin,
            view::ViewPlugin,
            ui::UiPlugin,
            audio::AudioFxPlugin,
            devshot::DevShotPlugin,
            devshot::BenchPlugin,
        ))
        .run();
}
