//! Controller support.
//!
//! A controller drives an on-screen cursor that acts exactly like the mouse: the stick moves
//! it, A clicks, and the other stick scrolls whatever panel it is over. It does this by
//! sending the same window messages the mouse does, so every button, drawer, menu and the
//! settings screen work with a controller without knowing about it, and powers aim where the
//! cursor points. B (and Start) act as Esc.
//!
//! In a game the other stick pans the camera, the triggers zoom, and the remaining buttons
//! run actions through [`PadBindings`], which the player can change on the Controls page.
//! Button names follow the Xbox layout (A = Cross, B = Circle, X = Square, Y = Triangle).

use crate::AppState;
use crate::settings::{Action, Settings, SettingsScreen, UNBOUND};
use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::InputSystems;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseMotion, MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------------------
// Buttons and bindings
// ---------------------------------------------------------------------------------------

/// Buttons that can be bound, with their on-screen names. A (click), B (back), Start (menu)
/// and the two analog triggers (zoom) are fixed, so they are not here.
const BUTTONS: &[(GamepadButton, &str)] = &[
    (GamepadButton::North, "Y"),
    (GamepadButton::West, "X"),
    (GamepadButton::LeftTrigger, "LB"),
    (GamepadButton::RightTrigger, "RB"),
    (GamepadButton::Select, "Back"),
    (GamepadButton::LeftThumb, "L3"),
    (GamepadButton::RightThumb, "R3"),
    (GamepadButton::DPadUp, "D-pad Up"),
    (GamepadButton::DPadDown, "D-pad Down"),
    (GamepadButton::DPadLeft, "D-pad Left"),
    (GamepadButton::DPadRight, "D-pad Right"),
    (GamepadButton::C, "C"),
    (GamepadButton::Z, "Z"),
];

pub fn bindable(b: GamepadButton) -> bool {
    BUTTONS.iter().any(|(k, _)| *k == b)
}

pub fn button_label(b: GamepadButton) -> String {
    BUTTONS
        .iter()
        .find(|(k, _)| *k == b)
        .map(|(_, l)| l.to_string())
        .unwrap_or_else(|| format!("{b:?}"))
}

fn button_from_name(name: &str) -> Option<GamepadButton> {
    BUTTONS
        .iter()
        .map(|(b, _)| *b)
        .find(|b| format!("{b:?}") == name)
}

/// The button an action starts on, if any. Most actions have none: a controller has far
/// fewer buttons than a keyboard.
pub fn default_button(a: Action) -> Option<GamepadButton> {
    Some(match a {
        Action::CenterZone => GamepadButton::West,
        Action::ToggleDrawer => GamepadButton::North,
        Action::PrevPower => GamepadButton::LeftTrigger,
        Action::NextPower => GamepadButton::RightTrigger,
        Action::Pause => GamepadButton::Select,
        Action::Overlay => GamepadButton::LeftThumb,
        Action::CycleSpeed => GamepadButton::RightThumb,
        Action::TurnLeft => GamepadButton::DPadLeft,
        Action::TurnRight => GamepadButton::DPadRight,
        Action::TiltUp => GamepadButton::DPadUp,
        Action::TiltDown => GamepadButton::DPadDown,
        _ => return None,
    })
}

/// Action -> controller button, or none. Stored in the file as button names (empty for
/// none), like the keyboard bindings.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(from = "BTreeMap<Action, String>", into = "BTreeMap<Action, String>")]
pub struct PadBindings(BTreeMap<Action, Option<GamepadButton>>);

impl Default for PadBindings {
    fn default() -> Self {
        PadBindings(
            Action::ALL
                .iter()
                .map(|a| (*a, default_button(*a)))
                .collect(),
        )
    }
}

impl From<BTreeMap<Action, String>> for PadBindings {
    fn from(file: BTreeMap<Action, String>) -> Self {
        let mut b = PadBindings::default();
        for (action, name) in &file {
            if name.is_empty() {
                b.0.insert(*action, None);
            } else if let Some(btn) = button_from_name(name) {
                b.0.insert(*action, Some(btn));
            }
        }
        // New actions keep their default only if that button is still free.
        for a in Action::ALL {
            if file.contains_key(&a) {
                continue;
            }
            let Some(d) = default_button(a) else { continue };
            if Action::ALL
                .iter()
                .any(|o| *o != a && file.contains_key(o) && b.button(*o) == Some(d))
            {
                b.0.insert(a, None);
            }
        }
        b
    }
}

