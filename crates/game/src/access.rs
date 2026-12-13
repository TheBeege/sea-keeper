//! Accessibility: a colour-blind-safe palette, captions for sounds, reduced motion and a
//! high-contrast interface. The choices live in `Settings::access`.
//!
//! Colour helpers all over the UI are plain functions with no access to resources, so the
//! current choices are mirrored into atomics that any code can read. When a choice changes,
//! `CurrentLang` is marked changed, which makes every panel rebuild with the new colours
//! (they already rebuild on a language change).

use crate::AppState;
use crate::i18n::CurrentLang;
use crate::settings::Settings;
use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// Which colours the map layers, the log and species states use.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Palette {
    /// Weather-forecast ramp and the designed category colours.
    #[default]
    Standard,
    /// A viridis ramp (lightness rises steadily, so it reads for every common colour
    /// blindness and in greyscale) and Okabe–Ito category colours.
    ColourSafe,
}

impl Palette {
    pub const ALL: [Palette; 2] = [Palette::Standard, Palette::ColourSafe];

    pub fn text_id(self) -> &'static str {
        match self {
            Palette::Standard => "access-palette-standard",
            Palette::ColourSafe => "access-palette-safe",
        }
    }
}

/// The player's accessibility choices. Missing fields in an older file take their defaults.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessSettings {
    pub palette: Palette,
    /// Show a short line of text for each sound cue and animal call.
    pub captions: bool,
    /// Cut the camera instead of gliding, and keep power ripples still.
    pub reduce_motion: bool,
    /// Opaque panels, brighter text and visible outlines.
    pub high_contrast: bool,
}

static PALETTE: AtomicU8 = AtomicU8::new(0);
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);
static HIGH_CONTRAST: AtomicBool = AtomicBool::new(false);

fn store(a: &AccessSettings) {
    PALETTE.store(
        Palette::ALL
            .iter()
            .position(|p| *p == a.palette)
            .unwrap_or(0) as u8,
        Ordering::Relaxed,
    );
    REDUCE_MOTION.store(a.reduce_motion, Ordering::Relaxed);
    HIGH_CONTRAST.store(a.high_contrast, Ordering::Relaxed);
}

