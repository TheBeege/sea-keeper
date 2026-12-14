//! Asking the player: the first-launch question on the title screen, and Settings > Privacy.
//!
//! The question only appears in a build that has a crash or statistics service, and only asks
//! about the services it has. Both answers start at "no"; closing it with "No thanks" or
//! "Continue" without turning anything on sends nothing, ever.

use super::{Backends, Telemetry};
use crate::AppState;
use crate::i18n::{CurrentLang, font, t};
use crate::settings::{
    Flag, LABEL_W, PANEL_W, Settings, SettingsAction, SettingsScreen, label, row, settings_button,
    toggle_row,
};
use crate::ui::theme::{ButtonLook, CARD, INK, ON_ACCENT, QUIET, TEAL, button_base, heading, text};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

pub struct ConsentPlugin;

impl Plugin for ConsentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Draft>()
            .add_systems(Update, show_prompt.run_if(in_state(AppState::Menu)))
            .add_systems(OnExit(AppState::Menu), hide_prompt)
            .add_observer(on_consent_activate)
            .add_observer(on_privacy_activate);
    }
}

/// The answers on the open question, before "Continue".
#[derive(Resource, Default)]
struct Draft {
    crash: bool,
    analytics: bool,
}

#[derive(Component)]
struct PromptRoot;

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum ConsentAction {
    ToggleCrash,
    ToggleAnalytics,
    Continue,
    NoThanks,
}

/// Build, rebuild or remove the question as the answers change.
#[allow(clippy::too_many_arguments)]
fn show_prompt(
    mut commands: Commands,
    settings: Res<Settings>,
    telemetry: Res<Telemetry>,
    draft: Res<Draft>,
    lang: Res<CurrentLang>,
    screen: Res<SettingsScreen>,
    roots: Query<Entity, With<PromptRoot>>,
) {
    let (crash, analytics) = telemetry.0.unasked(&settings.privacy);
    let want = (crash || analytics) && !screen.open;
    let have = !roots.is_empty();
    if want == have && !(have && (draft.is_changed() || lang.is_changed())) {
        return;
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
    if !want {
        return;
    }
    commands
        .spawn((
            PromptRoot,
            crate::ui::theme::BlocksWorld,
            GlobalZIndex(95),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    padding: UiRect::all(px(28)),
                    width: px(640),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.02, 0.05, 0.1)),
                BorderColor::all(Color::srgba(0.55, 0.78, 1.0, 0.2)),
            ))
            .with_children(|p| {
                p.spawn(heading(t("consent-title"), 24.0, INK));
                p.spawn(text(t("consent-intro"), 15.0, INK));
                if crash {
                    choice(
                        p,
                        ConsentAction::ToggleCrash,
                        "consent-crash",
                        "consent-crash-desc",
                        draft.crash,
                    );
                }
                if analytics {
                    choice(
                        p,
                        ConsentAction::ToggleAnalytics,
                        "consent-analytics",
                        "consent-analytics-desc",
                        draft.analytics,
                    );
                }
                p.spawn(text(t("consent-note"), 13.0, QUIET));
                p.spawn(Node {
                    column_gap: px(10),
                    justify_content: JustifyContent::FlexEnd,
                    margin: UiRect::top(px(6)),
                    ..default()
                })
                .with_children(|f| {
                    f.spawn(button_base(
                        ConsentAction::NoThanks,
                        ButtonLook::OUTLINE,
                        crate::ui::theme::row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(text(t("consent-no-thanks"), 15.0, INK));
                    });
                    f.spawn(button_base(
                        ConsentAction::Continue,
                        ButtonLook::PRIMARY,
                        crate::ui::theme::row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(heading(t("consent-continue"), 15.0, ON_ACCENT));
                    });
                });
            });
        });
}

