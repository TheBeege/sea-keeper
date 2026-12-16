//! Photo mode: pause the sea, hide the interface, fly a free camera, grade the picture and
//! save it as a PNG.
//!
//! Enter with the camera button in the top bar or the Photo mode key (P); leave with Esc or the
//! Leave button. The take-a-photo key (F12) also works outside photo mode, where it keeps the
//! interface in the picture. Photos go to `Pictures/Sea Keeper` (see [`photo_dir`]).
//!
//! While photo mode is on, `Controls::active()` is false, so the orbit camera, powers, speed
//! keys and world clicks all stand down, and the orbit camera's systems don't run. Leaving
//! hands the camera back exactly where it was.

use crate::AppState;
use crate::camera::{MainCamera, OrbitCam};
use crate::i18n::{t, tf};
use crate::settings::{Action, Settings, SettingsScreen};
use crate::sim_plugin::{SimRes, Speed};
use crate::targs;
use crate::ui::hide::HudHidden;
use crate::ui::theme::*;
use crate::ui::{GameMenu, Targeting, UiHover, UiState};
use crate::view::{COL, DepthSlice, depth_to_y, ray_to_floor};
use bevy::gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::dof::{DepthOfField, DepthOfFieldMode};
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::ui_widgets::Activate;
use std::path::{Path, PathBuf};

/// The game's normal field of view (Bevy's default), restored on leaving.
const DEFAULT_FOV: f32 = std::f32::consts::FRAC_PI_4;
/// The camera's normal bloom (see camera.rs).
const DEFAULT_BLOOM: f32 = 0.12;
/// Water clarity steps: how far the fog is pushed back. `None` turns the fog off.
const CLARITY: [Option<f32>; 8] = [
    Some(0.25),
    Some(0.5),
    Some(0.75),
    Some(1.0),
    Some(1.5),
    Some(2.0),
    Some(3.0),
    None,
];
const CLARITY_DEFAULT: usize = 3;

/// A colour grade for the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Filter {
    #[default]
    Natural,
    Vivid,
    Warm,
    Cool,
    Noir,
    Faded,
    Abyss,
    Glow,
}

impl Filter {
    pub const ALL: [Filter; 8] = [
        Filter::Natural,
        Filter::Vivid,
        Filter::Warm,
        Filter::Cool,
        Filter::Noir,
        Filter::Faded,
        Filter::Abyss,
        Filter::Glow,
    ];

    pub fn text_id(self) -> &'static str {
        match self {
            Filter::Natural => "photo-filter-natural",
            Filter::Vivid => "photo-filter-vivid",
            Filter::Warm => "photo-filter-warm",
            Filter::Cool => "photo-filter-cool",
            Filter::Noir => "photo-filter-noir",
            Filter::Faded => "photo-filter-faded",
            Filter::Abyss => "photo-filter-abyss",
            Filter::Glow => "photo-filter-glow",
        }
    }

    /// The colour grade, before the player's brightness.
    pub fn grading(self) -> ColorGrading {
        let mut g = ColorGrading::default();
        let mut sections = |f: &dyn Fn(&mut bevy::render::view::ColorGradingSection)| {
            f(&mut g.shadows);
            f(&mut g.midtones);
            f(&mut g.highlights);
        };
        match self {
            Filter::Natural => {}
            Filter::Vivid => {
                sections(&|s| s.contrast = 1.15);
                g.global.post_saturation = 1.4;
            }
            Filter::Warm => {
                sections(&|s| s.contrast = 1.05);
                g.global.temperature = 0.08;
                g.global.post_saturation = 1.1;
            }
            Filter::Cool => {
                g.global.temperature = -0.08;
            }
            Filter::Noir => {
                sections(&|s| s.contrast = 1.35);
                g.global.post_saturation = 0.0;
            }
            Filter::Faded => {
                sections(&|s| {
                    s.contrast = 0.85;
                    s.lift = 0.02;
                });
                g.global.temperature = 0.04;
                g.global.post_saturation = 0.55;
            }
            Filter::Abyss => {
                sections(&|s| s.contrast = 1.2);
                g.global.exposure = -0.5;
                g.global.temperature = -0.1;
                g.global.post_saturation = 0.8;
            }
            Filter::Glow => {
                sections(&|s| s.gamma = 0.9);
                g.global.exposure = 0.25;
                g.global.post_saturation = 1.2;
            }
        }
        g
    }

    /// Bloom strength for this filter.
    fn bloom(self) -> f32 {
        match self {
            Filter::Glow => 0.35,
            Filter::Noir => 0.06,
            _ => DEFAULT_BLOOM,
        }
    }
}

