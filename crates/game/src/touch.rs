//! Touch controls for phones and tablets.
//!
//! Like the controller (`gamepad.rs`), touch works by acting as the mouse: it writes the same
//! window messages, so every button, drawer, menu and settings page works by touch without
//! knowing about it. Bevy's own touch pointer is turned off so a tap doesn't click twice.
//!
//! - A finger that lands on the interface presses there like the left mouse button. Dragging it
//!   up or down scrolls the panel under it; sideways drags move rows that scroll sideways.
//!   A drag that scrolled doesn't also press the button it started on.
//! - A finger that lands on the sea taps (selects, or casts the power being aimed) when it
//!   lifts without moving, and pans the camera when it drags.
//! - Two fingers on the sea pinch to zoom, twist to turn the camera and slide up or down
//!   together to tilt it.
//! - Holding a finger still on the interface counts how long it has rested there
//!   ([`TouchHold`]): the power bar opens a tooltip after a long press, and a long press that
//!   opened one lifts without clicking.
//! - While a power is being aimed, a tap on the sea places it rather than casting it (see
//!   [`TouchAim`]). A finger that lands on the placed area drags it instead of panning, and
//!   the cast waits for the confirm button beside it.
//! - The Android back button acts as Esc.
//!
//! Touch mode is on for Android and iOS. `SEA_KEEPER_TOUCH=1` turns it on elsewhere, for
//! testing on a touch screen; desktop systems already turn touches into mouse clicks.

use crate::AppState;
use crate::settings::SettingsScreen;
use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::InputSystems;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::touch::{TouchPhase, Touches};
use bevy::picking::PickingSystems;
use bevy::picking::input::PointerInputSettings;
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};

/// How far a finger can move, in logical pixels, and still count as a tap.
pub const TAP_SLOP: f32 = 12.0;

/// Where a lifted drag leaves the cursor: off every button, so the drag doesn't click.
const AWAY: Vec2 = Vec2::new(-10_000.0, -10_000.0);

/// Is touch mode on for this build?
pub fn enabled() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
        || std::env::var("SEA_KEEPER_TOUCH").is_ok_and(|v| v == "1")
}

/// Camera moves from touch gestures since the camera last read them. The camera takes them
/// and resets this.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct TouchCam {
    /// One-finger drag on the sea, logical pixels (x right, y down).
    pub pan: Vec2,
    /// Pinch: multiply the camera distance by this (below 1 zooms in).
    pub zoom: f32,
    /// Two-finger twist, radians (positive = counter-clockwise on screen).
    pub turn: f32,
    /// Two fingers sliding together, logical pixels (positive = down).
    pub tilt: f32,
}

impl Default for TouchCam {
    fn default() -> Self {
        TouchCam {
            pan: Vec2::ZERO,
            zoom: 1.0,
            turn: 0.0,
            tilt: 0.0,
        }
    }
}

impl TouchCam {
    pub fn take(&mut self) -> TouchCam {
        std::mem::take(self)
    }
}

/// A power placed on the sea, waiting for the confirm tap.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct TouchAim {
    /// Where the placed area is on screen (logical pixels) and its radius there. Written each
    /// frame by the UI while a power is placed.
    pub ghost: Option<(Vec2, f32)>,
    /// A finger is dragging the placed area: the UI moves it to the zone under the cursor.
    pub dragging: bool,
}

impl TouchAim {
    /// Smallest grab radius, so a one-zone power is still easy to pick up.
    const GRAB: f32 = 44.0;

    /// Does a finger landing here pick up the placed area?
    /// If so, the offset from the finger to the area's centre.
    fn grab(&self, pos: Vec2) -> Option<Vec2> {
        self.ghost
            .filter(|(c, r)| c.distance(pos) <= r.max(Self::GRAB))
            .map(|(c, _)| c - pos)
    }
}

