//! Catches interface that doesn't fit the screen, for CI to run at phone size.
//!
//! `SEA_KEEPER_LAYOUT_CHECK=out` opens screens one after another and, once each settles,
//! looks at every node on screen and lists the ones that:
//!
//! - **run off the screen**: part of the node is outside the window and nothing clips it,
//! - **are cut off**: part of the node is hidden by a panel that clips without scrolling, or
//! - **spill text**: the text is wider than its box (and nothing clips it).
//!
//! Content hidden by a panel that scrolls is fine: it can be scrolled to. Each screen writes
//! `out/<lang>-<screen>.txt` and `.png`; `out/report.txt` sums them up. Then the game quits,
//! with exit code 1 when anything was listed.
//!
//! - `SEA_KEEPER_LAYOUT_SCREENS=title,new,settings-general` picks the screens. On the title:
//!   `title`, `new`, `worlds`, `challenges`, `credits` and `settings-<page>`. In a game (with
//!   `SEA_KEEPER_START`, see `devshot.rs`): `hud`, `challenge` (the card unfolded), `zone` and
//!   `species` (the right drawer unfolded, every depth layer open), `log` (the left panel), `menu`,
//!   `settings-<page>`, `codex`, `pranks`, `stats` and `achievements`. Left out, it checks
//!   whatever is on screen once (`current`).
//! - `SEA_KEEPER_LAYOUT_LANGS=en,ko,...` (or `all`) checks every screen in each language.
//!   `SEA_KEEPER_LAYOUT_FIRST_ONLY=stats,pranks` checks those screens in the first language
//!   only, to save time.
//! - `SEA_KEEPER_LAYOUT_WAIT` sets how many seconds the first screen gets to settle
//!   (default 6); later ones get a third of that.
//!
//! A node that is meant to sit partly off screen carries [`MayOverflow`] (labels pinned to the
//! sea are skipped the same way), which skips it and everything in it.

use crate::AppState;
use crate::i18n::{CurrentLang, Lang};
use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::text::TextLayoutInfo;
use bevy::window::PrimaryWindow;
use std::collections::HashMap;
use std::fmt::Write as _;

/// Skip this node and everything in it: it is meant to sit partly off screen.
#[derive(Component, Default)]
pub struct MayOverflow;

/// How far (physical pixels) a node may poke out before it counts. Rounding alone moves
/// edges by a pixel or so.
const SLACK: f32 = 2.0;

/// How far (interface pixels) wrapped text may measure wider than its box: the measured
/// width can include a trailing space at a wrap.
const TEXT_SLACK: f32 = 8.0;

/// How long (seconds) each settled screen is watched for problems: past two drawer
/// rebuilds (it rebuilds twice a second). Software rendering is slow, so frames are few.
const WATCH_SECS: f32 = 1.2;

#[derive(Resource)]
struct Check {
    dir: String,
    steps: Vec<(Lang, String)>,
    step: usize,
    wait: f32,
    /// Seconds and frames since this step's screen opened.
    settled: f32,
    frames: u32,
    /// Frames since this step's screenshot was asked for.
    shot: Option<u32>,
    report: String,
    problems: usize,
    /// Problems seen so far on this screen, over the time it is watched.
    seen: Vec<String>,
    watched: f32,
}

pub struct LayoutCheckPlugin;