impl From<PadBindings> for BTreeMap<Action, String> {
    fn from(b: PadBindings) -> Self {
        b.0.into_iter()
            .map(|(a, k)| (a, k.map(|k| format!("{k:?}")).unwrap_or_default()))
            .collect()
    }
}

impl PadBindings {
    pub fn button(&self, a: Action) -> Option<GamepadButton> {
        self.0.get(&a).copied().unwrap_or(default_button(a))
    }

    pub fn label(&self, a: Action) -> String {
        self.button(a)
            .map(button_label)
            .unwrap_or_else(|| UNBOUND.to_string())
    }

    /// Bind `button` to `action`; an action that had it takes `action`'s old button.
    pub fn rebind(&mut self, action: Action, button: GamepadButton) {
        let old = self.button(action);
        if let Some(other) = Action::ALL
            .iter()
            .copied()
            .find(|a| *a != action && self.button(*a) == Some(button))
        {
            self.0.insert(other, old);
        }
        self.0.insert(action, Some(button));
    }

    pub fn clear(&mut self, action: Action) {
        self.0.insert(action, None);
    }
}

/// Controller settings, kept in settings.ron under `controller`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PadSettings {
    pub bindings: PadBindings,
    /// Multiplier on the cursor's speed.
    pub cursor_speed: f32,
    /// Right stick moves the cursor and left stick the camera, instead of the other way.
    pub swap_sticks: bool,
}

impl Default for PadSettings {
    fn default() -> Self {
        PadSettings {
            bindings: PadBindings::default(),
            cursor_speed: 1.0,
            swap_sticks: false,
        }
    }
}

impl PadSettings {
    pub fn sanitized(mut self) -> Self {
        self.cursor_speed = if self.cursor_speed.is_finite() {
            self.cursor_speed.clamp(0.25, 3.0)
        } else {
            1.0
        };
        self
    }
}

/// Is `action`'s button down on any controller?
pub fn pressed<'a>(
    pads: impl IntoIterator<Item = &'a Gamepad>,
    s: &PadSettings,
    a: Action,
) -> bool {
    s.bindings
        .button(a)
        .is_some_and(|b| pads.into_iter().any(|p| p.pressed(b)))
}

pub fn just_pressed<'a>(
    pads: impl IntoIterator<Item = &'a Gamepad>,
    s: &PadSettings,
    a: Action,
) -> bool {
    s.bindings
        .button(a)
        .is_some_and(|b| pads.into_iter().any(|p| p.just_pressed(b)))
}

// ---------------------------------------------------------------------------------------
// The cursor
// ---------------------------------------------------------------------------------------

/// What the controller is doing this frame, for the camera and the cursor ring.
#[derive(Resource, Default, Debug)]
pub struct PadState {
    /// The controller moved last (not the mouse): show the cursor ring.
    pub active: bool,
    /// The cursor, logical pixels.
    pub cursor: Vec2,
    /// Camera pan from the stick and from pushing the cursor into a screen edge:
    /// x right, y forward, each -1..1.
    pub pan: Vec2,
    /// Zoom from the triggers: positive zooms in.
    pub zoom: f32,
    /// Escape was sent last frame and needs its release.
    esc_down: bool,
}

/// Is a panel open over the game that owns the controller (so the camera keeps still)?
#[derive(SystemParam)]
struct Overlays<'w> {
    state: Res<'w, State<AppState>>,
    screen: Res<'w, SettingsScreen>,
    game_menu: Res<'w, crate::ui::GameMenu>,
    ui: Res<'w, crate::ui::UiState>,
    title: Res<'w, crate::ui::MenuState>,
    hover: Res<'w, crate::ui::UiHover>,
}

impl Overlays<'_> {
    fn playing(&self) -> bool {
        *self.state.get() == AppState::Playing
    }

    fn panel_open(&self) -> bool {
        !self.playing() || self.screen.open || self.game_menu.open || self.ui.codex_open
    }

    /// B on the bare title screen would open Settings (that is what Esc does there); a
    /// back button shouldn't, so it does nothing.
    fn back_does_nothing(&self) -> bool {
        !self.playing()
            && !self.screen.open
            && self.title.editing.is_none()
            && self.title.page == crate::ui::Page::Title
    }
}

/// Everything the controller writes, as if it came from the mouse and keyboard.
#[derive(SystemParam)]
struct Fake<'w> {
    window_events: MessageWriter<'w, WindowEvent>,
    moved: MessageWriter<'w, CursorMoved>,
    buttons: MessageWriter<'w, MouseButtonInput>,
    wheel: MessageWriter<'w, MouseWheel>,
    keys: MessageWriter<'w, KeyboardInput>,
}

