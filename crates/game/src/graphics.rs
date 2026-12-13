//! Graphics quality: a preset, render resolution, a frame-rate limit, and switches for the
//! effects that cost the most (antialiasing, glow, haze, marine snow and light shafts,
//! creature draw distance and crowd size). Everything applies live, without a restart.
//!
//! Nothing has been measured on a real graphics card yet, so the presets are educated
//! guesses: High is the look the game has always had, Medium trims creature counts and
//! particles, Low also drops glow and antialiasing and draws the sea at 75% resolution.
//!
//! Render resolution below 100% draws the 3D view into a smaller image, which a second
//! camera stretches over the window under the interface, so text stays sharp.

use crate::camera::MainCamera;
use crate::settings::{
    Settings, SettingsAction, divider, note, percent_text, stepper_row, switch_row, text,
};
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::image::ImageSampler;
use bevy::pbr::DistanceFog;
use bevy::picking::Pickable;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::render::view::Msaa;
use bevy::ui::IsDefaultUiCamera;
use bevy::window::{PrimaryWindow, WindowRef};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------------------

/// A three-step detail level for one effect.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Level {
    Low,
    Medium,
    High,
}

impl Level {
    const ALL: [Level; 3] = [Level::Low, Level::Medium, Level::High];

    fn text_id(self) -> &'static str {
        match self {
            Level::Low => "settings-graphics-low",
            Level::Medium => "settings-graphics-medium",
            Level::High => "settings-graphics-high",
        }
    }

    fn step(self, dir: i8) -> Level {
        let i = Level::ALL.iter().position(|l| *l == self).unwrap_or(2) as i32;
        Level::ALL[(i + dir as i32).clamp(0, 2) as usize]
    }
}

/// Frame-rate limits offered; 0 is no limit.
pub const FRAME_CAPS: [u32; 8] = [0, 30, 60, 75, 90, 120, 144, 240];

/// Frame rate while another window has focus, with "save power in the background" on.
const BACKGROUND_FPS: u32 = 20;

/// Render resolution limits.
const SCALE_MIN: f32 = 0.5;
const SCALE_STEP: f32 = 0.05;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Graphics {
    /// Share of the window's pixels the 3D view is drawn at (0.5..=1).
    pub render_scale: f32,
    /// Frames per second, 0 for no limit (vsync still applies).
    pub frame_cap: u32,
    /// Drop to a low frame rate while another window has focus.
    pub background_saver: bool,
    /// 4x MSAA on the 3D view.
    pub antialiasing: bool,
    /// The glow around vents, lanternfish and krill.
    pub bloom: bool,
    /// Distance fog. Off shows the far side of the map crisply.
    pub haze: bool,
    /// Marine snow density, and light shafts at Medium and up.
    pub particles: Level,
    /// How far from the camera's focus creatures are modeled.
    pub creature_distance: Level,
    /// Most creature models in one zone layer.
    pub crowds: Level,
}

impl Default for Graphics {
    fn default() -> Self {
        Graphics {
            frame_cap: 0,
            background_saver: true,
            haze: true,
            ..Graphics::preset(Preset::High)
        }
    }
}

/// Quality presets. A preset sets the detail settings; frame cap, background saving and
/// haze are left alone. `Custom` is shown when the details match no preset.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Low,
    Medium,
    High,
    Custom,
}

impl Preset {
    const CHOOSABLE: [Preset; 3] = [Preset::Low, Preset::Medium, Preset::High];

    fn text_id(self) -> &'static str {
        match self {
            Preset::Low => "settings-graphics-low",
            Preset::Medium => "settings-graphics-medium",
            Preset::High => "settings-graphics-high",
            Preset::Custom => "settings-graphics-custom",
        }
    }
}