/// What the fingers are doing.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Gesture {
    /// No finger down.
    #[default]
    Idle,
    /// A finger on the interface, holding the fake left button down.
    Ui {
        id: u64,
        start: Vec2,
        last: Vec2,
        /// Scrolling up/down (`Some(true)`), sideways (`Some(false)`), or not moved yet.
        vertical: Option<bool>,
    },
    /// A finger on the sea that hasn't moved far enough to be a drag.
    Tap { id: u64, start: Vec2 },
    /// A finger dragging the sea.
    Pan { id: u64, last: Vec2 },
    /// A finger dragging a placed power around. The cursor follows the finger, kept at the
    /// area's centre so the area doesn't jump to where the finger landed.
    Drag { id: u64, offset: Vec2 },
    /// Two fingers on the sea.
    Two {
        a: u64,
        b: u64,
        dist: f32,
        angle: f32,
        mid: Vec2,
    },
    /// Wait for every finger to lift (after a pinch, so the last finger doesn't pan).
    Lift,
}

/// A finger resting on the interface without scrolling: how long it has been down, and
/// whether its lift should click. A long press shows a tooltip, and the lift that ends it
/// shouldn't also press the button under it.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct TouchHold {
    /// Seconds the finger has rested on the interface; 0 when no finger is resting.
    pub held: f32,
    /// Set by whatever showed a tooltip for this press: the lift then clicks nothing.
    pub cancel_click: bool,
}

#[derive(Resource, Default, Debug)]
pub struct TouchState {
    gesture: Gesture,
    /// A tap pressed the fake button last frame; release it now.
    release_next: bool,
    /// Back was sent as Esc last frame; release it now.
    esc_down: bool,
}

/// Does a finger at this spot belong to the interface rather than the sea?
#[derive(SystemParam)]
struct OnUi<'w, 's> {
    state: Res<'w, State<AppState>>,
    screen: Res<'w, SettingsScreen>,
    game_menu: Res<'w, crate::ui::GameMenu>,
    ui: Res<'w, crate::ui::UiState>,
    nodes: crate::ui::WorldBlockers<'w, 's>,
}

impl OnUi<'_, '_> {
    fn at(&self, logical: Vec2, scale: f32) -> bool {
        *self.state.get() != AppState::Playing
            || self.screen.open
            || self.game_menu.open
            || self.ui.codex_open
            || crate::ui::blocks_world_at(&self.nodes, logical * scale)
    }
}

/// Everything touch writes, as if it came from the mouse and keyboard.
#[derive(SystemParam)]
struct Fake<'w> {
    window_events: MessageWriter<'w, WindowEvent>,
    moved: MessageWriter<'w, CursorMoved>,
    buttons: MessageWriter<'w, MouseButtonInput>,
    wheel: MessageWriter<'w, MouseWheel>,
    keys: MessageWriter<'w, KeyboardInput>,
}