/// Depth of field strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Blur {
    #[default]
    Off,
    Soft,
    Strong,
}

impl Blur {
    const ALL: [Blur; 3] = [Blur::Off, Blur::Soft, Blur::Strong];

    fn text_id(self) -> &'static str {
        match self {
            Blur::Off => "photo-blur-off",
            Blur::Soft => "photo-blur-soft",
            Blur::Strong => "photo-blur-strong",
        }
    }

    /// Aperture in f-stops. The sea is hundreds of units across, so these are far wider than
    /// any real lens to give a visible blur.
    fn f_stops(self) -> Option<f32> {
        match self {
            Blur::Off => None,
            Blur::Soft => Some(0.12),
            Blur::Strong => Some(0.035),
        }
    }
}

/// The settings in the photo panel, each a row with a stepper.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Knob {
    Filter,
    Blur,
    Focus,
    Clarity,
    Brightness,
    Fov,
    Tilt,
    Cutaway,
}

impl Knob {
    const ALL: [Knob; 8] = [
        Knob::Filter,
        Knob::Blur,
        Knob::Focus,
        Knob::Clarity,
        Knob::Brightness,
        Knob::Fov,
        Knob::Tilt,
        Knob::Cutaway,
    ];

    fn text_id(self) -> &'static str {
        match self {
            Knob::Filter => "photo-filter",
            Knob::Blur => "photo-blur",
            Knob::Focus => "photo-focus",
            Knob::Clarity => "photo-clarity",
            Knob::Brightness => "photo-brightness",
            Knob::Fov => "photo-fov",
            Knob::Tilt => "photo-tilt",
            Knob::Cutaway => "btn-cutaway",
        }
    }
}

/// The look of the picture: everything Reset puts back.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub filter: Filter,
    pub blur: Blur,
    /// Distance to the point in focus, in world units.
    pub focus: f32,
    /// Index into [`CLARITY`].
    pub clarity: usize,
    /// Exposure offset in stops.
    pub brightness: f32,
    /// Vertical field of view in degrees.
    pub fov: f32,
    /// Roll in degrees.
    pub tilt: f32,
    /// How many of the shallowest bands to cut away (as the Cutaway button, 0 to 3).
    pub cutaway: usize,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            filter: Filter::Natural,
            blur: Blur::Off,
            focus: 180.0,
            clarity: CLARITY_DEFAULT,
            brightness: 0.0,
            fov: 45.0,
            tilt: 0.0,
            cutaway: 0,
        }
    }
}

impl Look {
    fn step(&mut self, knob: Knob, dir: i8) {
        let d = dir as i32;
        let cycle = |i: usize, n: usize| (i as i32 + d).rem_euclid(n as i32) as usize;
        match knob {
            Knob::Filter => {
                let i = Filter::ALL
                    .iter()
                    .position(|f| *f == self.filter)
                    .unwrap_or(0);
                self.filter = Filter::ALL[cycle(i, Filter::ALL.len())];
            }
            Knob::Blur => {
                let i = Blur::ALL.iter().position(|b| *b == self.blur).unwrap_or(0);
                self.blur = Blur::ALL[(i as i32 + d).clamp(0, 2) as usize];
            }
            Knob::Focus => {
                let f = if dir > 0 { 1.25 } else { 0.8 };
                self.focus = (self.focus * f).clamp(4.0, 4000.0);
            }
            Knob::Clarity => {
                self.clarity = (self.clarity as i32 + d).clamp(0, CLARITY.len() as i32 - 1) as usize
            }
            Knob::Brightness => {
                self.brightness = (self.brightness + 0.25 * d as f32).clamp(-2.0, 2.0)
            }
            Knob::Fov => self.fov = (self.fov + 5.0 * d as f32).clamp(15.0, 100.0),
            Knob::Tilt => self.tilt = (self.tilt + 5.0 * d as f32).clamp(-45.0, 45.0),
            Knob::Cutaway => self.cutaway = (self.cutaway as i32 + d).clamp(0, 3) as usize,
        }
    }

    fn value_text(&self, knob: Knob) -> String {
        match knob {
            Knob::Filter => t(self.filter.text_id()),
            Knob::Blur => t(self.blur.text_id()),
            Knob::Focus => tf(
                "photo-focus-value",
                &targs! { "n" => format!("{:.0}", self.focus) },
            ),
            Knob::Clarity => match CLARITY[self.clarity] {
                Some(m) => tf(
                    "photo-percent",
                    &targs! { "percent" => (m * 100.0).round() as i64 },
                ),
                None => t("photo-clarity-clear"),
            },
            Knob::Brightness => tf(
                "photo-stops",
                &targs! { "n" => format!("{:+.2}", self.brightness) },
            ),
            Knob::Fov => tf(
                "photo-degrees",
                &targs! { "n" => format!("{:.0}", self.fov) },
            ),
            Knob::Tilt => tf(
                "photo-degrees",
                &targs! { "n" => format!("{:+.0}", self.tilt) },
            ),
            Knob::Cutaway => t([
                "photo-blur-off",
                "band-twilight",
                "band-midnight",
                "band-abyss",
            ][self.cutaway.min(3)]),
        }
    }
}

