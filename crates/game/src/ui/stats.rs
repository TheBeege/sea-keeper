//! The world's stats and history: how the sea's life and Glory changed over the years, and a
//! timeline of its big moments. Opens from the in-game menu, the top bar and the codex.
//!
//! The record itself is kept by the sim (`sim::history`) and saved with the world. The graphs
//! are drawn on the CPU into a texture (lines, gridlines) with the labels as UI text on top,
//! and a crosshair and tooltip follow the mouse.

use super::layout::scroll_y;
use super::theme::*;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::sim_plugin::{ActiveWorld, SimRes};
use crate::targs;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::RelativeCursorPosition;
use bevy::ui_widgets::Activate;
use sim::history::{Mark, Milestone};
use sim::{Season, Sim, SpeciesState, TIERS};

/// Which graphs are showing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StatsView {
    #[default]
    Population,
    Glory,
}

/// Which entries the timeline shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimelineFilter {
    Life,
    Trouble,
    Olympus,
}

/// The stats screen's state.
#[derive(Resource, Default)]
pub struct StatsUi {
    pub open: bool,
    pub view: StatsView,
    /// One tier's species, or every tier summed (None).
    pub tier: Option<u8>,
    pub filter: Option<TimelineFilter>,
}

/// The stats screen's buttons.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum StatsAction {
    Open,
    Close,
    View(StatsView),
    Tier(Option<u8>),
    Filter(Option<TimelineFilter>),
    /// Close and show a species in the drawer.
    Species(usize),
    /// Close and fly to a zone.
    Zone(usize),
}

pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StatsUi>()
            .add_observer(on_stats_activate)
            .add_systems(Update, (update_screen, hover_charts).chain())
            .add_systems(OnExit(crate::AppState::Playing), close);
    }
}

#[derive(Component)]
struct StatsRoot;

/// The categorical palette for graph lines, in fixed order (checked for colour-blind
/// separation and contrast against the panel colour).
const SERIES: [Color; 8] = [
    Color::srgb(0.2, 0.549, 0.929),   // #338ced blue
    Color::srgb(0.906, 0.4, 0.141),   // #e76624 orange
    Color::srgb(0.0, 0.659, 0.533),   // #00a888 aqua
    Color::srgb(0.824, 0.557, 0.02),  // #d28e05 yellow
    Color::srgb(0.886, 0.302, 0.545), // #e24d8b magenta
    Color::srgb(0.039, 0.675, 0.137), // #0aac23 green
    Color::srgb(0.596, 0.529, 0.937), // #9887ef violet
    Color::srgb(0.922, 0.384, 0.388), // #eb6263 red
];
/// "Everything else" on a graph: neutral, so it never reads as one more species.
const OTHER: Color = QUIET;
/// The panel the graphs sit on.
const SURFACE: Color = Color::srgb(0.035, 0.082, 0.145);

/// Texture pixels per UI pixel, so lines stay crisp on high-DPI screens.
const TEX_SCALE: f32 = 2.0;

fn close(mut ui: ResMut<StatsUi>) {
    ui.open = false;
}

#[allow(clippy::too_many_arguments)]
fn on_stats_activate(
    ev: On<Activate>,
    actions: Query<&StatsAction>,
    mut ui: ResMut<StatsUi>,
    mut game_ui: ResMut<super::UiState>,
    mut selection: ResMut<crate::view::Selection>,
    mut cam: ResMut<crate::camera::OrbitCam>,
    mut menu: ResMut<super::GameMenu>,
    sim: Option<Res<SimRes>>,
) {
    let Ok(action) = actions.get(ev.entity).copied() else {
        return;
    };
    match action {
        StatsAction::Open => {
            ui.open = true;
            game_ui.layers_menu = false;
        }
        StatsAction::Close => ui.open = false,
        StatsAction::View(v) => ui.view = v,
        StatsAction::Tier(t) => ui.tier = t,
        StatsAction::Filter(f) => ui.filter = f,
        StatsAction::Species(s) => {
            ui.open = false;
            menu.open = false;
            game_ui.codex_open = false;
            selection.species = Some(s);
            game_ui.drawer_open = true;
            game_ui.drawer_tab = super::DrawerTab::Species;
            if let Some(sim) = &sim {
                game_ui.codex_branch = sim.0.data.species[s].branch;
            }
        }
        StatsAction::Zone(col) => {
            ui.open = false;
            menu.open = false;
            game_ui.codex_open = false;
            if let Some(sim) = &sim
                && col < sim.0.world.columns.len()
            {
                super::fly_to(&mut cam, &sim.0, col);
                selection.col = Some(col);
                game_ui.drawer_open = true;
                game_ui.drawer_tab = super::DrawerTab::Zone;
            }
        }
    }
}

/// What the screen was last built from, so it only rebuilds when something changes.
#[derive(PartialEq, Clone, Copy)]
struct BuiltFrom {
    samples: usize,
    last_tick: u64,
    milestones: usize,
    view: StatsView,
    tier: Option<u8>,
    filter: Option<TimelineFilter>,
}