impl Plugin for LayoutCheckPlugin {
    fn build(&self, app: &mut App) {
        let Ok(dir) = crate::appenv::var("LAYOUT_CHECK") else {
            return;
        };
        let wait = crate::appenv::var("LAYOUT_WAIT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(6.0);
        let screens: Vec<String> = crate::appenv::var("LAYOUT_SCREENS")
            .unwrap_or_else(|_| "current".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let langs: Vec<Option<Lang>> = match crate::appenv::var("LAYOUT_LANGS") {
            Ok(v) if v == "all" => Lang::ALL.into_iter().map(Some).collect(),
            Ok(v) => v.split(',').map(Lang::from_code).collect(),
            Err(_) => vec![None],
        };
        let first_only: Vec<String> = crate::appenv::var("LAYOUT_FIRST_ONLY")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let mut steps = Vec::new();
        for (i, l) in langs.iter().enumerate() {
            let lang = l.unwrap_or_default();
            for s in &screens {
                if i == 0 || !first_only.contains(s) {
                    steps.push((lang, s.clone()));
                }
            }
        }
        let _ = std::fs::create_dir_all(&dir);
        app.insert_resource(Check {
            dir,
            steps,
            step: 0,
            wait,
            settled: 0.0,
            frames: 0,
            shot: None,
            report: String::new(),
            problems: 0,
            seen: Vec::new(),
            watched: 0.0,
        })
        .insert_resource(KeepLang(langs.first().copied().flatten().is_none()))
        .add_systems(Startup, light_graphics)
        .add_systems(Last, run_check);
    }
}

/// The check looks at the interface, not the sea: draw the sea as cheaply as the game can,
/// and never slow the frame rate down, so screens settle quickly in software rendering.
fn light_graphics(mut settings: ResMut<crate::settings::Settings>) {
    let g = &mut settings.graphics;
    *g = crate::graphics::Graphics::preset(crate::graphics::Preset::Low);
    g.render_scale = 0.5;
    g.background_saver = false;
    g.frame_cap = 0;
}

/// No languages were named: check in whatever language the game starts in.
#[derive(Resource)]
struct KeepLang(bool);

fn run_check(world: &mut World) {
    let state = *world.resource::<State<AppState>>().get();
    let dt = world.resource::<Time<Real>>().delta_secs();
    let target = if crate::appenv::var("START").is_ok() {
        AppState::Playing
    } else {
        AppState::Menu
    };
    if state != target {
        let mut c = world.resource_mut::<Check>();
        c.settled = 0.0;
        c.frames = 0;
        return;
    }
    let (step, shot, settled, frames, wait) = {
        let c = world.resource::<Check>();
        (c.step, c.shot, c.settled, c.frames, c.wait)
    };
    let Some((lang, screen)) = world.resource::<Check>().steps.get(step).cloned() else {
        finish(world);
        return;
    };
    let lang = if world.resource::<KeepLang>().0 {
        world.resource::<CurrentLang>().0
    } else {
        lang
    };
    if let Some(n) = shot {
        // Give the screenshot a few frames before the next screen opens.
        let mut c = world.resource_mut::<Check>();
        if n < 4 {
            c.shot = Some(n + 1);
        } else {
            c.shot = None;
            c.step += 1;
            c.settled = 0.0;
            c.frames = 0;
        }
        return;
    }
    if frames == 0 {
        open_screen(world, lang, &screen);
        draw_sea(world, false);
    }
    {
        let mut c = world.resource_mut::<Check>();
        c.settled += dt;
        c.frames += 1;
    }
    let need = if step == 0 { wait } else { wait / 3.0 };
    if settled < need || frames < 24 {
        return;
    }
    let name = format!("{}-{screen}", lang.code());
    // Settled: draw the sea again for the watch and the screenshot.
    draw_sea(world, true);
    // Watch the settled screen for a while, not one frame: panels that rebuild themselves
    // (the drawer does twice a second) can lay out wrong for a frame, which shows as flicker.
    {
        let found = find_problems(world);
        let mut c = world.resource_mut::<Check>();
        for p in found {
            let key = p.split(" at (").next().unwrap_or(&p).to_string();
            if !c
                .seen
                .iter()
                .any(|s| s.split(" at (").next() == Some(key.as_str()))
            {
                c.seen.push(p);
            }
        }
        c.watched += dt;
        if c.watched < WATCH_SECS {
            return;
        }
        c.watched = 0.0;
    }
    let problems = std::mem::take(&mut world.resource_mut::<Check>().seen);
    let mut text = String::new();
    let (w, h, f) = {
        let mut q = world.query_filtered::<&Window, With<PrimaryWindow>>();
        q.single(world)
            .map(|w| (w.width(), w.height(), w.scale_factor()))
            .unwrap_or_default()
    };
    let scale = world.resource::<UiScale>().0;
    let _ = writeln!(
        text,
        "{name}: window {w:.0} x {h:.0} (x{f:.3}), interface scale {scale:.2}, {} problem(s)",
        problems.len()
    );
    for p in &problems {
        let _ = writeln!(text, "  {p}");
    }
    let dir = world.resource::<Check>().dir.clone();
    let _ = std::fs::write(format!("{dir}/{name}.txt"), &text);
    if problems.is_empty() {
        info!("{text}");
    } else {
        error!("{text}");
    }
    world
        .commands()
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{dir}/{name}.png")));
    let mut c = world.resource_mut::<Check>();
    c.report.push_str(&text);
    c.problems += problems.len();
    c.shot = Some(0);
}

/// Software rendering spends most of each frame drawing the 3D sea, which the check doesn't
/// look at. The sea is switched off while a screen settles (about 3.5x more frames a second)
/// and back on for the watch and the screenshot, so screenshots still show it. Picking and
/// world-anchored labels don't need the camera to draw, and the interface has its own camera
/// because `light_graphics` sets a render scale below 100%.
fn draw_sea(world: &mut World, on: bool) {
    let mut q = world.query_filtered::<&mut Camera, With<crate::camera::MainCamera>>();
    for mut cam in q.iter_mut(world) {
        if cam.is_active != on {
            cam.is_active = on;
        }
    }
}

fn finish(world: &mut World) {
    let c = world.resource::<Check>();
    let summary = format!(
        "{} screen(s) checked, {} problem(s)\n{}",
        c.steps.len(),
        c.problems,
        c.report
    );
    let _ = std::fs::write(format!("{}/report.txt", c.dir), &summary);
    let code = if c.problems > 0 {
        AppExit::from_code(1)
    } else {
        AppExit::Success
    };
    info!("layout check done: {} problem(s)", c.problems);
    world.write_message(code);
}

/// Close every screen, then open this one (in this language).
fn open_screen(world: &mut World, lang: Lang, screen: &str) {
    if world.resource::<CurrentLang>().0 != lang {
        world.resource_scope(|world, mut current: Mut<CurrentLang>| {
            let mut settings = world.resource_mut::<crate::settings::Settings>();
            crate::i18n::choose_language(lang, &mut current, &mut settings);
        });
    }
    if screen == "current" {
        return;
    }
    let playing = *world.resource::<State<AppState>>().get() == AppState::Playing;
    {
        let mut s = world.resource_mut::<crate::settings::SettingsScreen>();
        s.open = false;
        s.pad_view = false;
        if let Some(tab) = screen.strip_prefix("settings-") {
            s.open = true;
            s.pad_view = tab == "controls-pad";
            if let Some(t) = crate::settings::Tab::named(tab) {
                s.tab = t;
            }
        }
    }
    if !playing {
        use super::menu::Page;
        world.resource_mut::<super::menu::MenuState>().page = match screen {
            "new" => Page::NewGame,
            "worlds" => Page::Worlds,
            "challenges" => Page::Challenges,
            "credits" => Page::Credits,
            _ => Page::Title,
        };
        return;
    }
    if screen == "species" && world.resource::<crate::view::Selection>().species.is_none() {
        // The commonest species in the sea, so the page has needs, losses and a food web.
        let sim = &world.resource::<crate::sim_plugin::SimRes>().0;
        let w = &sim.world;
        let top = (0..w.n_species).max_by(|&a, &b| {
            let total = |sp| (0..w.cells.len()).map(|c| w.pop(c, sp)).sum::<f64>();
            total(a).total_cmp(&total(b))
        });
        world.resource_mut::<crate::view::Selection>().species = top;
    }
    world.resource_mut::<super::GameMenu>().open = screen == "menu";
    world.resource_mut::<super::stats::StatsUi>().open = screen == "stats";
    world
        .resource_mut::<super::achievements::AchievementsOpen>()
        .0 = screen == "achievements";
    let mut ui = world.resource_mut::<super::UiState>();
    // Phones start with both side panels folded; these screens unfold one.
    ui.drawer_open = matches!(screen, "zone" | "species");
    ui.log_open = screen == "log";
    if screen == "zone" {
        ui.drawer_tab = super::DrawerTab::Zone;
        ui.open_layers = [true; sim::SLOTS];
    } else if screen == "species" {
        ui.drawer_tab = super::DrawerTab::Species;
    }
    ui.challenge_open = screen == "challenge";
    ui.codex_open = screen == "codex" || screen == "pranks";
    ui.codex_pranks = screen == "pranks";
}

/// One node that doesn't fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    OffScreen,
    CutOff,
    TextSpills,
    TextPastPanel,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::OffScreen => "runs off the screen",
            Kind::CutOff => "is cut off by a panel that doesn't scroll",
            Kind::TextSpills => "has text wider than its box",
            Kind::TextPastPanel => "has letters drawn past the edge of its panel",
        }
    }
}

