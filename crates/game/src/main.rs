//! Sea Keeper: shape the sea, and life will come.
//!
//! The Bevy app. The ecosystem itself lives in the `sim` crate; this binary drives it
//! on a timer, sends it player commands, and draws it.

// No console window behind the game on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod access;
mod achievements;
mod appenv;
mod art;
mod audio;
mod camera;
mod devshot;
mod gods;
mod i18n;
mod light;
mod moments;
mod profile;
mod saves;
mod settings;
mod sim_plugin;
mod telemetry;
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
    let settings = settings::Settings::load();
    // First, so a crash anywhere after this leaves a report.
    telemetry::crash::install(settings.privacy.crash_reports);
    let window = settings.window();
    App::new()
        .insert_resource(settings)
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: sim_plugin::assets_root(),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    custom_layer: telemetry::crash::log_layer,
                    ..default()
                }),
        )
        .init_state::<AppState>()
        .insert_resource(ClearColor(Color::srgb(0.02, 0.06, 0.12)))
        .add_plugins((
            i18n::I18nPlugin,
            sim_plugin::SimPlugin,
            moments::MomentsPlugin,
            profile::ProfilePlugin,
            achievements::AchievementsPlugin,
            camera::CameraPlugin,
            view::ViewPlugin,
            ui::UiPlugin,
            audio::AudioFxPlugin,
            gods::GodsPlugin,
            settings::SettingsPlugin,
            access::AccessPlugin,
            telemetry::TelemetryPlugin,
            devshot::DevShotPlugin,
            devshot::BenchPlugin,
        ))
        .run();
}