#[allow(clippy::too_many_arguments)]
fn update_screen(
    mut commands: Commands,
    mut ui: ResMut<StatsUi>,
    photo: Option<Res<crate::photo::PhotoMode>>,
    sim: Option<Res<SimRes>>,
    world: Res<ActiveWorld>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    mut images: ResMut<Assets<Image>>,
    root: Query<Entity, With<StatsRoot>>,
    mut last: Local<Option<BuiltFrom>>,
) {
    // Photo mode puts the whole interface away, this screen included.
    if ui.open && photo.is_some_and(|p| p.on) {
        ui.open = false;
    }
    let Some(sim) = sim.filter(|_| ui.open) else {
        for e in &root {
            commands.entity(e).despawn();
        }
        *last = None;
        return;
    };
    let h = &sim.0.history;
    let now = BuiltFrom {
        samples: h.samples.len(),
        last_tick: h.samples.last().map_or(0, |s| s.tick),
        milestones: h.milestones.len(),
        view: ui.view,
        tier: ui.tier,
        filter: ui.filter,
    };
    if *last == Some(now) && !lang.is_changed() && !root.is_empty() {
        return;
    }
    *last = Some(now);
    for e in &root {
        commands.entity(e).despawn();
    }
    let s = &sim.0;
    let name = world.0.as_ref().map(|(_, m)| m.name.clone());
    commands
        .spawn((
            StatsRoot,
            BlocksWorld,
            GlobalZIndex(95),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(28)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.02, 0.05, 0.75)),
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: percent(100),
                    max_width: px(1240),
                    height: percent(100),
                    max_height: px(880),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                    padding: UiRect::all(px(20)),
                    ..panel_node(18.0)
                },
                BackgroundColor(SURFACE),
                BorderColor::all(LINE),
            ))
            .with_children(|p| {
                header(p, s, name, &icons);
                tiles(p, s);
                p.spawn(Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    column_gap: px(18),
                    ..default()
                })
                .with_children(|row| {
                    // The graph's height follows its width, so on a short screen the column
                    // scrolls rather than running off the bottom.
                    row.spawn(scroll_y(Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(10),
                        ..default()
                    }))
                    .with_children(|left| graphs(left, s, &ui, &icons, &mut images));
                    row.spawn((
                        Node {
                            width: px(380),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(10),
                            padding: UiRect::all(px(12)),
                            ..panel_node(12.0)
                        },
                        BackgroundColor(CARD),
                        BorderColor::all(LINE),
                    ))
                    .with_children(|right| timeline(right, s, &ui, &icons));
                });
            });
        });
}

fn header(p: &mut ChildSpawnerCommands, s: &Sim, name: Option<String>, icons: &Icons) {
    p.spawn(Node {
        column_gap: px(10),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|h| {
        h.spawn(icons.node(Icon::Chart, 24.0, TEAL));
        h.spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|v| {
            v.spawn(heading(t("stats-title"), 22.0, INK));
            let when = tf(
                "top-season",
                &targs! { "season" => i18n::season(s.season()), "year" => s.year() as i64 },
            );
            let sub = match name {
                Some(n) => format!("{n} · {when}"),
                None => when,
            };
            v.spawn(text(sub, 12.0, QUIET));
        });
        h.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        h.spawn(button_base(
            super::gazette::GazetteAction::Open(None),
            ButtonLook::OUTLINE,
            row_node(36.0),
        ))
        .with_children(|b| {
            b.spawn(icons.node(Icon::News, 14.0, INK));
            b.spawn(text(t("gz-open"), 13.0, INK));
        });
        h.spawn(button_base(
            StatsAction::Close,
            ButtonLook::OUTLINE,
            row_node(36.0),
        ))
        .with_children(|b| {
            b.spawn(icons.node(Icon::Close, 14.0, INK));
            b.spawn(text(t("codex-close"), 13.0, INK));
        });
    });
}

/// The headline numbers: how long, how many species ever, how many now, Glory earned.
fn tiles(p: &mut ChildSpawnerCommands, s: &Sim) {
    let h = &s.history;
    let years = (s.tick.saturating_sub(h.start_tick)) as f64 / (s.ticks_per_season() * 4) as f64;
    let ever = h
        .milestones
        .iter()
        .filter(|m| matches!(m.mark, Mark::Settled(_)))
        .count()
        .max(
            s.rules
                .iter()
                .filter(|r| r.state == SpeciesState::Established)
                .count(),
        );
    let living = s
        .rules
        .iter()
        .filter(|r| r.state == SpeciesState::Established)
        .count();
    let peak = h
        .samples
        .iter()
        .map(|x| x.pop.iter().filter(|v| **v > 0.0).count())
        .max()
        .unwrap_or(0);
    p.spawn(Node {
        column_gap: px(12),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        ..default()
    })
    .with_children(|r| {
        let tile = |r: &mut ChildSpawnerCommands, value: String, label: String, color: Color| {
            r.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(14), px(8)),
                    min_width: px(150),
                    flex_grow: 1.0,
                    ..panel_node(10.0)
                },
                BackgroundColor(CARD),
                BorderColor::all(LINE),
            ))
            .with_children(|c| {
                c.spawn(heading(value, 22.0, color));
                c.spawn(text(label, 12.0, QUIET));
            });
        };
        tile(r, format!("{years:.1}"), t("stats-years"), INK);
        tile(r, living.to_string(), t("stats-living"), GREEN);
        tile(r, ever.to_string(), t("stats-ever"), BLUE);
        tile(r, peak.to_string(), t("stats-peak"), TEAL);
        tile(r, fmt_num(h.earned), t("stats-earned"), GOLD);
    });
}