impl Fake<'_> {
    fn move_to(&mut self, window: Entity, position: Vec2, last: Vec2) {
        let e = CursorMoved {
            window,
            position,
            delta: Some(position - last),
        };
        self.moved.write(e.clone());
        self.window_events.write(WindowEvent::CursorMoved(e));
    }

    fn click(&mut self, window: Entity, state: ButtonState) {
        let e = MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        };
        self.buttons.write(e);
        self.window_events.write(WindowEvent::MouseButtonInput(e));
    }

    fn scroll(&mut self, window: Entity, y: f32) {
        let e = MouseWheel {
            unit: MouseScrollUnit::Pixel,
            x: 0.0,
            y,
            window,
            phase: TouchPhase::Moved,
        };
        self.wheel.write(e);
        self.window_events.write(WindowEvent::MouseWheel(e));
    }

    fn escape(&mut self, window: Entity, state: ButtonState) {
        let e = KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state,
            text: None,
            repeat: false,
            window,
        };
        self.keys.write(e.clone());
        self.window_events.write(WindowEvent::KeyboardInput(e));
    }
}

/// Base cursor speed at full stick, logical pixels a second.
const CURSOR_SPEED: f32 = 900.0;
/// Scroll speed at full stick, pixels a second.
const SCROLL_SPEED: f32 = 1100.0;
/// How near the edge (logical pixels) the cursor starts panning the camera.
const EDGE: f32 = 6.0;

/// Shape a stick so small pushes give fine control and full pushes go fast.
fn curve(v: Vec2) -> Vec2 {
    let len = v.length();
    if len < 1e-3 {
        Vec2::ZERO
    } else {
        v / len * len.min(1.0).powf(1.8)
    }
}

#[allow(clippy::too_many_arguments)]
fn drive_cursor(
    pads: Query<&Gamepad>,
    settings: Res<Settings>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mouse: Res<AccumulatedMouseMotion>,
    overlays: Overlays,
    time: Res<Time>,
    mut pad: ResMut<PadState>,
    mut fake: Fake,
) {
    let Ok((window, mut win)) = windows.single_mut() else {
        return;
    };
    if pad.esc_down {
        fake.escape(window, ButtonState::Released);
        pad.esc_down = false;
    }
    pad.pan = Vec2::ZERO;
    pad.zoom = 0.0;
    if mouse.delta != Vec2::ZERO {
        pad.active = false;
    }
    let s = &settings.controller;
    let (mut cursor_stick, mut cam_stick) = (Vec2::ZERO, Vec2::ZERO);
    let mut zoom = 0.0;
    let mut any_input = false;
    let (mut a_down, mut a_up, mut back, mut start) = (false, false, false, false);
    for p in &pads {
        let (l, r) = (p.left_stick(), p.right_stick());
        let (c, m) = if s.swap_sticks { (r, l) } else { (l, r) };
        cursor_stick += c;
        cam_stick += m;
        let lt = p.get(GamepadButton::LeftTrigger2).unwrap_or(0.0);
        let rt = p.get(GamepadButton::RightTrigger2).unwrap_or(0.0);
        zoom += rt - lt;
        a_down |= p.just_pressed(GamepadButton::South);
        a_up |= p.just_released(GamepadButton::South);
        back |= p.just_pressed(GamepadButton::East);
        start |= p.just_pressed(GamepadButton::Start);
        any_input |= p.get_just_pressed().next().is_some();
    }
    let cursor_stick = curve(cursor_stick);
    let cam_stick = curve(cam_stick);
    any_input |= cursor_stick != Vec2::ZERO || cam_stick != Vec2::ZERO || zoom.abs() > 0.05;
    if !any_input && !pad.active {
        return;
    }
    let size = Vec2::new(win.width(), win.height());
    if !pad.active {
        // Take over from wherever the mouse left the cursor.
        pad.cursor = win.cursor_position().unwrap_or(size / 2.0);
        pad.active = true;
    }
    let dt = time.delta_secs();
    let last = pad.cursor;
    if cursor_stick != Vec2::ZERO {
        // Slower over the interface, so small buttons are easy to land on.
        let slow = if overlays.hover.0 || overlays.panel_open() {
            0.6
        } else {
            1.0
        };
        let step =
            Vec2::new(cursor_stick.x, -cursor_stick.y) * CURSOR_SPEED * s.cursor_speed * slow * dt;
        pad.cursor = (pad.cursor + step).clamp(Vec2::ZERO, (size - 1.0).max(Vec2::ZERO));
    }
    // Keep the window's cursor here: the world picks and aims through it, and this also
    // moves the system pointer where the platform allows.
    let off = win
        .cursor_position()
        .is_none_or(|c| c.distance(pad.cursor) > 0.5);
    if off {
        win.set_cursor_position(Some(pad.cursor));
        let c = pad.cursor;
        fake.move_to(window, c, last);
    }
    if a_down {
        fake.click(window, ButtonState::Pressed);
    }
    if a_up {
        fake.click(window, ButtonState::Released);
    }
    if start || (back && !overlays.back_does_nothing()) {
        fake.escape(window, ButtonState::Pressed);
        pad.esc_down = true;
    }
    // The camera stick scrolls a panel when the cursor is on one, else moves the camera.
    let on_panel = overlays.hover.0 || overlays.panel_open();
    if on_panel {
        if cam_stick.y != 0.0 {
            fake.scroll(window, cam_stick.y * SCROLL_SPEED * dt);
        }
        return;
    }
    let mut pan = cam_stick;
    // Pushing the cursor into an edge pans that way too.
    let c = pad.cursor;
    if c.x <= EDGE && cursor_stick.x < 0.0 || c.x >= size.x - 1.0 - EDGE && cursor_stick.x > 0.0 {
        pan.x += cursor_stick.x;
    }
    if c.y <= EDGE && cursor_stick.y > 0.0 || c.y >= size.y - 1.0 - EDGE && cursor_stick.y < 0.0 {
        pan.y += cursor_stick.y;
    }
    pad.pan = pan.clamp_length_max(1.0);
    pad.zoom = zoom.clamp(-1.0, 1.0);
}

