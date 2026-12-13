//! Hiding the HUD, and fitting the side panels to the screen.
//!
//! The eye button in the top bar (or its key, H by default) hides every part of the HUD, for
//! screenshots or just to watch the sea. Camera input (dragging, the wheel, the pan and turn
//! keys) leaves it hidden; any other click, key or tap brings it back. A click that brings it
//! back does nothing else, so it never picks a zone or fires an aimed power by accident.
//!
//! A game also starts with both side panels folded when the screen is too narrow for them and
//! a useful view of the sea (phones, small windows).

use super::hud::{DRAWER_W, LEFT_W, SIDE};
use super::theme::{INK, PANEL, text};
use super::{HudRoot, UiAction, UiState};
use crate::AppState;
use crate::i18n::t;
use crate::settings::{Action, SettingsScreen};
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bevy::window::PrimaryWindow;

/// How long the "HUD hidden" hint stays up, in seconds.
const HINT_SECS: f32 = 2.5;
/// Width of sea to keep between the two panels before they start folded.
const MIN_SEA_W: f32 = 480.0;

#[derive(Resource, Default)]
pub struct HudHidden {
    pub hidden: bool,
    /// The HUD came back this frame: the input that woke it does nothing else.
    woke: bool,
    /// Another mode (such as a photo mode) owns hiding: input doesn't bring the HUD back and
    /// the hide key does nothing until it lets go.
    pub held: bool,
}

impl HudHidden {
    /// True while hidden, and on the frame it comes back.
    pub fn blocks_input(&self) -> bool {
        self.hidden || self.woke
    }

    pub fn hide(&mut self) {
        self.hidden = true;
    }

    pub fn show(&mut self) {
        if self.hidden {
            self.hidden = false;
            self.woke = true;
        }
    }
}

/// The short note shown after hiding.
#[derive(Component)]
struct HideHint(f32);

pub struct HidePlugin;

impl Plugin for HidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudHidden>()
            .add_observer(on_hide_button)
            .add_systems(
                PreUpdate,
                wake_on_input
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                (hide_key, apply_hidden, fade_hint)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(AppState::Playing), (reset, fit_panels))
            .add_systems(OnExit(AppState::Playing), reset);
    }
}

fn reset(mut hidden: ResMut<HudHidden>) {
    *hidden = HudHidden::default();
}

/// Fold both side panels when the screen can't fit them with some sea in between.
fn fit_panels(
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut ui: ResMut<UiState>,
) {
    let Ok(w) = windows.single() else { return };
    let width = w.width() / scale.0.max(0.1);
    if width < LEFT_W + DRAWER_W + 2.0 * SIDE + MIN_SEA_W {
        ui.log_open = false;
        ui.drawer_open = false;
    }
}

fn on_hide_button(
    ev: On<Activate>,
    actions: Query<&UiAction>,
    mut hidden: ResMut<HudHidden>,
    mut commands: Commands,
) {
    if actions.get(ev.entity) == Ok(&UiAction::HideHud) {
        hidden.hide();
        spawn_hint(&mut commands);
    }
}

/// The hide key toggles.
fn hide_key(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    settings: Res<crate::settings::Settings>,
    screen: Res<SettingsScreen>,
    mut hidden: ResMut<HudHidden>,
    mut commands: Commands,
) {
    if hidden.held || screen.open || !settings.just_pressed(&keys, &pads, Action::HideHud) {
        return;
    }
    if hidden.hidden {
        hidden.show();
    } else if !hidden.woke {
        hidden.hide();
        spawn_hint(&mut commands);
    }
}

/// Keys that move the camera, or that are only half of a shortcut (including the system's own
/// screenshot keys), don't bring the HUD back.
fn keeps_hidden(key: KeyCode, settings: &crate::settings::Settings) -> bool {
    const CAMERA: [Action; 9] = [
        Action::PanForward,
        Action::PanBack,
        Action::PanLeft,
        Action::PanRight,
        Action::Rise,
        Action::Sink,
        Action::TurnLeft,
        Action::TurnRight,
        Action::CenterZone,
    ];
    matches!(
        key,
        KeyCode::ShiftLeft
            | KeyCode::ShiftRight
            | KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::AltLeft
            | KeyCode::AltRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
            | KeyCode::Meta
            | KeyCode::Fn
            | KeyCode::PrintScreen
    ) || settings.bindings.key(Action::HideHud) == Some(key)
        || CAMERA
            .iter()
            .any(|a| settings.bindings.key(*a) == Some(key))
}

fn wake_on_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    settings: Res<crate::settings::Settings>,
    mut hidden: ResMut<HudHidden>,
) {
    hidden.woke = false;
    if !hidden.hidden || hidden.held {
        return;
    }
    let key = keys
        .get_just_pressed()
        .any(|k| !keeps_hidden(*k, &settings));
    // Right and middle drag turn and pan the camera.
    let click = mouse.just_pressed(MouseButton::Left)
        || mouse.just_pressed(MouseButton::Back)
        || mouse.just_pressed(MouseButton::Forward);
    // A tap: a touch that ends close to where it began (a drag moves the camera).
    let tap = touches
        .iter_just_released()
        .any(|t| t.distance().length() < 12.0);
    if key || click || tap {
        hidden.show();
    }
}

/// Keep every part of the HUD hidden or shown, including parts rebuilt while hidden.
fn apply_hidden(hidden: Res<HudHidden>, mut q: Query<&mut Visibility, With<HudRoot>>) {
    let want = if hidden.hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut v in &mut q {
        if *v != want {
            *v = want;
        }
    }
}

fn spawn_hint(commands: &mut Commands) {
    commands.spawn((
        HideHint(0.0),
        DespawnOnExit(AppState::Playing),
        GlobalZIndex(60),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                padding: UiRect::axes(px(14), px(8)),
                border_radius: BorderRadius::all(px(999)),
                ..default()
            },
            BackgroundColor(PANEL),
            children![text(t("hud-hidden-hint"), 13.0, INK)],
        )],
    ));
}

/// Fade the hint out, and drop it early if the HUD comes back.
fn fade_hint(
    mut commands: Commands,
    time: Res<Time>,
    hidden: Res<HudHidden>,
    mut hints: Query<(Entity, &mut HideHint, &Children)>,
    mut bgs: Query<(&mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
) {
    for (e, mut hint, kids) in &mut hints {
        hint.0 += time.delta_secs();
        if !hidden.hidden || hint.0 >= HINT_SECS {
            commands.entity(e).despawn();
            continue;
        }
        // Full for the first half, then fade.
        let a = (2.0 * (1.0 - hint.0 / HINT_SECS)).min(1.0);
        for kid in kids {
            if let Ok((mut bg, inner)) = bgs.get_mut(*kid) {
                bg.0 = PANEL.with_alpha(PANEL.alpha() * a);
                for t in inner {
                    if let Ok(mut c) = texts.get_mut(*t) {
                        c.0 = INK.with_alpha(a);
                    }
                }
            }
        }
    }
}