/// Is the text wider than its box, or (right-to-left text, which can lay out past the box's
/// start) does any letter sit outside it?
fn text_spills(t: &TextLayoutInfo, node: &ComputedNode) -> bool {
    let slack = TEXT_SLACK / node.inverse_scale_factor();
    let width = node.content_box().width();
    t.size.x > width + slack
        || t.glyphs
            .iter()
            .any(|g| g.position.x < -slack || g.position.x > width + slack)
}

/// The box around every letter actually drawn, on screen (physical pixels). Glyph
/// positions are centres, relative to the top left of the node's content box.
fn ink_rect(t: &TextLayoutInfo, node: &ComputedNode, tf: &UiGlobalTransform) -> Option<Rect> {
    let origin = node.content_box().min;
    let mut ink: Option<Rect> = None;
    for g in &t.glyphs {
        let r = Rect::from_center_size(origin + g.position, g.atlas_info.rect.size());
        if r.width() <= 0.0 || r.height() <= 0.0 {
            continue;
        }
        let a = tf.transform_point2(r.min);
        let b = tf.transform_point2(r.max);
        let r = Rect::from_corners(a, b);
        ink = Some(ink.map_or(r, |i| i.union(r)));
    }
    ink
}

/// The node's bounding box on screen (physical pixels).
fn rect_of(node: &ComputedNode, tf: &UiGlobalTransform) -> Rect {
    let h = node.size() / 2.0;
    let corners = [
        Vec2::new(-h.x, -h.y),
        Vec2::new(h.x, -h.y),
        Vec2::new(-h.x, h.y),
        Vec2::new(h.x, h.y),
    ]
    .map(|c| tf.transform_point2(c));
    let mut r = Rect::from_corners(corners[0], corners[3]);
    for c in corners {
        r = r.union_point(c);
    }
    r
}