impl Graphics {
    /// A preset's detail settings (frame cap, background saving and haze at defaults).
    pub fn preset(p: Preset) -> Graphics {
        let base = Graphics {
            render_scale: 1.0,
            frame_cap: 0,
            background_saver: true,
            antialiasing: true,
            bloom: true,
            haze: true,
            particles: Level::High,
            creature_distance: Level::High,
            crowds: Level::High,
        };
        match p {
            Preset::High | Preset::Custom => base,
            Preset::Medium => Graphics {
                particles: Level::Medium,
                creature_distance: Level::Medium,
                crowds: Level::Medium,
                ..base
            },
            Preset::Low => Graphics {
                render_scale: 0.75,
                antialiasing: false,
                bloom: false,
                particles: Level::Low,
                creature_distance: Level::Low,
                crowds: Level::Low,
                ..base
            },
        }
    }

    /// Switch the detail settings to a preset, keeping the player's own choices for
    /// frame cap, background saving and haze.
    pub fn apply_preset(&mut self, p: Preset) {
        *self = Graphics {
            frame_cap: self.frame_cap,
            background_saver: self.background_saver,
            haze: self.haze,
            ..Graphics::preset(p)
        };
    }

    /// The preset these settings match, or `Custom`.
    pub fn current_preset(&self) -> Preset {
        Preset::CHOOSABLE
            .into_iter()
            .find(|p| {
                let mut g = self.clone();
                g.apply_preset(*p);
                g == *self
            })
            .unwrap_or(Preset::Custom)
    }

    pub fn sanitized(mut self) -> Graphics {
        self.render_scale = if self.render_scale.is_finite() {
            // Snap to the slider's steps so the value always matches a preset exactly.
            ((self.render_scale.clamp(SCALE_MIN, 1.0) / SCALE_STEP).round() * SCALE_STEP)
                .clamp(SCALE_MIN, 1.0)
        } else {
            1.0
        };
        if self.frame_cap != 0 {
            self.frame_cap = self.frame_cap.clamp(15, 500);
        }
        self
    }

    /// Zones from the focus with full crowds, and with one stand-in each.
    pub fn creature_rings(&self) -> (i64, i64) {
        match self.creature_distance {
            Level::Low => (6, 12),
            Level::Medium => (9, 18),
            Level::High => (12, 24),
        }
    }

    /// Most models of one species in one zone layer.
    pub fn crowd_cap(&self) -> usize {
        match self.crowds {
            Level::Low => 2,
            Level::Medium => 4,
            Level::High => 8,
        }
    }

    /// How many of the four marine snow layers show.
    pub fn snow_layers(&self) -> usize {
        match self.particles {
            Level::Low => 1,
            Level::Medium => 2,
            Level::High => 4,
        }
    }

    pub fn light_shafts(&self) -> bool {
        self.particles != Level::Low
    }
}

// ---------------------------------------------------------------------------------------
// The settings page
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Switch {
    BackgroundSaver,
    Antialiasing,
    Bloom,
    Haze,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    Particles,
    CreatureDistance,
    Crowds,
}

/// A button on the Graphics page.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GraphicsAction {
    Preset(i8),
    Scale(i8),
    FrameCap(i8),
    Toggle(Switch),
    Step(Detail, i8),
}

impl GraphicsAction {
    pub fn apply(self, g: &mut Graphics) {
        match self {
            GraphicsAction::Preset(dir) => {
                let all = Preset::CHOOSABLE;
                let next = match all.iter().position(|p| *p == g.current_preset()) {
                    Some(i) => (i as i32 + dir as i32).rem_euclid(all.len() as i32) as usize,
                    // From custom settings, step to the nearest end.
                    None if dir > 0 => all.len() - 1,
                    None => 0,
                };
                g.apply_preset(all[next]);
            }
            GraphicsAction::Scale(dir) => {
                let v = g.render_scale + dir as f32 * SCALE_STEP;
                g.render_scale = ((v / SCALE_STEP).round() * SCALE_STEP).clamp(SCALE_MIN, 1.0);
            }
            GraphicsAction::FrameCap(dir) => {
                let cur = g.frame_cap;
                let n = FRAME_CAPS.len();
                let next = match FRAME_CAPS.iter().position(|c| *c == cur) {
                    Some(i) => (i as i32 + dir as i32).rem_euclid(n as i32) as usize,
                    None if dir > 0 => FRAME_CAPS.iter().position(|c| *c > cur).unwrap_or(0),
                    None => FRAME_CAPS.iter().rposition(|c| *c < cur).unwrap_or(0),
                };
                g.frame_cap = FRAME_CAPS[next];
            }
            GraphicsAction::Toggle(s) => {
                let v = match s {
                    Switch::BackgroundSaver => &mut g.background_saver,
                    Switch::Antialiasing => &mut g.antialiasing,
                    Switch::Bloom => &mut g.bloom,
                    Switch::Haze => &mut g.haze,
                };
                *v = !*v;
            }
            GraphicsAction::Step(d, dir) => {
                let v = match d {
                    Detail::Particles => &mut g.particles,
                    Detail::CreatureDistance => &mut g.creature_distance,
                    Detail::Crowds => &mut g.crowds,
                };
                *v = v.step(dir);
            }
        }
    }
}