/// A look from text, for developer screenshots: `filter,blur,clarity,fov,tilt[,nopanel]`
/// (any tail may be left off). Returns the look and whether to show the panel.
pub fn parse_look(s: &str) -> (Look, bool) {
    let mut look = Look::default();
    let parts: Vec<&str> = s.split(',').map(str::trim).collect();
    if let Some(f) = parts.first() {
        look.filter = Filter::ALL
            .into_iter()
            .find(|x| x.text_id().trim_start_matches("photo-filter-") == *f)
            .unwrap_or_default();
    }
    if let Some(b) = parts.get(1) {
        look.blur = Blur::ALL
            .into_iter()
            .find(|x| x.text_id().trim_start_matches("photo-blur-") == *b)
            .unwrap_or_default();
    }
    if let Some(c) = parts.get(2).and_then(|c| c.parse::<usize>().ok()) {
        look.clarity = c.min(CLARITY.len() - 1);
    }
    if let Some(f) = parts.get(3).and_then(|f| f.parse().ok()) {
        look.fov = f;
    }
    if let Some(t) = parts.get(4).and_then(|t| t.parse().ok()) {
        look.tilt = t;
    }
    (look, !parts.contains(&"nopanel"))
}

/// Photo mode's state.
#[derive(Resource, Default)]
pub struct PhotoMode {
    /// Photo mode is on.
    pub on: bool,
    /// Asked to leave (Esc, handled with the other Esc uses in settings.rs).
    pub want_exit: bool,
    pub look: Look,
    /// The player hid the panel (H).
    panel_hidden: bool,
    /// Free camera.
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    /// The HUD was already hidden (its hide button) before entering.
    hud_was_hidden: bool,
    /// The cutaway before entering, put back on leaving.
    slice_before: usize,
    /// Orbit distance on entering: the fog's normal reach is based on it.
    fog_base: f32,
    /// We paused the sim on entering, so unpause on leaving.
    paused_sim: bool,
    /// Frames to wait (with the panel hidden) before capturing.
    countdown: Option<u8>,
    /// A capture is on its way.
    capturing: bool,
    /// The last save's result: (message, went wrong).
    status: Option<(String, bool)>,
    /// The panel needs its values redrawn.
    dirty: bool,
    /// Last left-press position, to tell a click from a drag.
    press: Option<Vec2>,
}

impl PhotoMode {
    pub fn set_panel_hidden(&mut self, hidden: bool) {
        self.panel_hidden = hidden;
        self.dirty = true;
    }

    /// Should the photo panel show now?
    fn panel_visible(&self) -> bool {
        self.on && !self.panel_hidden && self.countdown.is_none() && !self.capturing
    }

    /// Ask for a photo. In photo mode the panel steps aside first.
    pub fn shoot(&mut self) {
        if self.countdown.is_none() && !self.capturing {
            self.countdown = Some(if self.on { 2 } else { 0 });
        }
    }
}

/// Buttons in the photo panel (and the top bar's camera button).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum PhotoAction {
    Enter,
    Exit,
    Step(Knob, i8),
    Shoot,
    // Android has no folder to open, so it never makes this button.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    OpenFolder,
    Reset,
}

/// Every node of the photo panel.
#[derive(Component)]
struct PhotoUi;

/// A knob's value label.
#[derive(Component)]
struct KnobValue(Knob);

/// The save message line.
#[derive(Component)]
struct PhotoStatus;

/// A UI root that photo mode hid, to show again on leaving.
#[derive(Component)]
struct PhotoHidden;

pub struct PhotoPlugin;

impl Plugin for PhotoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhotoMode>()
            .add_systems(
                Update,
                (
                    photo_keys,
                    enter_exit,
                    fly,
                    click_focus,
                    hide_ui,
                    apply_look,
                    refresh_panel,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            // Photos can be taken on the title screen too (with the interface in them).
            .add_systems(Update, (shoot_key, take_photo).chain())
            .add_systems(OnExit(AppState::Playing), leave_on_exit)
            .add_observer(on_photo_activate);
    }
}