/// The part of `rect` that pokes outside `bound` on each axis (x, y), in physical pixels.
fn poke(rect: Rect, bound: Rect) -> Vec2 {
    Vec2::new(
        (bound.min.x - rect.min.x).max(rect.max.x - bound.max.x),
        (bound.min.y - rect.min.y).max(rect.max.y - bound.max.y),
    )
    .max(Vec2::ZERO)
}

type NodeData<'a> = (
    Entity,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a Node,
    Option<&'a InheritedVisibility>,
    Option<&'a ChildOf>,
    Option<&'a TextLayoutInfo>,
    Has<MayOverflow>,
    // A node with a background or a border reads as a panel: letters shouldn't leave it.
    Option<&'a BackgroundColor>,
    // Labels pinned to the sea go wherever the sea is.
    Has<crate::gods::Pinned>,
);

fn find_problems(world: &mut World) -> Vec<String> {
    let window = {
        let mut q = world.query_filtered::<&Window, With<PrimaryWindow>>();
        q.single(world).map(|w| {
            Rect::new(
                0.0,
                0.0,
                w.physical_width() as f32,
                w.physical_height() as f32,
            )
        })
    };
    let Ok(window) = window else {
        return vec!["no window".into()];
    };
    let mut state: SystemState<Query<NodeData>> = SystemState::new(world);
    let world: &World = world;
    let Ok(nodes) = state.get(world) else {
        return vec!["couldn't read the interface".into()];
    };
    let mut found: HashMap<Entity, Kind> = HashMap::new();
    for (e, node, tf, style, vis, _, text, _, _, _) in nodes.iter() {
        if vis.is_some_and(|v| !v.get()) || node.size().min_element() <= 0.0 {
            continue;
        }
        let rect = rect_of(node, tf);
        // Walk up: clips from panels, and whether something on the way opts out.
        let mut visible = rect;
        let ink = text.and_then(|t| ink_rect(t, node, tf));
        // How far the letters poke past the inside edge of the nearest panel around them.
        let mut past_panel = None::<f32>;
        // What the clipping panels met so far still let through.
        let mut clip = Rect::new(f32::MIN, f32::MIN, f32::MAX, f32::MAX);
        let mut nearest = [None::<OverflowAxis>; 2];
        let mut cut = Vec2::ZERO;
        let mut skip = false;
        let mut hidden = false;
        let mut up = Some(e);
        while let Some(a) = up {
            let Ok((_, an, atf, astyle, avis, parent, _, may, panel, pinned)) = nodes.get(a) else {
                break;
            };
            if may || pinned || avis.is_some_and(|v| !v.get()) {
                skip = true;
                break;
            }
            if a != e {
                // A folded (display: none) ancestor lays out to nothing.
                if an.size().min_element() <= 0.0 {
                    hidden = true;
                    break;
                }
                let mut bound = rect_of(an, atf);
                bound.min += an.border.min_inset;
                bound.max -= an.border.max_inset;
                let looks_like_panel =
                    panel.is_some_and(|b| b.0.alpha() > 0.0) || an.border.min_inset.x > 0.0;
                if looks_like_panel
                    && past_panel.is_none()
                    && let Some(ink) = ink
                {
                    // A panel that scrolls sideways may hold text wider than itself.
                    past_panel = Some(if astyle.overflow.x == OverflowAxis::Scroll {
                        0.0
                    } else {
                        // Only the letters still drawn (inside the clips met so far).
                        poke(ink.intersect(clip), bound).x
                    });
                }
                let p = poke(visible, bound);
                for (i, axis) in [astyle.overflow.x, astyle.overflow.y]
                    .into_iter()
                    .enumerate()
                {
                    if axis == OverflowAxis::Visible {
                        continue;
                    }
                    if nearest[i].is_none() {
                        nearest[i] = Some(axis);
                        if axis != OverflowAxis::Scroll {
                            cut[i] = p[i];
                        }
                    }
                    // What lies outside a clipping panel isn't drawn.
                    if i == 0 {
                        visible.min.x = visible.min.x.max(bound.min.x);
                        visible.max.x = visible.max.x.min(bound.max.x);
                        clip.min.x = clip.min.x.max(bound.min.x);
                        clip.max.x = clip.max.x.min(bound.max.x);
                    } else {
                        clip.min.y = clip.min.y.max(bound.min.y);
                        clip.max.y = clip.max.y.min(bound.max.y);
                        visible.min.y = visible.min.y.max(bound.min.y);
                        visible.max.y = visible.max.y.min(bound.max.y);
                    }
                }
            }
            up = parent.map(|p| p.parent());
        }
        if skip || hidden || visible.width() <= 0.0 || visible.height() <= 0.0 {
            continue;
        }
        let kind = if poke(visible, window).max_element() > SLACK {
            Some(Kind::OffScreen)
        } else if cut.max_element() > SLACK {
            Some(Kind::CutOff)
        } else if past_panel.is_some_and(|p| p > SLACK) {
            Some(Kind::TextPastPanel)
        } else if let Some(t) = text
            && nearest[0].is_none()
            && style.overflow.x == OverflowAxis::Visible
            && text_spills(t, node)
        {
            Some(Kind::TextSpills)
        } else {
            None
        };
        if let Some(k) = kind {
            found.insert(e, k);
        }
    }
    // Report only the outermost node of each problem: its children share it.
    let mut out = Vec::new();
    for (&e, &k) in &found {
        let Ok((_, node, tf, ..)) = nodes.get(e) else {
            continue;
        };
        let mut up = nodes.get(e).ok().and_then(|n| n.5).map(|p| p.parent());
        let mut inherited = false;
        while let Some(a) = up {
            if found.get(&a) == Some(&k) {
                inherited = true;
                break;
            }
            up = nodes.get(a).ok().and_then(|n| n.5).map(|p| p.parent());
        }
        if inherited {
            continue;
        }
        let r = rect_of(node, tf);
        out.push((e, k, r));
    }
    out.sort_by(|a, b| {
        (a.2.min.y, a.2.min.x)
            .partial_cmp(&(b.2.min.y, b.2.min.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out.into_iter()
        .map(|(e, k, r)| {
            format!(
                "{} {} at ({:.0}, {:.0}) size {:.0} x {:.0}",
                describe(world, e),
                k.label(),
                r.min.x,
                r.min.y,
                r.width(),
                r.height()
            )
        })
        .collect()
}

/// A short name for a node: the game's own components on it, and the first text in it.
fn describe(world: &World, e: Entity) -> String {
    let mut parts: Vec<String> = world
        .inspect_entity(e)
        .map(|infos| {
            infos
                .filter_map(|i| {
                    let name = i.1.name().to_string();
                    name.starts_with("sea_keeper::")
                        .then(|| name.rsplit("::").next().unwrap_or(&name).to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    parts.retain(|p| !p.is_empty());
    let label = if parts.is_empty() {
        "node".to_string()
    } else {
        parts.join("+")
    };
    match first_text(world, e, 0) {
        Some(t) => format!("{label} \"{t}\""),
        None => label,
    }
}

fn first_text(world: &World, e: Entity, depth: u32) -> Option<String> {
    if let Some(t) = world.get::<Text>(e)
        && !t.0.trim().is_empty()
    {
        let s: String = t.0.chars().take(40).collect();
        return Some(s.replace('\n', " "));
    }
    if let Some(t) = world.get::<TextSpan>(e)
        && !t.0.trim().is_empty()
    {
        return Some(t.0.chars().take(40).collect());
    }
    if depth > 6 {
        return None;
    }
    world
        .get::<Children>(e)?
        .iter()
        .find_map(|c| first_text(world, c, depth + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poke_measures_each_side() {
        let bound = Rect::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(poke(Rect::new(10.0, 10.0, 90.0, 90.0), bound), Vec2::ZERO);
        assert_eq!(
            poke(Rect::new(-5.0, 10.0, 90.0, 130.0), bound),
            Vec2::new(5.0, 30.0)
        );
    }
}