/// A small toggle chip; `on` shows it as chosen.
fn toggle(
    p: &mut ChildSpawnerCommands,
    action: StatsAction,
    label: String,
    on: bool,
    swatch: Option<Color>,
) {
    let look = if on {
        ButtonLook {
            normal: alpha(TEAL, 0.28),
            border: alpha(TEAL, 0.7),
            ..ButtonLook::OUTLINE
        }
    } else {
        ButtonLook::OUTLINE
    };
    p.spawn(button_base(
        action,
        look,
        Node {
            height: px(28),
            padding: UiRect::horizontal(px(10)),
            column_gap: px(6),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(999)),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|b| {
        if let Some(c) = swatch {
            b.spawn((
                Node {
                    width: px(10),
                    height: px(10),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(c),
            ));
        }
        b.spawn(text(label, 12.0, if on { INK } else { BODY }));
    });
}

fn graphs(
    p: &mut ChildSpawnerCommands,
    s: &Sim,
    ui: &StatsUi,
    icons: &Icons,
    images: &mut Assets<Image>,
) {
    // View tabs.
    p.spawn(Node {
        column_gap: px(8),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|r| {
        for (v, key, icon) in [
            (StatsView::Population, "stats-population", Icon::Fish),
            (StatsView::Glory, "stats-glory", Icon::Glory),
        ] {
            let on = ui.view == v;
            p_tab(r, StatsAction::View(v), t(key), icon, on, icons);
        }
    });
    let h = &s.history;
    if h.samples.len() < 2 {
        p.spawn((
            Node {
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..panel_node(12.0)
            },
            BorderColor::all(LINE),
            children![text(t("stats-empty"), 14.0, QUIET)],
        ));
        return;
    }
    match ui.view {
        StatsView::Population => {
            let tiers = tier_series(s);
            // Tier chips: one per tier that has had life, and "every tier".
            p.spawn(Node {
                column_gap: px(6),
                row_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            })
            .with_children(|r| {
                toggle(
                    r,
                    StatsAction::Tier(None),
                    t("stats-all-tiers"),
                    ui.tier.is_none(),
                    None,
                );
                for line in &tiers {
                    let tier = line.key as u8;
                    toggle(
                        r,
                        StatsAction::Tier(Some(tier)),
                        tf("moment-tier", &targs! { "tier" => tier as i64 }),
                        ui.tier == Some(tier),
                        Some(line.color),
                    );
                }
            });
            let (lines, note) = match ui.tier {
                None => (tiers, t("stats-by-tier-note")),
                Some(tier) => {
                    // Animals are drawn as headcounts; plants and microbes stay biomass.
                    let note = if tier_counted(s, tier) {
                        "stats-species-note-count"
                    } else {
                        "stats-species-note"
                    };
                    (species_series(s, tier), t(note))
                }
            };
            chart(p, s, lines, Scale::Log, 1.9, images);
            p.spawn(text(note, 11.0, QUIET));
        }
        StatsView::Glory => {
            let ticks: Vec<u64> = h.samples.iter().map(|x| x.tick).collect();
            let held = Series {
                key: 0,
                name: t("stats-glory-held"),
                color: GOLD,
                values: h.samples.iter().map(|x| Some(x.glory)).collect(),
            };
            // Glory earned per season between samples.
            let tps = s.ticks_per_season().max(1) as f32;
            let mut rate = vec![None];
            for w in h.samples.windows(2) {
                let seasons = (w[1].tick.saturating_sub(w[0].tick)) as f32 / tps;
                rate.push((seasons > 0.0).then(|| (w[1].earned - w[0].earned).max(0.0) / seasons));
            }
            debug_assert_eq!(rate.len(), ticks.len());
            let earned = Series {
                key: 1,
                name: t("stats-glory-rate"),
                color: TEAL,
                values: rate,
            };
            p.spawn(label(t("stats-glory-held"), QUIET));
            chart(p, s, vec![held], Scale::Linear, 3.4, images);
            p.spawn(label(t("stats-glory-rate"), QUIET));
            chart(p, s, vec![earned], Scale::Linear, 3.4, images);
        }
    }
}

fn p_tab(
    r: &mut ChildSpawnerCommands,
    action: StatsAction,
    label: String,
    icon: Icon,
    on: bool,
    icons: &Icons,
) {
    let look = if on {
        ButtonLook {
            normal: alpha(TEAL, 0.28),
            border: alpha(TEAL, 0.7),
            ..ButtonLook::OUTLINE
        }
    } else {
        ButtonLook::OUTLINE
    };
    r.spawn(button_base(action, look, row_node(34.0)))
        .with_children(|b| {
            b.spawn(icons.node(icon, 14.0, if on { TEAL } else { QUIET }));
            b.spawn(text(label, 13.0, if on { INK } else { BODY }));
        });
}

/// One line on a graph.
#[derive(Clone)]
struct Series {
    /// What it stands for (a tier or species index), so colours follow it.
    key: usize,
    name: String,
    color: Color,
    /// One value per sample; None where there's nothing to draw.
    values: Vec<Option<f32>>,
}

/// Total biomass of each tier that has ever had life.
fn tier_series(s: &Sim) -> Vec<Series> {
    let h = &s.history;
    (0..TIERS)
        .filter_map(|tier| {
            let members: Vec<usize> = (0..s.data.species.len())
                .filter(|&sp| (s.data.species[sp].tier as usize).min(TIERS - 1) == tier)
                .collect();
            let values: Vec<Option<f32>> = h
                .samples
                .iter()
                .map(|x| {
                    let v: f32 = members.iter().filter_map(|&sp| x.pop.get(sp)).sum();
                    (v > 0.0).then_some(v)
                })
                .collect();
            values.iter().any(|v| v.is_some()).then(|| Series {
                key: tier,
                name: tf("moment-tier", &targs! { "tier" => tier as i64 }),
                color: SERIES[tier % SERIES.len()],
                values,
            })
        })
        .collect()
}

/// Whether every species of a tier is shown as a headcount (every tier but producers).
fn tier_counted(s: &Sim, tier: u8) -> bool {
    s.data
        .species
        .iter()
        .filter(|d| (d.tier as usize).min(TIERS - 1) == tier as usize)
        .all(|d| d.counted())
}

/// The species of one tier: the seven biggest at their peak get their own line, the rest
/// share an "other" line.
fn species_series(s: &Sim, tier: u8) -> Vec<Series> {
    let h = &s.history;
    // What a line shows for one sample: animals in a tier of animals, else biomass.
    let counted = tier_counted(s, tier);
    let amount = |sp: usize, v: f32| -> f32 {
        let def = &s.data.species[sp];
        match def.biomass_per_head().filter(|_| counted) {
            Some(head) => (v as f64 / head) as f32,
            None => v,
        }
    };
    let members: Vec<(usize, f32)> = (0..s.data.species.len())
        .filter(|&sp| (s.data.species[sp].tier as usize).min(TIERS - 1) == tier as usize)
        .map(|sp| {
            let peak = h
                .samples
                .iter()
                .filter_map(|x| x.pop.get(sp).copied())
                .fold(0.0f32, f32::max);
            (sp, peak)
        })
        .filter(|(_, peak)| *peak > 0.0)
        .collect();
    let mut by_peak = members.clone();
    by_peak.sort_by(|a, b| b.1.total_cmp(&a.1));
    let shown_n = if members.len() <= SERIES.len() {
        members.len()
    } else {
        SERIES.len() - 1
    };
    let shown: Vec<usize> = by_peak[..shown_n].iter().map(|x| x.0).collect();
    // Colours go by species order, not rank, so a line keeps its colour as the sea changes.
    let mut out: Vec<Series> = members
        .iter()
        .map(|x| x.0)
        .filter(|sp| shown.contains(sp))
        .enumerate()
        .map(|(i, sp)| Series {
            key: sp,
            name: i18n::species_name(&s.data.species[sp]),
            color: SERIES[i % SERIES.len()],
            values: h
                .samples
                .iter()
                .map(|x| x.pop.get(sp).map(|&v| amount(sp, v)).filter(|v| *v > 0.0))
                .collect(),
        })
        .collect();
    let rest: Vec<usize> = members
        .iter()
        .map(|x| x.0)
        .filter(|sp| !shown.contains(sp))
        .collect();
    if !rest.is_empty() {
        out.push(Series {
            key: usize::MAX,
            name: tf("stats-other", &targs! { "count" => rest.len() as i64 }),
            color: OTHER,
            values: h
                .samples
                .iter()
                .map(|x| {
                    let v: f32 = rest
                        .iter()
                        .filter_map(|&sp| x.pop.get(sp).map(|&v| amount(sp, v)))
                        .sum();
                    (v > 0.0).then_some(v)
                })
                .collect(),
        });
    }
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scale {
    Linear,
    Log,
}

/// The value range a graph shows, and where its gridlines go.
#[derive(Clone, Debug, PartialEq)]
struct Axis {
    scale: Scale,
    lo: f32,
    hi: f32,
    ticks: Vec<f32>,
}

impl Axis {
    fn fit(scale: Scale, series: &[Series]) -> Axis {
        let vals = series
            .iter()
            .flat_map(|s| s.values.iter().flatten().copied());
        match scale {
            Scale::Linear => {
                let max = vals.fold(0.0f32, f32::max);
                let step = nice_step(max.max(1.0) / 4.0);
                let hi = (max / step).ceil().max(1.0) * step;
                let ticks = (0..=((hi / step).round() as usize))
                    .map(|i| i as f32 * step)
                    .collect();
                Axis {
                    scale,
                    lo: 0.0,
                    hi,
                    ticks,
                }
            }
            Scale::Log => {
                let (mut min, mut max) = (f32::INFINITY, 0.0f32);
                for v in vals.filter(|v| *v > 0.0) {
                    min = min.min(v);
                    max = max.max(v);
                }
                if max <= 0.0 {
                    min = 1.0;
                    max = 10.0;
                }
                let hi = max.log10().ceil().max(min.log10().floor() + 1.0);
                // At most eight decades, so tiny stragglers don't squash the rest.
                let lo = min.log10().floor().max(hi - 8.0);
                let ticks = (lo as i32..=hi as i32).map(|e| e as f32).collect();
                Axis {
                    scale,
                    lo,
                    hi,
                    ticks,
                }
            }
        }
    }

    /// Where a value sits, 0 at the bottom and 1 at the top.
    fn frac(&self, v: f32) -> f32 {
        let x = match self.scale {
            Scale::Linear => v,
            Scale::Log => v.max(1e-30).log10(),
        };
        ((x - self.lo) / (self.hi - self.lo).max(1e-6)).clamp(0.0, 1.0)
    }

    fn tick_label(&self, tick: f32) -> String {
        match self.scale {
            Scale::Linear => fmt_num(tick as f64),
            Scale::Log => fmt_num(10f64.powf(tick as f64)),
        }
    }
}

/// 1, 2 or 5 times a power of ten, at least `raw`.
fn nice_step(raw: f32) -> f32 {
    let mag = 10f32.powf(raw.max(1e-6).log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if m * mag >= raw {
            return m * mag;
        }
    }
    10.0 * mag
}

/// Short numbers: 3.2, 45, 1.2k, 3.4M.
fn fmt_num(v: f64) -> String {
    let a = v.abs();
    if a >= 1e9 {
        format!("{:.1}B", v / 1e9)
    } else if a >= 1e6 {
        format!("{:.1}M", v / 1e6)
    } else if a >= 1e4 {
        format!("{:.0}k", v / 1e3)
    } else if a >= 1e3 {
        format!("{:.1}k", v / 1e3)
    } else if a >= 10.0 || a == 0.0 {
        format!("{v:.0}")
    } else if a >= 0.01 {
        format!("{v:.2}")
    } else {
        format!("{v:.1e}")
    }
}

/// Fractional year (year 1 starts at tick 0).
fn year_of(s: &Sim, tick: u64) -> f32 {
    tick as f32 / (s.ticks_per_season() * 4).max(1) as f32 + 1.0
}

/// A graph's data, kept on its plot so the mouse can read values off it.
#[derive(Component)]
struct ChartData {
    ticks: Vec<u64>,
    series: Vec<Series>,
    tps: u64,
    crosshair: Entity,
    tooltip: Entity,
    hovered: Option<usize>,
}

/// One graph: a legend, the y labels, the plot, and the years along the bottom.
fn chart(
    p: &mut ChildSpawnerCommands,
    s: &Sim,
    series: Vec<Series>,
    scale: Scale,
    aspect: f32,
    images: &mut Assets<Image>,
) {
    let h = &s.history;
    let ticks: Vec<u64> = h.samples.iter().map(|x| x.tick).collect();
    let axis = Axis::fit(scale, &series);
    let (t0, t1) = (ticks[0], *ticks.last().unwrap());
    let w = 1000u32;
    let ht = (w as f32 / aspect).round() as u32;
    let tex_w = (w as f32 * TEX_SCALE) as u32;
    let tex_h = (ht as f32 * TEX_SCALE) as u32;
    let pixels = draw(&series, &ticks, &axis, tex_w, tex_h);
    let image = images.add(Image::new(
        Extent3d {
            width: tex_w,
            height: tex_h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    ));

    // Legend, when there's more than one line.
    if series.len() > 1 {
        p.spawn(Node {
            column_gap: px(14),
            row_gap: px(4),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|l| {
            for sr in &series {
                l.spawn(Node {
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|it| {
                    it.spawn((
                        Node {
                            width: px(14),
                            height: px(3),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(sr.color),
                    ));
                    it.spawn(text(sr.name.clone(), 12.0, BODY));
                });
            }
        });
    }

    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|c| {
        // The plot, with the y labels in the gutter to its left. (The plot's height comes
        // from its width, so the labels hang off the wrapper rather than sit in a row.)
        c.spawn(Node {
            width: percent(100),
            padding: UiRect::left(px(50)),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(0),
                width: px(44),
                top: px(0),
                bottom: px(0),
                ..default()
            })
            .with_children(|yl| {
                for &tk in &axis.ticks {
                    let top = y_px(&axis, tk, tex_h as f32) / tex_h as f32 * 100.0;
                    yl.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(0),
                            top: percent(top),
                            margin: UiRect::top(px(-8)),
                            ..default()
                        },
                        children![text(axis.tick_label(tk), 11.0, QUIET)],
                    ));
                }
            });
            // The plot.
            let mut plot = row.spawn((
                Node {
                    width: percent(100),
                    aspect_ratio: Some(aspect),
                    ..panel_node(6.0)
                },
                BorderColor::all(LINE),
                RelativeCursorPosition::default(),
                ImageNode::new(image),
            ));
            let mut crosshair = None;
            let mut tooltip = None;
            plot.with_children(|pl| {
                crosshair = Some(
                    pl.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(0),
                            bottom: px(0),
                            width: px(1),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(alpha(INK, 0.5)),
                    ))
                    .id(),
                );
                tooltip = Some(
                    pl.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(8),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(3),
                            padding: UiRect::axes(px(10), px(8)),
                            display: Display::None,
                            min_width: px(150),
                            ..panel_node(8.0)
                        },
                        BackgroundColor(PANEL_SOLID),
                        BorderColor::all(LINE_STRONG),
                        GlobalZIndex(96),
                    ))
                    .id(),
                );
            });
            let (Some(crosshair), Some(tooltip)) = (crosshair, tooltip) else {
                return;
            };
            plot.insert(ChartData {
                ticks: ticks.clone(),
                series,
                tps: s.ticks_per_season(),
                crosshair,
                tooltip,
                hovered: None,
            });
        });
        // Years along the bottom.
        c.spawn(Node {
            height: px(16),
            margin: UiRect::left(px(50)),
            ..default()
        })
        .with_children(|xl| {
            let (y0, y1) = (year_of(s, t0), year_of(s, t1));
            let step = nice_step(((y1 - y0) / 6.0).max(1.0)).max(1.0);
            let mut y = (y0 / step).ceil() * step;
            while y <= y1 + 1e-3 {
                let left = if y1 > y0 { (y - y0) / (y1 - y0) } else { 0.5 };
                xl.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(left * 100.0),
                        width: px(60),
                        margin: UiRect::left(px(-30)),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![text(
                        tf("stats-year", &targs! { "year" => y as i64 }),
                        11.0,
                        QUIET
                    )],
                ));
                y += step;
            }
        });
    });
}