/// Where photos go: `SEA_KEEPER_PHOTO_DIR` if set, else `Sea Keeper` in the player's Pictures
/// folder, else `photos` in the game's data folder.
pub fn photo_dir() -> PathBuf {
    if let Some(dir) = crate::appenv::var_os("PHOTO_DIR") {
        return PathBuf::from(dir);
    }
    dirs::picture_dir()
        .map(|d| d.join("Sea Keeper"))
        .or_else(|| dirs::data_dir().map(|d| crate::appenv::app_dir(&d).join("photos")))
        .unwrap_or_else(|| PathBuf::from("photos"))
}

/// The next free `sea-keeper-0001.png` style name in `dir`.
pub fn next_photo_path(dir: &Path) -> PathBuf {
    let highest = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_prefix("sea-keeper-")?
                .strip_suffix(".png")?
                .parse::<u32>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    dir.join(format!("sea-keeper-{:04}.png", highest + 1))
}

/// Show a folder in the system's file manager.
fn open_folder(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    let program = "xdg-open";
    #[cfg(any(target_os = "android", not(any(unix, target_os = "windows"))))]
    return Err(std::io::Error::from(std::io::ErrorKind::Unsupported));
    #[cfg(not(any(target_os = "android", not(any(unix, target_os = "windows")))))]
    {
        let mut child = std::process::Command::new(program).arg(dir).spawn()?;
        // Reap it when it exits so it doesn't linger.
        std::thread::spawn(move || child.wait());
        Ok(())
    }
}

/// P toggles photo mode; H hides the panel; Space or Enter takes a photo.
#[allow(clippy::too_many_arguments)]
fn photo_keys(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    settings: Res<Settings>,
    screen: Res<SettingsScreen>,
    game_menu: Res<GameMenu>,
    mut photo: ResMut<PhotoMode>,
) {
    if screen.open || game_menu.open {
        return;
    }
    if settings.just_pressed(&keys, &pads, Action::PhotoMode) {
        if photo.on {
            photo.want_exit = true;
        } else {
            photo.on = true;
        }
        return;
    }
    if !photo.on {
        return;
    }
    if settings.just_pressed(&keys, &pads, Action::HideHud) {
        photo.panel_hidden = !photo.panel_hidden;
    }
    if keys.any_just_pressed([KeyCode::Space, KeyCode::Enter, KeyCode::NumpadEnter]) {
        photo.shoot();
    }
}

/// The take-a-photo key (F12), anywhere.
fn shoot_key(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    settings: Res<Settings>,
    screen: Res<SettingsScreen>,
    mut photo: ResMut<PhotoMode>,
) {
    if screen.capturing.is_none() && settings.just_pressed(&keys, &pads, Action::TakePhoto) {
        photo.shoot();
    }
}

/// Set up and tear down photo mode when `on` changes.
#[allow(clippy::too_many_arguments)]
fn enter_exit(
    mut commands: Commands,
    mut photo: ResMut<PhotoMode>,
    mut was_on: Local<bool>,
    mut speed: ResMut<Speed>,
    mut targeting: ResMut<Targeting>,
    mut ui: ResMut<UiState>,
    orbit: Res<OrbitCam>,
    mut cams: Query<(Entity, &Transform, &mut Projection, Option<&mut Bloom>), With<MainCamera>>,
    hidden: Query<Entity, With<PhotoHidden>>,
    mut gizmos: ResMut<GizmoConfigStore>,
    icons: Res<Icons>,
    settings: Res<Settings>,
    mut slice: ResMut<DepthSlice>,
    mut hud: ResMut<HudHidden>,
) {
    if photo.want_exit {
        photo.want_exit = false;
        photo.on = false;
    }
    if photo.on == *was_on {
        return;
    }
    *was_on = photo.on;
    gizmos.config_mut::<DefaultGizmoConfigGroup>().0.enabled = !photo.on;
    if photo.on {
        if let Ok((_, t, _, _)) = cams.single() {
            let f = t.forward();
            photo.pos = t.translation;
            photo.yaw = (-f.x).atan2(-f.z);
            photo.pitch = f.y.clamp(-1.0, 1.0).asin();
        }
        photo.fog_base = orbit.distance;
        photo.look.focus = orbit.distance;
        photo.slice_before = slice.0;
        // Photo mode owns hiding while it is on: the hide key and stray input leave the HUD
        // hidden.
        photo.hud_was_hidden = hud.hidden;
        hud.held = true;
        hud.hide();
        photo.look.cutaway = slice.0;
        photo.status = None;
        photo.dirty = true;
        photo.press = None;
        photo.paused_sim = speed.multiplier > 0.0;
        if photo.paused_sim {
            speed.toggle_pause();
        }
        targeting.0 = None;
        ui.codex_open = false;
        ui.layers_menu = false;
        spawn_panel(&mut commands, &icons, &settings);
    } else {
        if photo.paused_sim && speed.multiplier == 0.0 {
            speed.toggle_pause();
        }
        photo.paused_sim = false;
        slice.0 = photo.slice_before;
        hud.held = false;
        if !photo.hud_was_hidden {
            hud.show();
        }
        photo.panel_hidden = false;
        photo.countdown = None;
        // The orbit camera's own systems put the camera back where it was and set the fog.
        if let Ok((cam, _, mut proj, bloom)) = cams.single_mut() {
            reset_camera(&mut commands, cam, &mut proj, bloom);
        }
        for e in &hidden {
            commands
                .entity(e)
                .remove::<PhotoHidden>()
                .insert(Visibility::Inherited);
        }
        commands.run_system_cached(despawn_panel);
    }
}