fn frame_cap_text(cap: u32) -> String {
    if cap == 0 {
        text("settings-graphics-unlimited")
    } else {
        crate::i18n::tf(
            "settings-graphics-fps",
            &crate::targs! { "fps" => cap as i64 },
        )
    }
}

pub fn graphics_page(b: &mut ChildSpawnerCommands, s: &Settings) {
    let g = &s.graphics;
    let act = SettingsAction::Graphics;
    stepper_row(
        b,
        "settings-graphics-preset",
        act(GraphicsAction::Preset(-1)),
        act(GraphicsAction::Preset(1)),
        ("<", ">"),
        text(g.current_preset().text_id()),
    );
    stepper_row(
        b,
        "settings-graphics-scale",
        act(GraphicsAction::Scale(-1)),
        act(GraphicsAction::Scale(1)),
        ("-", "+"),
        percent_text(g.render_scale),
    );
    switch_row(
        b,
        "settings-graphics-aa",
        act(GraphicsAction::Toggle(Switch::Antialiasing)),
        g.antialiasing,
    );
    switch_row(
        b,
        "settings-graphics-bloom",
        act(GraphicsAction::Toggle(Switch::Bloom)),
        g.bloom,
    );
    for (id, d, level) in [
        (
            "settings-graphics-particles",
            Detail::Particles,
            g.particles,
        ),
        (
            "settings-graphics-distance",
            Detail::CreatureDistance,
            g.creature_distance,
        ),
        ("settings-graphics-crowds", Detail::Crowds, g.crowds),
    ] {
        stepper_row(
            b,
            id,
            act(GraphicsAction::Step(d, -1)),
            act(GraphicsAction::Step(d, 1)),
            ("<", ">"),
            text(level.text_id()),
        );
    }
    divider(b);
    switch_row(
        b,
        "settings-graphics-haze",
        act(GraphicsAction::Toggle(Switch::Haze)),
        g.haze,
    );
    stepper_row(
        b,
        "settings-graphics-frame-cap",
        act(GraphicsAction::FrameCap(-1)),
        act(GraphicsAction::FrameCap(1)),
        ("<", ">"),
        frame_cap_text(g.frame_cap),
    );
    switch_row(
        b,
        "settings-graphics-background",
        act(GraphicsAction::Toggle(Switch::BackgroundSaver)),
        g.background_saver,
    );
    note(b, "settings-graphics-note");
}

// ---------------------------------------------------------------------------------------
// Applying the settings
// ---------------------------------------------------------------------------------------

/// True while another window has focus. Stays false until the window has had focus once,
/// so headless runs (which never get focus) run at full speed.
#[derive(Resource, Default)]
pub struct InBackground {
    pub on: bool,
    ever_focused: bool,
}

/// The offscreen image the 3D view draws into below 100% render resolution, and the
/// camera and node that show it.
#[derive(Resource, Default)]
struct ScaledView {
    image: Option<Handle<Image>>,
    size: UVec2,
    present: Vec<Entity>,
}

/// Marks one of the four marine snow layers (0..4).
#[derive(Component)]
pub struct SnowLayer(pub usize);