/// Where sample `i` of `n` sits across the plot, 0..1.
fn x_frac(ticks: &[u64], i: usize) -> f32 {
    let (t0, t1) = (ticks[0], *ticks.last().unwrap());
    if t1 <= t0 {
        return 0.5;
    }
    (ticks[i] - t0) as f32 / (t1 - t0) as f32
}

/// Where a value sits down the texture, in texture pixels from the top (`h` tall).
fn y_px_of_frac(frac: f32, h: f32) -> f32 {
    let pad_top = 8.0 * TEX_SCALE;
    let pad_bottom = 3.0 * TEX_SCALE;
    pad_top + (1.0 - frac) * (h - pad_top - pad_bottom)
}

/// Where gridline `tk` (a value, or a power of ten on a log axis) sits down the texture.
fn y_px(axis: &Axis, tk: f32, h: f32) -> f32 {
    let v = match axis.scale {
        Scale::Linear => tk,
        Scale::Log => 10f32.powf(tk),
    };
    y_px_of_frac(axis.frac(v), h)
}

/// Draw gridlines and lines into an RGBA texture (transparent background).
fn draw(series: &[Series], ticks: &[u64], axis: &Axis, w: u32, h: u32) -> Vec<u8> {
    let mut buf = vec![0f32; (w * h * 4) as usize];
    let y_of = |frac: f32| y_px_of_frac(frac, h as f32);
    let x_of = |i: usize| x_frac(ticks, i) * (w as f32 - 1.0);
    let grid = LINE.to_srgba();
    for &tk in &axis.ticks {
        let y = y_px(axis, tk, h as f32);
        segment(
            &mut buf,
            w,
            h,
            (0.0, y),
            (w as f32, y),
            0.5 * TEX_SCALE,
            grid,
        );
    }
    // Lines are drawn biggest-last-in-the-list first, so the first series sits on top.
    for sr in series.iter().rev() {
        let c = sr.color.to_srgba();
        let r = 1.0 * TEX_SCALE;
        let mut prev: Option<(f32, f32)> = None;
        for (i, v) in sr.values.iter().enumerate() {
            match v {
                Some(v) => {
                    let pt = (x_of(i), y_of(axis.frac(*v)));
                    match prev {
                        Some(p0) => segment(&mut buf, w, h, p0, pt, r, c),
                        None => {
                            let lone = sr.values.get(i + 1).is_none_or(|n| n.is_none());
                            if lone {
                                segment(&mut buf, w, h, pt, pt, r * 1.8, c);
                            }
                        }
                    }
                    prev = Some(pt);
                }
                None => prev = None,
            }
        }
    }
    buf.iter()
        .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect()
}