/// Undo the look: grade, blur, field of view and bloom.
fn reset_camera(
    commands: &mut Commands,
    cam: Entity,
    proj: &mut Projection,
    bloom: Option<Mut<Bloom>>,
) {
    commands
        .entity(cam)
        .remove::<DepthOfField>()
        .insert(ColorGrading::default());
    if let Projection::Perspective(p) = proj {
        p.fov = DEFAULT_FOV;
    }
    if let Some(mut b) = bloom {
        b.intensity = DEFAULT_BLOOM;
    }
}

fn despawn_panel(mut commands: Commands, q: Query<Entity, (With<PhotoUi>, Without<ChildOf>)>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// Leaving the game while in photo mode (shouldn't happen, as the menus are out of reach).
fn leave_on_exit(
    mut commands: Commands,
    mut photo: ResMut<PhotoMode>,
    mut speed: ResMut<Speed>,
    mut gizmos: ResMut<GizmoConfigStore>,
    mut cams: Query<(Entity, &mut Projection, Option<&mut Bloom>), With<MainCamera>>,
) {
    if !photo.on {
        return;
    }
    if photo.paused_sim && speed.multiplier == 0.0 {
        speed.toggle_pause();
    }
    gizmos.config_mut::<DefaultGizmoConfigGroup>().0.enabled = true;
    if let Ok((cam, mut proj, bloom)) = cams.single_mut() {
        reset_camera(&mut commands, cam, &mut proj, bloom);
    }
    let look = photo.look;
    *photo = PhotoMode { look, ..default() };
    commands.run_system_cached(despawn_panel);
}

/// Hide every interface root but the photo panel. Runs every frame so toasts and rebuilt
/// parts stay hidden too.
///
/// The HUD itself is also held hidden through `HudHidden` (see `enter_exit`), so the HUD's
/// own hide key and its show-on-input rule stay out of the way.
#[allow(clippy::type_complexity)]
fn hide_ui(
    mut commands: Commands,
    photo: Res<PhotoMode>,
    roots: Query<
        (Entity, &mut Visibility),
        (
            With<Node>,
            Without<ChildOf>,
            Without<PhotoUi>,
            Without<PhotoHidden>,
        ),
    >,
    mut panel: Query<&mut Visibility, (With<PhotoUi>, Without<ChildOf>)>,
) {
    if !photo.on {
        return;
    }
    for (e, _) in &roots {
        commands.entity(e).insert((PhotoHidden, Visibility::Hidden));
    }
    let want = if photo.panel_visible() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut panel {
        if *v != want {
            *v = want;
        }
    }
}

/// Fly the free camera: move keys (as bound), right- or left-drag to look, wheel to glide.
#[allow(clippy::too_many_arguments)]
fn fly(
    mut photo: ResMut<PhotoMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    settings: Res<Settings>,
    hover: Res<UiHover>,
    sim: Res<SimRes>,
    pads: Query<&Gamepad>,
    pad: Res<crate::gamepad::PadState>,
) {
    if !photo.on {
        return;
    }
    let dt = time.delta_secs();
    let s = &*settings;
    let held = |a: Action| {
        s.bindings.key(a).is_some_and(|k| keys.pressed(k))
            || crate::gamepad::pressed(pads.iter(), &s.controller, a)
    };
    let turn = s.camera_rotate;
    let invert = if s.invert_vertical { -1.0 } else { 1.0 };
    let dragging = mouse.pressed(MouseButton::Right)
        || (mouse.pressed(MouseButton::Left)
            && photo.press.is_some_and(|_| motion.delta.length() > 0.0));
    if dragging {
        photo.yaw -= motion.delta.x * 0.003 * turn;
        photo.pitch = (photo.pitch - motion.delta.y * 0.003 * turn * invert).clamp(-1.5, 1.5);
    }
    if held(Action::TurnLeft) {
        photo.yaw += 1.2 * turn * dt;
    }
    if held(Action::TurnRight) {
        photo.yaw -= 1.2 * turn * dt;
    }
    if held(Action::TiltUp) {
        photo.pitch = (photo.pitch + 1.0 * turn * dt).clamp(-1.5, 1.5);
    }
    if held(Action::TiltDown) {
        photo.pitch = (photo.pitch - 1.0 * turn * dt).clamp(-1.5, 1.5);
    }
    let (yaw, pitch) = (photo.yaw, photo.pitch);
    let forward = Vec3::new(
        -yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    );
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let mut dir = Vec3::ZERO;
    for (a, v) in [
        (Action::PanForward, forward),
        (Action::PanBack, -forward),
        (Action::PanRight, right),
        (Action::PanLeft, -right),
        (Action::Rise, Vec3::Y),
        (Action::Sink, -Vec3::Y),
    ] {
        if held(a) {
            dir += v;
        }
    }
    // A controller's camera stick flies, and the triggers glide forward and back.
    dir += right * pad.pan.x + Vec3::new(forward.x, 0.0, forward.z) * pad.pan.y;
    dir += forward * pad.zoom;
    let fast = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let speed = 45.0 * s.camera_pan * if fast { 4.0 } else { 1.0 };
    let mut pos = photo.pos + dir.normalize_or_zero() * speed * dt;
    if !hover.0 && scroll.delta.y != 0.0 {
        pos += forward * scroll.delta.y.clamp(-5.0, 5.0) * 6.0 * s.camera_zoom;
    }
    // Stay near the map, under the sky, and above the seafloor.
    let w = &sim.0.world;
    let (hx, hz) = (w.width as f32 * COL / 2.0, w.height as f32 * COL / 2.0);
    pos.x = pos.x.clamp(-hx - 400.0, hx + 400.0);
    pos.z = pos.z.clamp(-hz - 400.0, hz + 400.0);
    pos.y = pos.y.min(800.0);
    if pos.x.abs() < hx && pos.z.abs() < hz {
        let x = ((pos.x + hx) / COL) as usize;
        let z = ((pos.z + hz) / COL) as usize;
        let col = w.col_index(x.min(w.width - 1), z.min(w.height - 1));
        pos.y = pos.y.max(depth_to_y(w.columns[col].depth) + 1.5);
    } else {
        pos.y = pos.y.max(crate::art::terrain::BASE_Y + 1.5);
    }
    photo.pos = pos;
}

/// A click on the sea (not a drag) focuses there and turns depth of field on.
fn click_focus(
    mut photo: ResMut<PhotoMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    hover: Res<UiHover>,
    windows: Query<&Window>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    sim: Res<SimRes>,
) {
    if !photo.on {
        return;
    }
    let cursor = windows.iter().next().and_then(|w| w.cursor_position());
    if mouse.just_pressed(MouseButton::Left) {
        photo.press = if hover.0 { None } else { cursor };
    }
    if !mouse.just_released(MouseButton::Left) {
        return;
    }
    let (Some(start), Some(cursor)) = (photo.press.take(), cursor) else {
        return;
    };
    if start.distance(cursor) > 5.0 {
        return;
    }
    let Ok((camera, cam_t)) = cams.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_t, cursor) else {
        return;
    };
    if let Some((_, dist)) = ray_to_floor(&sim.0.world, ray, 5000.0) {
        photo.look.focus = dist.max(4.0);
        if photo.look.blur == Blur::Off {
            photo.look.blur = Blur::Soft;
        }
        photo.dirty = true;
    }
}