/// Marks a light shaft.
#[derive(Component)]
pub struct LightShaft;

pub struct GraphicsPlugin;

impl Plugin for GraphicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InBackground>()
            .init_resource::<ScaledView>()
            .add_systems(
                Update,
                (
                    track_focus,
                    apply_camera_effects,
                    apply_render_scale,
                    apply_particles,
                ),
            )
            .add_systems(Last, frame_limiter);
    }
}

fn track_focus(windows: Query<&Window, With<PrimaryWindow>>, mut bg: ResMut<InBackground>) {
    let Ok(w) = windows.single() else {
        return;
    };
    if w.focused {
        bg.ever_focused = true;
    }
    let on = bg.ever_focused && !w.focused;
    if bg.on != on {
        bg.on = on;
    }
}

/// Fog colour as the camera spawns it; haze off makes it fully transparent.
const FOG_ALPHA: f32 = 1.0;

#[allow(clippy::type_complexity)]
fn apply_camera_effects(
    mut commands: Commands,
    settings: Res<Settings>,
    mut cams: Query<(Entity, &mut Msaa, Has<Bloom>, Option<&mut DistanceFog>), With<MainCamera>>,
) {
    let g = &settings.graphics;
    for (e, mut msaa, has_bloom, fog) in &mut cams {
        let want = if g.antialiasing {
            Msaa::Sample4
        } else {
            Msaa::Off
        };
        if *msaa != want {
            *msaa = want;
        }
        if has_bloom && !g.bloom {
            commands.entity(e).remove::<Bloom>();
        } else if !has_bloom && g.bloom {
            commands.entity(e).insert(crate::camera::bloom());
        }
        if let Some(mut fog) = fog {
            let a = if g.haze { FOG_ALPHA } else { 0.0 };
            if fog.color.alpha() != a {
                fog.color.set_alpha(a);
            }
        }
    }
}

/// Draw the 3D view into a smaller image when render resolution is below 100%.
#[allow(clippy::too_many_arguments)]
fn apply_render_scale(
    mut commands: Commands,
    settings: Res<Settings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cams: Query<&mut RenderTarget, With<MainCamera>>,
    mut images: ResMut<Assets<Image>>,
    mut view: ResMut<ScaledView>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok(mut target) = cams.single_mut() else {
        return;
    };
    let scale = settings.graphics.render_scale;
    let full = window.physical_size();
    if scale >= 0.999 || full.x == 0 || full.y == 0 {
        if view.image.is_some() {
            *target = RenderTarget::Window(WindowRef::Primary);
            for e in view.present.drain(..) {
                commands.entity(e).despawn();
            }
            view.image = None;
            view.size = UVec2::ZERO;
        }
        return;
    }
    let want = (full.as_vec2() * scale).round().max(Vec2::ONE).as_uvec2();
    if let Some(h) = &view.image {
        if view.size != want {
            if let Some(mut img) = images.get_mut(h) {
                img.resize(Extent3d {
                    width: want.x,
                    height: want.y,
                    depth_or_array_layers: 1,
                });
            }
            view.size = want;
        }
        return;
    }
    let mut img = Image::new_target_texture(want.x, want.y, TextureFormat::Rgba8UnormSrgb, None);
    img.sampler = ImageSampler::linear();
    let handle = images.add(img);
    *target = RenderTarget::Image(ImageRenderTarget::from(handle.clone()));
    let cam = commands
        .spawn((
            Camera2d,
            Camera {
                order: 1,
                ..default()
            },
            IsDefaultUiCamera,
        ))
        .id();
    let node = commands
        .spawn((
            ImageNode::new(handle.clone()),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            GlobalZIndex(i32::MIN),
            Pickable::IGNORE,
        ))
        .id();
    view.present = vec![cam, node];
    view.image = Some(handle);
    view.size = want;
}