/// An anti-aliased thick line from `a` to `b` (radius `r`), blended over `buf` (straight
/// alpha, colour channels in sRGB, which is how the texture is read).
fn segment(buf: &mut [f32], w: u32, h: u32, a: (f32, f32), b: (f32, f32), r: f32, c: Srgba) {
    let (minx, maxx) = (a.0.min(b.0) - r - 1.0, a.0.max(b.0) + r + 1.0);
    let (miny, maxy) = (a.1.min(b.1) - r - 1.0, a.1.max(b.1) + r + 1.0);
    let (x0, x1) = (
        minx.max(0.0) as u32,
        (maxx.min(w as f32 - 1.0)).max(0.0) as u32,
    );
    let (y0, y1) = (
        miny.max(0.0) as u32,
        (maxy.min(h as f32 - 1.0)).max(0.0) as u32,
    );
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px_, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let tt = if len2 > 0.0 {
                (((px_ - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (qx, qy) = (a.0 + tt * dx - px_, a.1 + tt * dy - py);
            let d = (qx * qx + qy * qy).sqrt();
            let cover = (r + 0.5 - d).clamp(0.0, 1.0) * c.alpha;
            if cover <= 0.0 {
                continue;
            }
            let i = ((y * w + x) * 4) as usize;
            let da = buf[i + 3];
            // Keep the stronger coverage for this colour where a line crosses itself.
            let out_a = cover + da * (1.0 - cover);
            for (k, ch) in [c.red, c.green, c.blue].into_iter().enumerate() {
                buf[i + k] = (ch * cover + buf[i + k] * da * (1.0 - cover)) / out_a.max(1e-6);
            }
            buf[i + 3] = out_a;
        }
    }
}

/// Follow the mouse over a graph: a crosshair on the nearest sample and a tooltip with every
/// line's value there.
fn hover_charts(
    mut commands: Commands,
    mut charts: Query<(&RelativeCursorPosition, &mut ChartData)>,
    mut nodes: Query<&mut Node>,
) {
    for (cursor, mut chart) in &mut charts {
        let idx = cursor
            .normalized
            .filter(|_| cursor.cursor_over)
            .map(|n| n.x + 0.5)
            .and_then(|fx| {
                (0..chart.ticks.len()).min_by(|&a, &b| {
                    (x_frac(&chart.ticks, a) - fx)
                        .abs()
                        .total_cmp(&(x_frac(&chart.ticks, b) - fx).abs())
                })
            });
        if idx == chart.hovered {
            continue;
        }
        chart.hovered = idx;
        let show = if idx.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        let Some(i) = idx else {
            for e in [chart.crosshair, chart.tooltip] {
                if let Ok(mut n) = nodes.get_mut(e) {
                    n.display = Display::None;
                }
            }
            continue;
        };
        let fx = x_frac(&chart.ticks, i);
        if let Ok(mut n) = nodes.get_mut(chart.crosshair) {
            n.display = show;
            n.left = percent(fx * 100.0);
        }
        if let Ok(mut n) = nodes.get_mut(chart.tooltip) {
            n.display = show;
            // Keep the tooltip on the roomier side of the crosshair.
            if fx > 0.55 {
                n.left = Val::Auto;
                n.right = percent((1.0 - fx) * 100.0 + 1.0);
            } else {
                n.right = Val::Auto;
                n.left = percent(fx * 100.0 + 1.0);
            }
        }
        let tick = chart.ticks[i];
        let tps = chart.tps.max(1);
        let season = Season::from_index(((tick / tps) % 4) as usize);
        let year = tick / (tps * 4) + 1;
        let mut rows: Vec<(String, Color, f32)> = chart
            .series
            .iter()
            .filter_map(|sr| Some((sr.name.clone(), sr.color, sr.values.get(i).copied()??)))
            .collect();
        rows.sort_by(|a, b| b.2.total_cmp(&a.2));
        commands
            .entity(chart.tooltip)
            .despawn_children()
            .with_children(|tt| {
                tt.spawn(heading(
                    tf(
                        "top-season",
                        &targs! { "season" => i18n::season(season), "year" => year as i64 },
                    ),
                    12.0,
                    INK,
                ));
                if rows.is_empty() {
                    tt.spawn(text(t("stats-nothing-yet"), 12.0, QUIET));
                }
                for (name, color, v) in rows {
                    tt.spawn(Node {
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                width: px(8),
                                height: px(8),
                                border_radius: BorderRadius::all(px(2)),
                                ..default()
                            },
                            BackgroundColor(color),
                        ));
                        r.spawn(text(name, 12.0, BODY));
                        r.spawn(Node {
                            flex_grow: 1.0,
                            min_width: px(10),
                            ..default()
                        });
                        r.spawn(heading(fmt_num(v as f64), 12.0, INK));
                    });
                }
            });
    }
}