/// Put the free camera and the look on the camera.
#[allow(clippy::type_complexity)]
fn apply_look(
    mut commands: Commands,
    photo: Res<PhotoMode>,
    mut slice: ResMut<DepthSlice>,
    mut cams: Query<
        (
            Entity,
            &mut Transform,
            &mut Projection,
            &mut DistanceFog,
            Option<&mut Bloom>,
            Option<&DepthOfField>,
        ),
        With<MainCamera>,
    >,
) {
    if !photo.on {
        return;
    }
    let Ok((cam, mut t, mut proj, mut fog, bloom, dof)) = cams.single_mut() else {
        return;
    };
    let look = &photo.look;
    *t = Transform::from_translation(photo.pos).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        photo.yaw,
        photo.pitch,
        look.tilt.to_radians(),
    ));
    if let Projection::Perspective(p) = &*proj
        && p.fov != look.fov.to_radians()
        && let Projection::Perspective(p) = &mut *proj
    {
        p.fov = look.fov.to_radians();
    }
    let d = photo.fog_base;
    fog.falloff = match CLARITY[look.clarity] {
        Some(m) => FogFalloff::Linear {
            start: (0.4 * d + 100.0) * m,
            end: (1.5 * d + 260.0) * m,
        },
        None => FogFalloff::Linear {
            start: 1.0e6,
            end: 2.0e6,
        },
    };
    if let Some(mut bloom) = bloom {
        let want = look.filter.bloom();
        if bloom.intensity != want {
            bloom.intensity = want;
        }
    }
    if !photo.is_changed() {
        return;
    }
    if slice.0 != look.cutaway {
        slice.0 = look.cutaway;
    }
    let mut grading = look.filter.grading();
    grading.global.exposure += look.brightness;
    let mut e = commands.entity(cam);
    e.insert(grading);
    match look.blur.f_stops() {
        Some(f) => {
            let want = DepthOfField {
                mode: DepthOfFieldMode::Gaussian,
                focal_distance: look.focus,
                aperture_f_stops: f,
                ..default()
            };
            if dof
                .is_none_or(|d| d.focal_distance != want.focal_distance || d.aperture_f_stops != f)
            {
                e.insert(want);
            }
        }
        None => {
            if dof.is_some() {
                e.remove::<DepthOfField>();
            }
        }
    }
}

