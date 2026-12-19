//! Sea Keeper: shape the sea, and life will come.
//!
//! The Bevy app. The ecosystem itself lives in the `sim` crate; this crate drives it
//! on a timer, sends it player commands, and draws it.
//!
//! The game is a library so phones can load it: Android loads it as a shared library and iOS
//! links it into an app. On desktop, `main.rs` just calls [`main`].

mod access;
mod achievements;
mod app_icon;
mod appenv;
mod art;
mod audio;
mod camera;
mod challenge;
mod devshot;
mod doing;
mod flow_view;
mod gamepad;
mod gods;
mod graphics;
mod i18n;
mod light;
mod mobile;
mod mods;
mod moments;
mod music;
mod photo;
mod power_area;
mod profile;
mod saves;
mod scouts;
mod settings;
mod sim_plugin;
mod steam;
mod telemetry;
mod touch;
mod triton;
mod ui;
mod update;
mod view;
mod wander_view;

use bevy::prelude::*;

/// Top-level app state.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
}

/// Start the game. On Android `#[bevy_main]` also generates the `android_main` entry point.
#[bevy_main]
pub fn main() {
    // A copy of the game that finishes installing an update (see update::install).
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args
        .first()
        .is_some_and(|a| a == update::install::HELPER_ARG)
    {
        std::process::exit(update::install::run_helper(&args[1..]));
    }
    mobile::prepare();
    // Before anything else that might take a while: a Steam build started outside Steam
    // restarts through Steam here.
    steam::boot();
    let settings = settings::Settings::load();
    // First, so a crash anywhere after this leaves a report.
    telemetry::crash::install(settings.privacy.crash_reports);
    // Before anything reads game data, translations or assets.
    mods::init(&settings);
    let window = settings.window();
    let wgpu = graphics::wgpu_settings(&settings.graphics);
    let mut app = App::new();
    // Mod folders become asset sources, which must exist before the asset plugin is built.
    mods::register_sources(&mut app);
    app.insert_resource(settings)
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                .set(bevy::render::RenderPlugin {
                    render_creation: wgpu.into(),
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
            graphics::GraphicsPlugin,
            (view::ViewPlugin, flow_view::FlowViewPlugin),
            (ui::UiPlugin, photo::PhotoPlugin),
            (audio::AudioFxPlugin, music::MusicPlugin),
            (
                gods::GodsPlugin,
                power_area::PowerAreaPlugin,
                wander_view::WanderViewPlugin,
                scouts::ScoutsPlugin,
            ),
            settings::SettingsPlugin,
            access::AccessPlugin,
            devshot::DevShotPlugin,
            devshot::BenchPlugin,
        ))
        .add_plugins(telemetry::TelemetryPlugin)
        .add_plugins((
            update::UpdatePlugin,
            gamepad::GamepadPlugin,
            challenge::ChallengePlugin,
            mods::ModsPlugin,
            steam::SteamPlugin,
            touch::TouchPlugin,
            app_icon::AppIconPlugin,
        ))
        .run();
}