/// Which filter an entry belongs to.
fn filter_of(m: Mark) -> TimelineFilter {
    match m {
        Mark::Arrived(_) | Mark::Settled(_) | Mark::Returned(_) | Mark::NewTier(_) => {
            TimelineFilter::Life
        }
        Mark::Collapsed(_) | Mark::DiedOut(_) | Mark::HeatWave | Mark::VentDied(_) => {
            TimelineFilter::Trouble
        }
        Mark::Began(_)
        | Mark::RecordsBegin
        | Mark::PowerUnlocked(_)
        | Mark::Challenge(_)
        | Mark::Endgame(_)
        | Mark::WhaleFall(_)
        | Mark::Prank(_)
        | Mark::Meddle(_)
        | Mark::Offering(_)
        | Mark::Snubbed(_) => TimelineFilter::Olympus,
    }
}

/// An entry's icon, colour and words.
fn describe(s: &Sim, m: Mark) -> (Icon, Color, String) {
    let sp = |key: &str, x: usize| {
        let name = s
            .data
            .species
            .get(x)
            .map(i18n::species_name)
            .unwrap_or_default();
        tf(key, &targs! { "species" => name })
    };
    let god = |g: usize| {
        if g < s.data.gods.gods.len() {
            i18n::god_name(s, g)
        } else {
            String::new()
        }
    };
    let icon_of = |x: usize| {
        if x < s.data.species.len() {
            species_icon(s, x)
        } else {
            Icon::Fish
        }
    };
    match m {
        Mark::Began(start) => {
            let (icon, color) = branch_look(super::home_branch(start));
            (
                icon,
                color,
                tf(
                    "stats-began",
                    &targs! { "start" => i18n::start_label(start) },
                ),
            )
        }
        Mark::RecordsBegin => (Icon::Codex, QUIET, t("stats-records-begin")),
        Mark::Arrived(x) => (icon_of(x), BLUE, sp("log-arrived", x)),
        Mark::Settled(x) => (icon_of(x), GREEN, sp("log-established", x)),
        Mark::Returned(x) => (icon_of(x), GREEN, sp("stats-returned", x)),
        Mark::Collapsed(x) => (Icon::Warn, ORANGE, sp("log-collapsed", x)),
        Mark::DiedOut(x) => (Icon::Warn, RED, sp("log-recolonizing", x)),
        Mark::NewTier(tier) => (
            Icon::Predator,
            tier_color(tier),
            tf("moment-tier-settled", &targs! { "tier" => tier as i64 }),
        ),
        Mark::PowerUnlocked(p) => (
            Icon::Trident,
            TEAL,
            tf(
                "log-power-unlocked",
                &targs! { "name" => i18n::power_name(p) },
            ),
        ),
        Mark::Challenge(g) => match s.data.goals.get(g) {
            Some(def) => (
                Icon::Glory,
                GOLD,
                tf(
                    "log-goal",
                    &targs! { "title" => i18n::goal_title(def), "reward" => def.reward.round() as i64 },
                ),
            ),
            None => (Icon::Glory, GOLD, t("stats-challenge")),
        },
        Mark::Endgame(e) => match s.data.endgames.endgames.get(e) {
            Some(def) => (
                Icon::Laurel,
                GOLD,
                tf(
                    "log-endgame",
                    &targs! { "title" => i18n::endgame_title(def), "reward" => def.reward.round() as i64 },
                ),
            ),
            None => (Icon::Laurel, GOLD, t("stats-endgame")),
        },
        Mark::WhaleFall(_) => (Icon::WhaleFall, BONE, t("log-whalefall")),
        Mark::HeatWave => (Icon::Summer, ORANGE, t("log-heatwave")),
        Mark::VentDied(_) => (Icon::Vents, ORANGE, t("log-vent-died")),
        Mark::Prank(p) => {
            let def = s.data.gods.pranks.get(p);
            let species = def
                .and_then(|d| s.species_index(&d.species))
                .map(|i| i18n::species_name(&s.data.species[i]))
                .unwrap_or_default();
            let god = def
                .and_then(|d| s.god_index(&d.god))
                .map(|g| i18n::god_name(s, g))
                .unwrap_or_default();
            (
                Icon::Trident,
                GOLD_SOFT,
                tf(
                    "stats-prank",
                    &targs! { "species" => species, "god" => god },
                ),
            )
        }
        Mark::Meddle(g) => (
            Icon::Bolt,
            ORANGE,
            tf("log-meddle", &targs! { "god" => god(g) }),
        ),
        Mark::Offering(g) => (
            Icon::Glory,
            GOLD,
            tf("stats-offering", &targs! { "god" => god(g) }),
        ),
        Mark::Snubbed(g) => (
            Icon::Close,
            QUIET,
            tf("log-god-left", &targs! { "god" => god(g) }),
        ),
    }
}