/// Spawn a screenshot once the countdown runs out.
fn take_photo(mut commands: Commands, mut photo: ResMut<PhotoMode>) {
    let Some(n) = photo.countdown else {
        return;
    };
    if n > 0 {
        photo.countdown = Some(n - 1);
        return;
    }
    photo.countdown = None;
    let dir = photo_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        photo.status = Some((
            tf("photo-save-failed", &targs! { "error" => e.to_string() }),
            true,
        ));
        photo.dirty = true;
        return;
    }
    let path = next_photo_path(&dir);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    photo.capturing = true;
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path))
        .observe(
            move |_: On<ScreenshotCaptured>, mut photo: ResMut<PhotoMode>| {
                photo.capturing = false;
                photo.status = Some((tf("photo-saved", &targs! { "name" => name.clone() }), false));
                photo.dirty = true;
            },
        );
}

fn on_photo_activate(ev: On<Activate>, actions: Query<&PhotoAction>, mut photo: ResMut<PhotoMode>) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    match *action {
        PhotoAction::Enter => photo.on = true,
        PhotoAction::Exit => photo.want_exit = true,
        PhotoAction::Step(k, d) => {
            photo.look.step(k, d);
            photo.dirty = true;
        }
        PhotoAction::Shoot => photo.shoot(),
        PhotoAction::OpenFolder => {
            if let Err(e) = open_folder(&photo_dir()) {
                photo.status = Some((
                    tf("photo-open-failed", &targs! { "error" => e.to_string() }),
                    true,
                ));
                photo.dirty = true;
            }
        }
        PhotoAction::Reset => {
            let fog_focus = photo.fog_base;
            let cutaway = photo.slice_before;
            photo.look = Look {
                focus: fog_focus,
                cutaway,
                ..default()
            };
            photo.dirty = true;
        }
    }
}

#[allow(clippy::type_complexity)]
fn refresh_panel(
    mut photo: ResMut<PhotoMode>,
    mut values: Query<(&KnobValue, &mut Text)>,
    mut status: Query<(&mut Text, &mut TextColor), (With<PhotoStatus>, Without<KnobValue>)>,
) {
    if !photo.dirty {
        return;
    }
    photo.dirty = false;
    for (k, mut text) in &mut values {
        let v = photo.look.value_text(k.0);
        if text.0 != v {
            text.0 = v;
        }
    }
    for (mut text, mut color) in &mut status {
        let (msg, bad) = photo.status.clone().unwrap_or_default();
        text.0 = msg;
        color.0 = if bad { RED } else { TEAL_SOFT };
    }
}