impl Fake<'_> {
    fn move_to(&mut self, win: &mut Mut<Window>, window: Entity, position: Vec2) {
        let last = win.cursor_position().unwrap_or(position);
        // Without change detection: on a phone there is no system cursor to move, and winit
        // would log an error each time.
        win.bypass_change_detection()
            .set_cursor_position((position != AWAY).then_some(position));
        let e = CursorMoved {
            window,
            position,
            delta: Some(position - last),
        };
        self.moved.write(e.clone());
        self.window_events.write(WindowEvent::CursorMoved(e));
    }

    fn button(&mut self, window: Entity, state: ButtonState) {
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

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchCam>()
            .init_resource::<TouchState>()
            .init_resource::<TouchHold>()
            .init_resource::<TouchAim>();
        if !enabled() {
            return;
        }
        app.insert_resource(PointerInputSettings {
            is_touch_enabled: false,
            is_mouse_enabled: true,
        })
        .add_systems(
            PreUpdate,
            drive_touch
                .after(InputSystems)
                .before(PickingSystems::ProcessInput),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn drive_touch(
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut st: ResMut<TouchState>,
    mut hold: ResMut<TouchHold>,
    mut cam: ResMut<TouchCam>,
    mut aim: ResMut<TouchAim>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    on_ui: OnUi,
    mut fake: Fake,
) {
    let Ok((window, mut win)) = windows.single_mut() else {
        return;
    };
    if st.release_next {
        fake.button(window, ButtonState::Released);
        st.release_next = false;
    }
    if st.esc_down {
        fake.escape(window, ButtonState::Released);
        st.esc_down = false;
    }
    if keys.just_pressed(KeyCode::BrowserBack) {
        fake.escape(window, ButtonState::Pressed);
        st.esc_down = true;
    }

    // Fingers down now, oldest first.
    let mut down: Vec<_> = touches.iter().map(|t| (t.id(), t.position())).collect();
    down.sort_by_key(|(id, _)| *id);
    let find = |id: u64| down.iter().find(|(i, _)| *i == id).map(|(_, p)| *p);
    // Where a lifted finger was last seen.
    let lifted = |id: u64| {
        touches
            .iter_just_released()
            .chain(touches.iter_just_canceled())
            .find(|t| t.id() == id)
            .map(|t| t.position())
    };
    let scale = win.scale_factor();
    let before = st.gesture;

    st.gesture = match st.gesture {
        Gesture::Idle => match down.first() {
            None => {
                // A tap so quick it began and ended between two frames.
                if let Some(t) = touches
                    .iter_just_released()
                    .find(|t| t.distance().length() <= TAP_SLOP)
                {
                    fake.move_to(&mut win, window, t.position());
                    fake.button(window, ButtonState::Pressed);
                    st.release_next = true;
                }
                Gesture::Idle
            }
            Some(&(id, pos)) => {
                fake.move_to(&mut win, window, pos);
                if on_ui.at(pos, scale) {
                    fake.button(window, ButtonState::Pressed);
                    Gesture::Ui {
                        id,
                        start: pos,
                        last: pos,
                        vertical: None,
                    }
                } else if let Some(&(b, pb)) = down.get(1) {
                    two(id, pos, b, pb)
                } else if let Some(offset) = aim.grab(pos) {
                    aim.dragging = true;
                    fake.move_to(&mut win, window, pos + offset);
                    Gesture::Drag { id, offset }
                } else {
                    Gesture::Tap { id, start: pos }
                }
            }
        },
        Gesture::Ui {
            id,
            start,
            last,
            mut vertical,
        } => match find(id) {
            Some(pos) => {
                if pos != last {
                    if vertical.is_none() && pos.distance(start) > TAP_SLOP {
                        let d = pos - start;
                        vertical = Some(d.y.abs() > d.x.abs());
                    }
                    if vertical == Some(true) {
                        // The scroll stays with the panel it began on: the cursor stays where
                        // the finger landed, so a finger that slides off the panel keeps
                        // scrolling it instead of zooming the sea under it.
                        if win.cursor_position() != Some(start) {
                            fake.move_to(&mut win, window, start);
                        }
                        // Natural scrolling: the content follows the finger.
                        fake.scroll(window, pos.y - last.y);
                    } else {
                        fake.move_to(&mut win, window, pos);
                    }
                }
                if vertical.is_none() {
                    hold.held += time.delta_secs();
                } else {
                    hold.held = 0.0;
                }
                Gesture::Ui {
                    id,
                    start,
                    last: pos,
                    vertical,
                }
            }
            None => {
                let end = lifted(id).unwrap_or(last);
                if vertical.is_some() || hold.cancel_click {
                    // It was a drag, or a long press that opened a tooltip: lift off every
                    // button so nothing is pressed.
                    fake.move_to(&mut win, window, AWAY);
                } else if end != last {
                    fake.move_to(&mut win, window, end);
                }
                fake.button(window, ButtonState::Released);
                *hold = TouchHold::default();
                after_lift(&down)
            }
        },
        Gesture::Tap { id, start } => {
            if let Some(&(b, pb)) = down.iter().find(|(i, _)| *i != id) {
                match find(id) {
                    Some(pa) => two(id, pa, b, pb),
                    None => Gesture::Lift,
                }
            } else {
                match find(id) {
                    Some(pos) if pos.distance(start) > TAP_SLOP => {
                        cam.pan += pos - start;
                        Gesture::Pan { id, last: pos }
                    }
                    Some(_) => Gesture::Tap { id, start },
                    None => {
                        // A tap on the sea: click where the finger was.
                        let end = lifted(id).unwrap_or(start);
                        fake.move_to(&mut win, window, end);
                        fake.button(window, ButtonState::Pressed);
                        st.release_next = true;
                        Gesture::Idle
                    }
                }
            }
        }
        Gesture::Pan { id, last } => {
            if let Some(&(b, pb)) = down.iter().find(|(i, _)| *i != id) {
                match find(id) {
                    Some(pa) => two(id, pa, b, pb),
                    None => Gesture::Lift,
                }
            } else {
                match find(id) {
                    Some(pos) => {
                        cam.pan += pos - last;
                        Gesture::Pan { id, last: pos }
                    }
                    None => Gesture::Idle,
                }
            }
        }
        Gesture::Drag { id, offset } => {
            if let Some(&(b, pb)) = down.iter().find(|(i, _)| *i != id) {
                // A second finger: stop dragging and pinch or turn instead.
                aim.dragging = false;
                match find(id) {
                    Some(pa) => two(id, pa, b, pb),
                    None => Gesture::Lift,
                }
            } else {
                match find(id) {
                    Some(pos) => {
                        let at = pos + offset;
                        if win.cursor_position() != Some(at) {
                            fake.move_to(&mut win, window, at);
                        }
                        Gesture::Drag { id, offset }
                    }
                    None => {
                        // Leave the placed area where the finger lifted, without a click.
                        aim.dragging = false;
                        Gesture::Idle
                    }
                }
            }
        }
        Gesture::Two {
            a,
            b,
            dist,
            angle,
            mid,
        } => match (find(a), find(b)) {
            (Some(pa), Some(pb)) => {
                let next = two(a, pa, b, pb);
                if let Gesture::Two {
                    dist: d2,
                    angle: a2,
                    mid: m2,
                    ..
                } = next
                {
                    if d2 > 1.0 && dist > 1.0 {
                        cam.zoom *= dist / d2;
                    }
                    cam.turn += wrap(a2 - angle);
                    cam.tilt += m2.y - mid.y;
                }
                next
            }
            _ => after_lift(&down),
        },
        Gesture::Lift => after_lift(&down),
    };

    // While fingers move the camera, the sea slides under a still cursor, so the zone hover
    // tooltip and outline would chase the drag. Lift the cursor off the sea until the next
    // touch: a tap puts it back where the finger lifts.
    let moving_sea = matches!(st.gesture, Gesture::Pan { .. } | Gesture::Two { .. })
        || (st.gesture == Gesture::Lift
            && matches!(
                before,
                Gesture::Tap { .. } | Gesture::Pan { .. } | Gesture::Two { .. }
            ));
    if moving_sea && win.cursor_position().is_some() {
        fake.move_to(&mut win, window, AWAY);
    }
}

/// Start (or continue) a two-finger gesture.
fn two(a: u64, pa: Vec2, b: u64, pb: Vec2) -> Gesture {
    let d = pb - pa;
    Gesture::Two {
        a,
        b,
        dist: d.length(),
        // Screen y points down, so flip it for a counter-clockwise-positive angle.
        angle: (-d.y).atan2(d.x),
        mid: (pa + pb) / 2.0,
    }
}

/// After a gesture ends: wait for any fingers still down to lift.
fn after_lift(down: &[(u64, Vec2)]) -> Gesture {
    if down.is_empty() {
        Gesture::Idle
    } else {
        Gesture::Lift
    }
}

/// An angle change, kept within -pi..pi.
fn wrap(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    (a + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::TouchInput;

    fn touch_app(playing: bool) -> App {
        let mut app = App::new();
        app.add_plugins((bevy::state::app::StatesPlugin, bevy::input::InputPlugin))
            .insert_state(if playing {
                AppState::Playing
            } else {
                AppState::Menu
            })
            .init_resource::<SettingsScreen>()
            .init_resource::<crate::ui::GameMenu>()
            .init_resource::<crate::ui::UiState>()
            .init_resource::<TouchState>()
            .init_resource::<TouchCam>()
            .init_resource::<TouchHold>()
            .init_resource::<TouchAim>()
            .init_resource::<Time>()
            .add_message::<WindowEvent>()
            .add_message::<CursorMoved>()
            .add_systems(PreUpdate, drive_touch.after(InputSystems));
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app
    }

    fn finger(app: &mut App, id: u64, phase: TouchPhase, x: f32, y: f32) {
        let window = app
            .world_mut()
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(app.world())
            .unwrap();
        app.world_mut().write_message(TouchInput {
            phase,
            position: Vec2::new(x, y),
            window,
            force: None,
            id,
        });
    }

    fn clicks(app: &App) -> Vec<ButtonState> {
        app.world()
            .resource::<Messages<MouseButtonInput>>()
            .iter_current_update_messages()
            .map(|m| m.state)
            .collect()
    }

    fn cursor(app: &mut App) -> Option<Vec2> {
        app.world_mut()
            .query::<&Window>()
            .single(app.world())
            .unwrap()
            .cursor_position()
    }

    #[test]
    fn tap_on_the_sea_clicks_where_it_lifted() {
        let mut app = touch_app(true);
        finger(&mut app, 1, TouchPhase::Started, 300.0, 200.0);
        app.update();
        assert!(clicks(&app).is_empty(), "no press until the finger lifts");
        finger(&mut app, 1, TouchPhase::Moved, 303.0, 201.0);
        finger(&mut app, 1, TouchPhase::Ended, 303.0, 201.0);
        app.update();
        assert_eq!(clicks(&app), vec![ButtonState::Pressed]);
        assert_eq!(cursor(&mut app), Some(Vec2::new(303.0, 201.0)));
        app.update();
        assert_eq!(clicks(&app), vec![ButtonState::Released]);
        assert_eq!(*app.world().resource::<TouchCam>(), TouchCam::default());
    }

    #[test]
    fn drag_on_the_sea_pans_without_clicking() {
        let mut app = touch_app(true);
        finger(&mut app, 1, TouchPhase::Started, 300.0, 200.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Moved, 340.0, 230.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Moved, 360.0, 260.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Ended, 360.0, 260.0);
        app.update();
        app.update();
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert_eq!(cam.pan, Vec2::new(60.0, 60.0));
        // The cursor left the sea, so no zone tooltip follows the drag.
        assert_eq!(cursor(&mut app), None);
        // No press was ever sent.
        let st = app.world().resource::<ButtonInput<MouseButton>>();
        assert!(!st.pressed(MouseButton::Left));
        assert!(clicks(&app).is_empty());
    }

    #[test]
    fn pinch_zooms_and_twist_turns() {
        let mut app = touch_app(true);
        finger(&mut app, 1, TouchPhase::Started, 300.0, 300.0);
        finger(&mut app, 2, TouchPhase::Started, 400.0, 300.0);
        app.update();
        // Spread to twice as far apart: zoom in by half.
        finger(&mut app, 1, TouchPhase::Moved, 250.0, 300.0);
        finger(&mut app, 2, TouchPhase::Moved, 450.0, 300.0);
        app.update();
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert!((cam.zoom - 0.5).abs() < 1e-3, "{cam:?}");
        assert_eq!(cursor(&mut app), None, "no zone tooltip while pinching");
        assert!(cam.turn.abs() < 1e-3);
        assert_eq!(cam.pan, Vec2::ZERO);
        // Turn the right finger a quarter turn up around the left: counter-clockwise.
        finger(&mut app, 2, TouchPhase::Moved, 250.0, 100.0);
        app.update();
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert!(
            (cam.turn - std::f32::consts::FRAC_PI_2).abs() < 1e-3,
            "{cam:?}"
        );
        // Lifting one finger doesn't turn the other into a pan or a tap.
        finger(&mut app, 2, TouchPhase::Ended, 250.0, 100.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Moved, 150.0, 300.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Ended, 150.0, 300.0);
        app.update();
        app.update();
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert_eq!(cam.pan, Vec2::ZERO);
        assert!(clicks(&app).is_empty());
    }

    #[test]
    fn tap_on_a_menu_presses_and_releases() {
        let mut app = touch_app(false);
        finger(&mut app, 1, TouchPhase::Started, 100.0, 100.0);
        app.update();
        assert_eq!(clicks(&app), vec![ButtonState::Pressed]);
        finger(&mut app, 1, TouchPhase::Moved, 102.0, 101.0);
        finger(&mut app, 1, TouchPhase::Ended, 102.0, 101.0);
        app.update();
        assert_eq!(clicks(&app), vec![ButtonState::Released]);
        assert_eq!(cursor(&mut app), Some(Vec2::new(102.0, 101.0)));
    }

    #[test]
    fn drag_on_a_menu_scrolls_and_does_not_click() {
        let mut app = touch_app(false);
        finger(&mut app, 1, TouchPhase::Started, 100.0, 300.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Moved, 102.0, 250.0);
        app.update();
        let wheel: f32 = app
            .world()
            .resource::<Messages<MouseWheel>>()
            .iter_current_update_messages()
            .map(|w| w.y)
            .sum();
        assert_eq!(wheel, -50.0);
        finger(&mut app, 1, TouchPhase::Ended, 102.0, 250.0);
        app.update();
        // Released away from every button.
        assert_eq!(clicks(&app), vec![ButtonState::Released]);
        assert_eq!(cursor(&mut app), None);
    }

    #[test]
    fn long_press_counts_and_a_tooltip_cancels_the_click() {
        let mut app = touch_app(false);
        finger(&mut app, 1, TouchPhase::Started, 100.0, 300.0);
        app.update();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(300));
        finger(&mut app, 1, TouchPhase::Moved, 101.0, 300.0);
        app.update();
        let held = app.world().resource::<TouchHold>().held;
        assert!((held - 0.3).abs() < 1e-3, "{held}");
        // Something showed a tooltip for this press.
        app.world_mut().resource_mut::<TouchHold>().cancel_click = true;
        finger(&mut app, 1, TouchPhase::Ended, 101.0, 300.0);
        app.update();
        // Released away from every button, and the hold is over.
        assert_eq!(clicks(&app), vec![ButtonState::Released]);
        assert_eq!(cursor(&mut app), None);
        assert_eq!(*app.world().resource::<TouchHold>(), TouchHold::default());
    }

    #[test]
    fn finger_on_a_placed_power_drags_it_without_clicking_or_panning() {
        let mut app = touch_app(true);
        app.world_mut().resource_mut::<TouchAim>().ghost = Some((Vec2::new(300.0, 200.0), 30.0));
        // Lands inside the grab radius (44 px beats the 30 px area).
        finger(&mut app, 1, TouchPhase::Started, 335.0, 200.0);
        app.update();
        assert!(app.world().resource::<TouchAim>().dragging);
        // The cursor holds the area's centre, 35 px left of the finger.
        assert_eq!(cursor(&mut app), Some(Vec2::new(300.0, 200.0)));
        finger(&mut app, 1, TouchPhase::Moved, 400.0, 260.0);
        app.update();
        assert_eq!(cursor(&mut app), Some(Vec2::new(365.0, 260.0)));
        finger(&mut app, 1, TouchPhase::Ended, 400.0, 260.0);
        app.update();
        app.update();
        assert!(!app.world().resource::<TouchAim>().dragging);
        assert!(clicks(&app).is_empty());
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert_eq!(cam.pan, Vec2::ZERO);
    }

    #[test]
    fn finger_away_from_a_placed_power_still_pans() {
        let mut app = touch_app(true);
        app.world_mut().resource_mut::<TouchAim>().ghost = Some((Vec2::new(300.0, 200.0), 30.0));
        finger(&mut app, 1, TouchPhase::Started, 500.0, 200.0);
        app.update();
        finger(&mut app, 1, TouchPhase::Moved, 540.0, 200.0);
        app.update();
        assert!(!app.world().resource::<TouchAim>().dragging);
        let cam = app.world_mut().resource_mut::<TouchCam>().take();
        assert_eq!(cam.pan, Vec2::new(40.0, 0.0));
    }

    #[test]
    fn angles_wrap() {
        assert!(
            (wrap(3.0 * std::f32::consts::PI / 2.0) + std::f32::consts::FRAC_PI_2).abs() < 1e-4
        );
        assert!((wrap(0.1) - 0.1).abs() < 1e-6);
    }
}