/// Most entries the timeline lists at once (newest first).
const TIMELINE_ROWS: usize = 250;

fn timeline(p: &mut ChildSpawnerCommands, s: &Sim, ui: &StatsUi, icons: &Icons) {
    p.spawn(heading(t("stats-timeline"), 16.0, INK));
    p.spawn(Node {
        column_gap: px(6),
        row_gap: px(6),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    })
    .with_children(|r| {
        for (f, key) in [
            (None, "log-filter-all"),
            (Some(TimelineFilter::Life), "log-filter-life"),
            (Some(TimelineFilter::Trouble), "log-filter-trouble"),
            (Some(TimelineFilter::Olympus), "log-filter-olympus"),
        ] {
            toggle(r, StatsAction::Filter(f), t(key), ui.filter == f, None);
        }
    });
    let entries: Vec<&Milestone> = s
        .history
        .milestones
        .iter()
        .rev()
        // Gods going home un-pranked is Gazette gossip, not history.
        .filter(|m| !matches!(m.mark, Mark::Snubbed(_)))
        .filter(|m| ui.filter.is_none_or(|f| filter_of(m.mark) == f))
        .take(TIMELINE_ROWS)
        .collect();
    p.spawn((scroll_y(Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(2),
        ..default()
    }),))
        .with_children(|list| {
            if entries.is_empty() {
                list.spawn(text(t("log-empty"), 13.0, QUIET));
            }
            let tps = s.ticks_per_season().max(1);
            let mut last_year = None;
            for m in entries {
                let year = m.tick / (tps * 4) + 1;
                if last_year != Some(year) {
                    last_year = Some(year);
                    list.spawn((
                        Node {
                            margin: UiRect::top(px(6)),
                            ..default()
                        },
                        children![label(
                            tf("stats-year-long", &targs! { "year" => year as i64 }),
                            QUIET
                        )],
                    ));
                }
                let season = Season::from_index(((m.tick / tps) % 4) as usize);
                let (icon, color, words) = describe(s, m.mark);
                let action = match (m.mark.species(), m.mark.col()) {
                    (Some(x), _) if x < s.data.species.len() => Some(StatsAction::Species(x)),
                    (_, Some(c)) => Some(StatsAction::Zone(c)),
                    _ => None,
                };
                let row = Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(6), px(4)),
                    border_radius: BorderRadius::all(px(8)),
                    width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                };
                let mut e = match action {
                    Some(a) => list.spawn(button_base(a, ButtonLook::GHOST, row)),
                    None => list.spawn(row),
                };
                e.with_children(|r| {
                    r.spawn(icons.tile(icon, 28.0, color, 8.0));
                    r.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        ..default()
                    })
                    .with_children(|v| {
                        v.spawn(text(words, 13.0, INK));
                        v.spawn(text(i18n::season(season), 11.0, QUIET));
                    });
                    if action.is_some() {
                        r.spawn(icons.node(Icon::ChevronRight, 12.0, QUIET));
                    }
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_short() {
        assert_eq!(fmt_num(0.0), "0");
        assert_eq!(fmt_num(3.25), "3.25");
        assert_eq!(fmt_num(45.2), "45");
        assert_eq!(fmt_num(1234.0), "1.2k");
        assert_eq!(fmt_num(56_000.0), "56k");
        assert_eq!(fmt_num(3_400_000.0), "3.4M");
    }

    #[test]
    fn steps_are_round() {
        assert_eq!(nice_step(0.7), 1.0);
        assert_eq!(nice_step(1.3), 2.0);
        assert_eq!(nice_step(33.0), 50.0);
        assert_eq!(nice_step(120.0), 200.0);
    }

    fn line(values: &[f32]) -> Series {
        Series {
            key: 0,
            name: String::new(),
            color: SERIES[0],
            values: values.iter().map(|v| Some(*v)).collect(),
        }
    }

    #[test]
    fn log_axis_covers_the_data_in_decades() {
        let a = Axis::fit(Scale::Log, &[line(&[0.5, 30.0, 4200.0])]);
        assert_eq!((a.lo, a.hi), (-1.0, 4.0));
        assert_eq!(a.ticks.len(), 6);
        assert!(a.frac(0.5) > 0.0 && a.frac(4200.0) < 1.0);
    }

    #[test]
    fn linear_axis_starts_at_zero() {
        let a = Axis::fit(Scale::Linear, &[line(&[3.0, 87.0])]);
        assert_eq!(a.lo, 0.0);
        assert!(a.hi >= 87.0 && a.hi <= 120.0);
        assert_eq!(a.frac(0.0), 0.0);
    }

    #[test]
    fn lines_land_in_the_texture() {
        let s = line(&[1.0, 10.0, 5.0]);
        let ticks = [0, 13, 26];
        let axis = Axis::fit(Scale::Linear, std::slice::from_ref(&s));
        let px = draw(&[s], &ticks, &axis, 60, 30);
        let opaque = px.chunks(4).filter(|p| p[3] > 200).count();
        assert!(opaque > 30, "a visible line ({opaque} px)");
    }
}