fn spawn_panel(commands: &mut Commands, icons: &Icons, settings: &Settings) {
    let b = &settings.bindings;
    let hint = tf(
        "photo-hint",
        &targs! {
            "pan" => format!(
                "{} {} {} {}",
                b.label(Action::PanForward),
                b.label(Action::PanLeft),
                b.label(Action::PanBack),
                b.label(Action::PanRight)
            ),
            "updown" => format!("{}/{}", b.label(Action::Rise), b.label(Action::Sink)),
            "key" => b.label(Action::HideHud),
        },
    );
    commands
        .spawn((
            PhotoUi,
            GlobalZIndex(40),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((
                PhotoUi,
                BlocksWorld,
                Node {
                    max_width: px(1320),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(LINE),
            ))
            .with_children(|p| {
                // Title and hint.
                p.spawn(Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Camera, 20.0, TEAL));
                    h.spawn((
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        heading(t("photo-title"), 17.0, INK),
                    ));
                    h.spawn((
                        Node {
                            flex_shrink: 1.0,
                            ..default()
                        },
                        text(hint, 12.0, QUIET),
                    ));
                });
                // Knobs.
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(8),
                    row_gap: px(8),
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|k| {
                    for knob in Knob::ALL {
                        knob_cell(k, icons, knob);
                    }
                });
                // Actions.
                p.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|a| {
                    a.spawn(button_base(
                        PhotoAction::Shoot,
                        ButtonLook::PRIMARY,
                        row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Camera, 18.0, ON_ACCENT));
                        b.spawn(heading(t("photo-take"), 14.0, ON_ACCENT));
                    });
                    #[cfg(not(target_os = "android"))]
                    a.spawn(button_base(
                        PhotoAction::OpenFolder,
                        ButtonLook::OUTLINE,
                        row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Folder, 16.0, INK));
                        b.spawn(text(t("photo-open-folder"), 14.0, INK));
                    });
                    a.spawn(button_base(
                        PhotoAction::Reset,
                        ButtonLook::GHOST,
                        row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(text(t("photo-reset"), 14.0, INK));
                    });
                    a.spawn((
                        PhotoStatus,
                        Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            ..default()
                        },
                        text("", 13.0, TEAL_SOFT),
                    ));
                    a.spawn(button_base(
                        PhotoAction::Exit,
                        ButtonLook::OUTLINE,
                        row_node(38.0),
                    ))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Exit, 16.0, INK));
                        b.spawn(text(t("photo-exit"), 14.0, INK));
                    });
                });
            });
        });
}

fn knob_cell(k: &mut ChildSpawnerCommands, icons: &Icons, knob: Knob) {
    k.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(3),
            padding: UiRect::axes(px(6), px(5)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(CARD),
    ))
    .with_children(|c| {
        c.spawn(text(t(knob.text_id()), 11.0, QUIET));
        c.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(2),
            ..default()
        })
        .with_children(|r| {
            let arrow = |r: &mut ChildSpawnerCommands, dir: i8, icon: Icon| {
                r.spawn(button_base(
                    PhotoAction::Step(knob, dir),
                    ButtonLook::GHOST,
                    Node {
                        width: px(26),
                        padding: UiRect::ZERO,
                        ..row_node(26.0)
                    },
                ))
                .with_children(|b| {
                    b.spawn(icons.node(icon, 14.0, INK));
                });
            };
            arrow(r, -1, Icon::ChevronLeft);
            r.spawn((
                KnobValue(knob),
                Node {
                    min_width: px(76),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                heading("", 14.0, INK),
                TextLayout::justify(Justify::Center),
            ));
            arrow(r, 1, Icon::ChevronRight);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_names_count_up() {
        let dir = std::env::temp_dir().join(format!(
            "sea-keeper-photos-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(next_photo_path(&dir), dir.join("sea-keeper-0001.png"));
        std::fs::write(dir.join("sea-keeper-0007.png"), b"").unwrap();
        std::fs::write(dir.join("holiday.png"), b"").unwrap();
        assert_eq!(next_photo_path(&dir), dir.join("sea-keeper-0008.png"));
        std::fs::remove_dir_all(&dir).unwrap();
        // A folder that isn't there yet starts at 1.
        assert_eq!(next_photo_path(&dir), dir.join("sea-keeper-0001.png"));
    }

    #[test]
    fn knobs_stay_in_range() {
        let mut look = Look::default();
        for _ in 0..40 {
            for k in Knob::ALL {
                look.step(k, 1);
            }
        }
        assert_eq!(look.blur, Blur::Strong);
        assert_eq!(CLARITY[look.clarity], None);
        assert!(look.fov <= 100.0 && look.tilt <= 45.0 && look.brightness <= 2.0);
        for _ in 0..80 {
            for k in Knob::ALL {
                look.step(k, -1);
            }
        }
        assert_eq!(look.blur, Blur::Off);
        assert_eq!(look.clarity, 0);
        assert!(look.fov >= 15.0 && look.tilt >= -45.0 && look.focus >= 4.0);
        // Filters wrap around.
        let mut look = Look::default();
        look.step(Knob::Filter, -1);
        assert_eq!(look.filter, Filter::Glow);
    }
}