/// One yes/no choice: the whole card is the switch.
fn choice(p: &mut ChildSpawnerCommands, action: ConsentAction, title: &str, desc: &str, on: bool) {
    let look = if on {
        ButtonLook {
            normal: Color::srgba(0.31, 0.82, 0.773, 0.16),
            border: TEAL,
            ..ButtonLook::CARD
        }
    } else {
        ButtonLook {
            normal: CARD,
            ..ButtonLook::CARD
        }
    };
    p.spawn(button_base(
        action,
        look,
        Node {
            padding: UiRect::all(px(14)),
            column_gap: px(14),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
    ))
    .with_children(|c| {
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_grow: 1.0,
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|col| {
            col.spawn(heading(t(title), 16.0, INK));
            col.spawn(text(t(desc), 13.0, QUIET));
        });
        let (word, color) = if on {
            (t("consent-yes"), TEAL)
        } else {
            (t("consent-no"), QUIET)
        };
        c.spawn((
            Node {
                min_width: px(64),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(10), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BorderColor::all(color),
        ))
        .with_children(|chip| {
            chip.spawn(heading(word, 13.0, color));
        });
    });
}

fn hide_prompt(mut commands: Commands, roots: Query<Entity, With<PromptRoot>>) {
    for e in &roots {
        commands.entity(e).despawn();
    }
}

fn on_consent_activate(
    ev: On<Activate>,
    actions: Query<&ConsentAction>,
    mut draft: ResMut<Draft>,
    mut settings: ResMut<Settings>,
    telemetry: Res<Telemetry>,
) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    match action {
        ConsentAction::ToggleCrash => draft.crash = !draft.crash,
        ConsentAction::ToggleAnalytics => draft.analytics = !draft.analytics,
        ConsentAction::Continue | ConsentAction::NoThanks => {
            let yes = *action == ConsentAction::Continue;
            let (crash, analytics) = telemetry.0.unasked(&settings.privacy);
            let p = &mut settings.privacy;
            if crash {
                p.crash_asked = true;
                p.crash_reports = yes && draft.crash;
            }
            if analytics {
                p.analytics_asked = true;
                p.analytics = yes && draft.analytics;
            }
            *draft = Draft::default();
        }
    }
}

/// Settings > Privacy.
pub fn privacy_page(b: &mut ChildSpawnerCommands, s: &Settings, backends: &Backends) {
    let quiet = |b: &mut ChildSpawnerCommands, id: &str, top: f32| {
        b.spawn((
            Text::new(t(id)),
            font(13.0),
            TextColor(QUIET),
            Node {
                margin: UiRect::new(px(0), px(0), px(top), px(6)),
                max_width: px(PANEL_W - 60.0),
                ..default()
            },
        ));
    };
    quiet(b, "privacy-intro", 0.0);
    let not_set_up = |b: &mut ChildSpawnerCommands, id: &str| {
        b.spawn(row()).with_children(|r| {
            r.spawn(label(id));
            r.spawn((
                Text::new(t("privacy-not-set-up")),
                font(14.0),
                TextColor(QUIET),
            ));
        });
    };
    if backends.crash.is_some() {
        toggle_row(
            b,
            "privacy-crash",
            Flag::CrashReports,
            s.privacy.crash_reports,
        );
    } else {
        not_set_up(b, "privacy-crash");
    }
    quiet(b, "privacy-crash-desc", 0.0);
    if backends.analytics.is_some() {
        toggle_row(b, "privacy-analytics", Flag::Analytics, s.privacy.analytics);
    } else {
        not_set_up(b, "privacy-analytics");
    }
    quiet(b, "privacy-analytics-desc", 0.0);
    b.spawn(Node {
        column_gap: px(10),
        margin: UiRect::top(px(6)),
        ..default()
    })
    .with_children(|r| {
        r.spawn(settings_button(
            SettingsAction::OpenCrashFolder,
            t("privacy-open-folder"),
            LABEL_W,
        ));
        if backends.analytics.is_some() {
            r.spawn(settings_button(
                SettingsAction::ResetAnalyticsId,
                t("privacy-reset-id"),
                LABEL_W,
            ));
        }
    });
    b.spawn((
        Text::new(format!(
            "{}\n{}",
            t("privacy-crash-where"),
            super::crash::crash_dir().display()
        )),
        font(12.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::top(px(12)),
            ..default()
        },
    ));
}

fn on_privacy_activate(
    ev: On<Activate>,
    actions: Query<&SettingsAction>,
    mut analytics: ResMut<super::analytics::Analytics>,
) {
    match actions.get(ev.entity) {
        Ok(SettingsAction::OpenCrashFolder) => open_folder(&super::crash::crash_dir()),
        Ok(SettingsAction::ResetAnalyticsId) => analytics.reset_id(),
        _ => {}
    }
}

/// Show a folder in the system's file manager, making it first so there is something to show.
pub(crate) fn open_folder(dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(e) = std::process::Command::new(program).arg(dir).spawn() {
        warn!("could not open {}: {e}", dir.display());
    }
}