#[allow(clippy::type_complexity)]
fn apply_particles(
    settings: Res<Settings>,
    mut snow: Query<(&SnowLayer, &mut Visibility), Without<LightShaft>>,
    mut shafts: Query<&mut Visibility, (With<LightShaft>, Without<SnowLayer>)>,
    added: Query<(), Or<(Added<SnowLayer>, Added<LightShaft>)>>,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let g = &settings.graphics;
    for (layer, mut v) in &mut snow {
        let want = if layer.0 < g.snow_layers() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != want {
            *v = want;
        }
    }
    let want = if g.light_shafts() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut shafts {
        if *v != want {
            *v = want;
        }
    }
}

/// Hold each frame to the frame-rate limit (and the background rate when unfocused).
fn frame_limiter(settings: Res<Settings>, bg: Res<InBackground>, mut last: Local<Option<Instant>>) {
    let g = &settings.graphics;
    let cap = match (bg.on && g.background_saver, g.frame_cap) {
        (true, 0) => BACKGROUND_FPS,
        (true, c) => c.min(BACKGROUND_FPS),
        (false, c) => c,
    };
    if cap > 0
        && let Some(prev) = *last
    {
        let target = Duration::from_secs_f64(1.0 / cap as f64);
        let spent = prev.elapsed();
        if spent < target {
            std::thread::sleep(target - spent);
        }
    }
    *last = Some(Instant::now());
}

/// A window cursor position in the main camera's viewport coordinates, which differ from
/// the window's when the view is drawn at a lower resolution.
pub fn cursor_in_view(window: &Window, camera: &Camera, cursor: Vec2) -> Vec2 {
    match camera.logical_viewport_size() {
        Some(view) if window.width() > 0.0 && window.height() > 0.0 => {
            cursor * view / Vec2::new(window.width(), window.height())
        }
        _ => cursor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_high_and_presets_round_trip() {
        assert_eq!(Graphics::default().current_preset(), Preset::High);
        for p in Preset::CHOOSABLE {
            let mut g = Graphics {
                frame_cap: 60,
                haze: false,
                ..Graphics::default()
            };
            g.apply_preset(p);
            assert_eq!(g.current_preset(), p);
            assert_eq!(g.frame_cap, 60, "presets keep the frame cap");
            assert!(!g.haze, "presets keep haze");
        }
    }

    #[test]
    fn changing_a_detail_makes_it_custom() {
        let mut g = Graphics::default();
        GraphicsAction::Toggle(Switch::Bloom).apply(&mut g);
        assert_eq!(g.current_preset(), Preset::Custom);
        GraphicsAction::Preset(-1).apply(&mut g);
        assert_eq!(g.current_preset(), Preset::Low);
        GraphicsAction::Preset(1).apply(&mut g);
        assert_eq!(g.current_preset(), Preset::Medium);
    }

    #[test]
    fn steppers_stay_in_range() {
        let mut g = Graphics::default();
        for _ in 0..20 {
            GraphicsAction::Scale(-1).apply(&mut g);
        }
        assert!((g.render_scale - SCALE_MIN).abs() < 1e-6);
        for _ in 0..20 {
            GraphicsAction::Scale(1).apply(&mut g);
        }
        assert_eq!(g.render_scale, 1.0);
        GraphicsAction::Step(Detail::Crowds, 1).apply(&mut g);
        assert_eq!(g.crowds, Level::High);
        GraphicsAction::FrameCap(-1).apply(&mut g);
        assert_eq!(g.frame_cap, *FRAME_CAPS.last().unwrap());
        GraphicsAction::FrameCap(1).apply(&mut g);
        assert_eq!(g.frame_cap, 0);
    }

    #[test]
    fn odd_files_are_cleaned_up() {
        let g = Graphics {
            render_scale: 0.633,
            frame_cap: 3,
            ..Graphics::default()
        }
        .sanitized();
        assert!((g.render_scale - 0.65).abs() < 1e-6);
        assert_eq!(g.frame_cap, 15);
    }

    #[test]
    fn every_label_has_english() {
        for id in [
            Preset::Custom.text_id(),
            "settings-graphics-unlimited",
            "settings-graphics-note",
        ]
        .into_iter()
        .chain(Level::ALL.map(Level::text_id))
        {
            assert_ne!(text(id), id);
        }
    }
}