/// The ring drawn where the controller's cursor is.
#[derive(Component)]
struct CursorRing;

const RING: f32 = 26.0;

fn spawn_ring(mut commands: Commands) {
    commands.spawn((
        CursorRing,
        Pickable::IGNORE,
        GlobalZIndex(i32::MAX),
        Node {
            position_type: PositionType::Absolute,
            width: px(RING),
            height: px(RING),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            display: Display::None,
            ..default()
        },
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.95)),
        BackgroundColor(Color::srgba(0.31, 0.82, 0.77, 0.25)),
        Outline::new(px(2), px(0), Color::srgba(0.0, 0.0, 0.0, 0.55)),
    ));
}

fn place_ring(pad: Res<PadState>, scale: Res<UiScale>, mut q: Query<&mut Node, With<CursorRing>>) {
    let Ok(mut node) = q.single_mut() else {
        return;
    };
    let display = if pad.active {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
    if pad.active {
        // UI lengths are multiplied by the interface scale; the cursor is in window pixels.
        let k = scale.0.max(0.1);
        node.left = px(pad.cursor.x / k - RING / 2.0);
        node.top = px(pad.cursor.y / k - RING / 2.0);
    }
}

/// The first connected controller's name, for the Controls page.
pub fn controller_name(pads: &Query<(&Gamepad, Option<&Name>)>) -> Option<String> {
    pads.iter()
        .next()
        .map(|(_, n)| n.map(|n| n.as_str().to_string()).unwrap_or_default())
}

pub struct GamepadPlugin;

impl Plugin for GamepadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PadState>()
            .add_systems(Startup, spawn_ring)
            .add_systems(
                PreUpdate,
                drive_cursor
                    .after(InputSystems)
                    .before(PickingSystems::ProcessInput),
            )
            .add_systems(PostUpdate, place_ring.before(bevy::ui::UiSystems::Layout));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::gamepad::GamepadAxis;

    #[test]
    fn pad_bindings_round_trip_and_swap() {
        let mut b = PadBindings::default();
        assert_eq!(b.button(Action::CenterZone), Some(GamepadButton::West));
        assert_eq!(b.button(Action::Mute), None);
        b.rebind(Action::Mute, GamepadButton::West);
        assert_eq!(b.button(Action::Mute), Some(GamepadButton::West));
        // Center took Mute's old (empty) slot.
        assert_eq!(b.button(Action::CenterZone), None);
        let file: BTreeMap<Action, String> = b.clone().into();
        assert_eq!(PadBindings::from(file), b);
    }

    #[test]
    fn new_action_does_not_steal_a_used_button() {
        // An old file with X on Mute and no entry for CenterZone.
        let mut file = BTreeMap::new();
        file.insert(Action::Mute, "West".to_string());
        let b = PadBindings::from(file);
        assert_eq!(b.button(Action::Mute), Some(GamepadButton::West));
        assert_eq!(b.button(Action::CenterZone), None);
    }

    /// A tiny app with just what the cursor system reads, and one controller.
    fn pad_app() -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(State::new(AppState::Playing))
            .insert_resource(Settings::default())
            .init_resource::<SettingsScreen>()
            .init_resource::<crate::ui::GameMenu>()
            .init_resource::<crate::ui::UiState>()
            .init_resource::<crate::ui::MenuState>()
            .init_resource::<crate::ui::UiHover>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<Time>()
            .init_resource::<PadState>()
            .add_message::<WindowEvent>()
            .add_message::<CursorMoved>()
            .add_message::<MouseButtonInput>()
            .add_message::<MouseWheel>()
            .add_message::<KeyboardInput>()
            .add_systems(Update, drive_cursor);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        (app, pad)
    }

    fn step(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(100));
        app.update();
    }

    #[test]
    fn stick_moves_the_cursor_and_a_clicks() {
        let (mut app, pad) = pad_app();
        step(&mut app);
        // Nothing touched yet: the controller stays out of the way.
        assert!(!app.world().resource::<PadState>().active);
        {
            let mut e = app.world_mut().entity_mut(pad);
            let mut g = e.get_mut::<Gamepad>().unwrap();
            g.analog_mut().set(GamepadAxis::LeftStickX, 1.0);
            g.digital_mut().press(GamepadButton::South);
        }
        step(&mut app);
        let w = app
            .world_mut()
            .query::<&Window>()
            .single(app.world())
            .unwrap()
            .clone();
        let st = app.world().resource::<PadState>();
        assert!(st.active);
        let centre = Vec2::new(w.width(), w.height()) / 2.0;
        assert!(st.cursor.x > centre.x + 50.0, "{:?}", st.cursor);
        assert_eq!(
            w.cursor_position().map(|c| c.round()),
            Some(st.cursor.round())
        );
        let clicks: Vec<_> = app
            .world()
            .resource::<Messages<MouseButtonInput>>()
            .iter_current_update_messages()
            .map(|m| (m.button, m.state))
            .collect();
        assert_eq!(clicks, vec![(MouseButton::Left, ButtonState::Pressed)]);
        assert!(
            app.world()
                .resource::<Messages<CursorMoved>>()
                .iter_current_update_messages()
                .next()
                .is_some()
        );
    }

    #[test]
    fn right_stick_pans_and_triggers_zoom_in_a_game() {
        let (mut app, pad) = pad_app();
        {
            let mut e = app.world_mut().entity_mut(pad);
            let mut g = e.get_mut::<Gamepad>().unwrap();
            g.analog_mut().set(GamepadAxis::RightStickY, 1.0);
            g.analog_mut().set(GamepadButton::RightTrigger2, 1.0);
        }
        step(&mut app);
        let st = app.world().resource::<PadState>();
        assert!(st.pan.y > 0.9, "{:?}", st.pan);
        assert!(st.zoom > 0.9);
    }

    #[test]
    fn b_sends_escape_and_releases_it() {
        let (mut app, pad) = pad_app();
        {
            let mut e = app.world_mut().entity_mut(pad);
            e.get_mut::<Gamepad>()
                .unwrap()
                .digital_mut()
                .press(GamepadButton::East);
        }
        step(&mut app);
        let esc = |app: &App| -> Vec<ButtonState> {
            app.world()
                .resource::<Messages<KeyboardInput>>()
                .iter_current_update_messages()
                .filter(|k| k.key_code == KeyCode::Escape)
                .map(|k| k.state)
                .collect()
        };
        assert_eq!(esc(&app), vec![ButtonState::Pressed]);
        app.world_mut()
            .entity_mut(pad)
            .get_mut::<Gamepad>()
            .unwrap()
            .digital_mut()
            .clear();
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .update();
        step(&mut app);
        assert_eq!(esc(&app), vec![ButtonState::Released]);
    }

    #[test]
    fn reserved_buttons_are_not_bindable() {
        for b in [
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::Start,
            GamepadButton::LeftTrigger2,
            GamepadButton::RightTrigger2,
        ] {
            assert!(!bindable(b));
        }
        for a in Action::ALL {
            if let Some(b) = default_button(a) {
                assert!(bindable(b), "{a:?}");
            }
        }
    }
}