pub fn palette() -> Palette {
    Palette::ALL
        .get(PALETTE.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or_default()
}

pub fn colour_safe() -> bool {
    palette() == Palette::ColourSafe
}

/// Camera glides become cuts and effects hold still.
pub fn reduce_motion() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

pub fn high_contrast() -> bool {
    HIGH_CONTRAST.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------------------
// Colour-blind-safe colours
// ---------------------------------------------------------------------------------------

/// Viridis from 0.2 up (the darkest purples vanish against the night-blue sea).
pub const VIRIDIS: [(f32, [f32; 3]); 6] = [
    (0.0, [0.255, 0.267, 0.529]),
    (0.2, [0.200, 0.388, 0.553]),
    (0.4, [0.129, 0.561, 0.553]),
    (0.6, [0.231, 0.733, 0.459]),
    (0.8, [0.635, 0.855, 0.216]),
    (1.0, [0.992, 0.906, 0.145]),
];

/// Okabe–Ito colours, nudged lighter where needed to read on the dark panels.
pub mod okabe {
    use bevy::color::Color;
    pub const ORANGE: Color = Color::srgb(0.902, 0.624, 0.0);
    pub const SKY: Color = Color::srgb(0.337, 0.706, 0.914);
    pub const GREEN: Color = Color::srgb(0.12, 0.72, 0.55);
    pub const YELLOW: Color = Color::srgb(0.941, 0.894, 0.259);
    pub const VERMILLION: Color = Color::srgb(0.90, 0.42, 0.10);
    pub const PURPLE: Color = Color::srgb(0.85, 0.55, 0.72);
    pub const GREY: Color = Color::srgb(0.80, 0.83, 0.87);
}

// ---------------------------------------------------------------------------------------
// Captions
// ---------------------------------------------------------------------------------------

/// How long a caption stays up, seconds.
const CAPTION_SECS: f32 = 4.0;
/// Most captions shown at once; older ones give way.
const CAPTION_MAX: usize = 3;

/// Sounds that played, as caption text ids, with when they played (real seconds).
/// Audio pushes here whether or not captions are on; they only show when they are.
#[derive(Resource, Default)]
pub struct Captions {
    pending: Vec<&'static str>,
    shown: Vec<(&'static str, f32)>,
}

impl Captions {
    pub fn push(&mut self, id: &'static str) {
        if !self.pending.contains(&id) {
            self.pending.push(id);
        }
    }
}

#[derive(Component)]
struct CaptionRoot;

// ---------------------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------------------

pub struct AccessPlugin;

impl Plugin for AccessPlugin {
    fn build(&self, app: &mut App) {
        if let Some(s) = app.world().get_resource::<Settings>() {
            store(&s.access);
        }
        app.init_resource::<Captions>()
            .add_systems(PreUpdate, sync_choices)
            .add_systems(OnEnter(AppState::Playing), spawn_captions)
            .add_systems(OnExit(AppState::Playing), despawn_captions)
            .add_systems(Update, show_captions)
            .add_systems(
                PostUpdate,
                (
                    contrast::<BackgroundColor>,
                    contrast::<TextColor>,
                    contrast::<BorderColor>,
                ),
            );
    }
}

/// Mirror changed choices into the atomics and repaint the panels that use them.
fn sync_choices(
    settings: Res<Settings>,
    mut lang: ResMut<CurrentLang>,
    mut last: Local<Option<AccessSettings>>,
) {
    if last.as_ref() == Some(&settings.access) {
        return;
    }
    store(&settings.access);
    let colours_changed = last.as_ref().is_some_and(|l| {
        l.palette != settings.access.palette || l.high_contrast != settings.access.high_contrast
    });
    if colours_changed {
        lang.set_changed();
    }
    *last = Some(settings.access.clone());
}

fn spawn_captions(mut commands: Commands, old: Query<Entity, With<CaptionRoot>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    commands.spawn((
        CaptionRoot,
        GlobalZIndex(60),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(crate::ui::HUD_BOTTOM + 70.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
    ));
}

fn despawn_captions(
    mut commands: Commands,
    roots: Query<Entity, With<CaptionRoot>>,
    mut captions: ResMut<Captions>,
) {
    for e in &roots {
        commands.entity(e).despawn();
    }
    captions.pending.clear();
    captions.shown.clear();
}

/// The caption lines: newest at the bottom, each fading out over its last second.
fn show_captions(
    mut commands: Commands,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
    mut captions: ResMut<Captions>,
    root: Query<Entity, With<CaptionRoot>>,
    mut lines: Query<(&CaptionLine, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
) {
    let now = time.elapsed_secs();
    let c = &mut *captions;
    let mut changed = false;
    if !settings.access.captions {
        if !c.shown.is_empty() || !c.pending.is_empty() {
            c.shown.clear();
            c.pending.clear();
            changed = true;
        }
    } else {
        for id in c.pending.drain(..) {
            // The same sound again just keeps its line up longer.
            c.shown.retain(|(old, _)| *old != id);
            c.shown.push((id, now));
            changed = true;
        }
        let before = c.shown.len();
        c.shown.retain(|(_, t)| now - *t < CAPTION_SECS);
        let n = c.shown.len();
        if n > CAPTION_MAX {
            c.shown.drain(..n - CAPTION_MAX);
        }
        changed |= c.shown.len() != before;
    }
    let Ok(root) = root.single() else { return };
    if changed {
        commands.entity(root).despawn_children();
        commands.entity(root).with_children(|r| {
            for (i, (id, _)) in c.shown.iter().enumerate() {
                r.spawn((
                    CaptionLine(i),
                    Node {
                        padding: UiRect::axes(px(12), px(4)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
                ))
                .with_child((
                    Text::new(caption_text(id)),
                    crate::i18n::font(16.0),
                    TextColor(Color::WHITE),
                ));
            }
        });
        return;
    }
    // Fade each line out over its last second.
    for (line, mut bg, children) in &mut lines {
        let Some((_, t)) = c.shown.get(line.0) else {
            continue;
        };
        let a = (CAPTION_SECS - (now - t)).clamp(0.0, 1.0);
        bg.0 = bg.0.with_alpha(0.75 * a);
        for child in children {
            if let Ok(mut tc) = texts.get_mut(*child) {
                tc.0 = tc.0.with_alpha(a);
            }
        }
    }
}

#[derive(Component)]
struct CaptionLine(usize);

/// "[Distant whale song]", with the brackets outside the translation.
pub fn caption_text(id: &str) -> String {
    format!("[{}]", crate::i18n::t(id))
}

// ---------------------------------------------------------------------------------------
// High contrast
// ---------------------------------------------------------------------------------------

/// What the high-contrast pass did to a colour component: the colour the UI asked for
/// and the colour written in its place. When the UI writes again, the new value is
/// treated as the new original.
#[derive(Component)]
struct Hc<T: Send + Sync + 'static> {
    orig: T,
    written: T,
}

trait Contrast: Component<Mutability = Mutable> + Copy + PartialEq {
    fn boosted(&self) -> Self;
}

fn lum(c: Srgba) -> f32 {
    0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue
}

fn mix_white(c: Srgba, k: f32) -> Srgba {
    Srgba::new(
        c.red + (1.0 - c.red) * k,
        c.green + (1.0 - c.green) * k,
        c.blue + (1.0 - c.blue) * k,
        c.alpha,
    )
}

/// Dark, mostly opaque fills (panels, cards, toasts) go solid and darker; light and
/// faint fills (hover tints, buttons, bars) are left alone.
pub fn boost_fill(c: Color) -> Color {
    let s = c.to_srgba();
    if s.alpha < 0.5 || lum(s) > 0.25 {
        return c;
    }
    Color::srgba(
        s.red * 0.45,
        s.green * 0.45,
        s.blue * 0.45,
        s.alpha.max(0.97),
    )
}

/// Text goes fully opaque; grey text turns white and coloured text much lighter.
pub fn boost_text(c: Color) -> Color {
    let s = c.to_srgba();
    if s.alpha <= 0.0 {
        return c;
    }
    let (hi, lo) = (
        s.red.max(s.green).max(s.blue),
        s.red.min(s.green).min(s.blue),
    );
    // Dark text sits on a light fill (such as a primary button): keep it dark.
    if lum(s) < 0.2 {
        return Color::srgba(s.red * 0.5, s.green * 0.5, s.blue * 0.5, 1.0);
    }
    let out = if hi - lo < 0.25 {
        Srgba::WHITE
    } else {
        mix_white(s, 0.35)
    };
    Color::Srgba(out.with_alpha(1.0))
}

/// Outlines become clearly visible.
pub fn boost_line(c: Color) -> Color {
    let s = c.to_srgba();
    if s.alpha <= 0.0 {
        return c;
    }
    Color::Srgba(mix_white(s, 0.3).with_alpha(s.alpha.max(0.85)))
}

impl Contrast for BackgroundColor {
    fn boosted(&self) -> Self {
        BackgroundColor(boost_fill(self.0))
    }
}

impl Contrast for TextColor {
    fn boosted(&self) -> Self {
        TextColor(boost_text(self.0))
    }
}

impl Contrast for BorderColor {
    fn boosted(&self) -> Self {
        BorderColor {
            top: boost_line(self.top),
            right: boost_line(self.right),
            bottom: boost_line(self.bottom),
            left: boost_line(self.left),
        }
    }
}

/// Swap UI colours for high-contrast ones while the option is on, and put them back
/// when it goes off. Runs after the UI has written its colours for the frame.
#[allow(clippy::type_complexity)]
fn contrast<T: Contrast>(
    mut commands: Commands,
    mut q: ParamSet<(
        Query<(Entity, &mut T, Option<&mut Hc<T>>), Changed<T>>,
        Query<(Entity, &mut T, Option<&mut Hc<T>>)>,
    )>,
    mut was_on: Local<bool>,
) {
    let on = high_contrast();
    let flipped = on != *was_on;
    *was_on = on;
    if flipped && !on {
        for (e, mut c, hc) in &mut q.p1() {
            if let Some(hc) = hc {
                if *c == hc.written {
                    *c = hc.orig;
                }
                commands.entity(e).remove::<Hc<T>>();
            }
        }
        return;
    }
    if !on {
        return;
    }
    let mut apply = |e: Entity, mut c: Mut<T>, hc: Option<Mut<Hc<T>>>| {
        if let Some(hc) = &hc
            && *c == hc.written
        {
            return;
        }
        let orig = *c;
        let new = orig.boosted();
        if new != orig {
            *c = new;
        }
        match hc {
            Some(mut hc) => {
                hc.orig = orig;
                hc.written = new;
            }
            None => {
                commands.entity(e).insert(Hc { orig, written: new });
            }
        }
    };
    if flipped {
        for (e, c, hc) in &mut q.p1() {
            apply(e, c, hc);
        }
    } else {
        for (e, c, hc) in &mut q.p0() {
            apply(e, c, hc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_files_get_defaults() {
        let a: AccessSettings = ron::from_str("(captions: true)").unwrap();
        assert!(a.captions);
        assert_eq!(a.palette, Palette::Standard);
        assert!(!a.high_contrast && !a.reduce_motion);
    }

    #[test]
    fn viridis_gets_lighter() {
        let l = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for w in VIRIDIS.windows(2) {
            assert!(l(w[1].1) > l(w[0].1), "lightness must rise along the ramp");
        }
    }

    #[test]
    fn contrast_boosts_are_stable() {
        let panel = crate::ui::theme::PANEL;
        let solid = boost_fill(panel).to_srgba();
        assert!(solid.alpha >= 0.97);
        assert_eq!(boost_text(crate::ui::theme::QUIET).to_srgba(), Srgba::WHITE);
        // Faint tints and dark-on-light text are kept as they are (or darker).
        let tint = Color::srgba(0.3, 0.8, 0.7, 0.18);
        assert_eq!(boost_fill(tint), tint);
        assert!(lum(boost_text(crate::ui::theme::ON_ACCENT).to_srgba()) < 0.1);
    }
}
