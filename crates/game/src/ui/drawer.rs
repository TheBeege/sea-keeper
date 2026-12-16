//! The drawer on the right: the picked zone (one section per depth layer, with a card per
//! chemical and per organism) and the picked species (where it stands, what it eats, who eats
//! it, and a true fact). It folds away to a thin strip.

use super::hud::{BOTTOM, DRAWER_W, SIDE, TOP};
use super::theme::*;
use super::{DrawerTab, HudRoot, UiAction, UiState, fly_to};
use crate::AppState;
use crate::camera::OrbitCam;
use crate::doing;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::settings::{Action, Controls};
use crate::sim_plugin::SimRes;
use crate::targs;
use crate::view::Selection;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use sim::{Band, Role, SLOTS, SpeciesState, World};

pub struct DrawerPlugin;

impl Plugin for DrawerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_drawer, update_drawer, center_key)
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
    }
}

#[derive(Component)]
struct DrawerRoot;
#[derive(Component)]
struct DrawerHead;
#[derive(Component)]
struct DrawerBody;

/// The drawer frame; its contents are filled by `update_drawer`.
fn spawn_drawer(
    mut commands: Commands,
    root: Query<(), With<DrawerRoot>>,
    hud: Query<(), With<HudRoot>>,
) {
    if !root.is_empty() || hud.is_empty() {
        return;
    }
    commands
        .spawn((
            HudRoot,
            DrawerRoot,
            BlocksWorld,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP),
                right: px(SIDE),
                bottom: px(BOTTOM),
                width: px(DRAWER_W),
                flex_direction: FlexDirection::Column,
                ..panel_node(16.0)
            },
            BackgroundColor(PANEL),
            BorderColor::all(LINE),
        ))
        .with_children(|d| {
            d.spawn((
                DrawerHead,
                Node {
                    column_gap: px(4),
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(8)),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            d.spawn((
                DrawerBody,
                ScrollArea,
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_height: px(0),
                    row_gap: px(10),
                    padding: UiRect {
                        left: px(14),
                        right: px(14),
                        top: px(4),
                        bottom: px(14),
                    },
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ));
        });
}

type Key = (
    bool,
    DrawerTab,
    [bool; SLOTS],
    Option<usize>,
    Option<usize>,
    u64,
);

#[allow(clippy::too_many_arguments)]
fn update_drawer(
    mut commands: Commands,
    ui: Res<UiState>,
    selection: Res<Selection>,
    sim: Res<SimRes>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    time: Res<Time>,
    mut root: Query<&mut Node, With<DrawerRoot>>,
    head: Query<Entity, With<DrawerHead>>,
    body: Query<Entity, With<DrawerBody>>,
    added: Query<(), Added<DrawerBody>>,
    mut last: Local<Option<Key>>,
    mut last_time: Local<f32>,
) {
    let (Ok(mut root_node), Ok(head), Ok(body)) = (root.single_mut(), head.single(), body.single())
    else {
        return;
    };
    let s = &sim.0;
    let key: Key = (
        ui.drawer_open,
        ui.drawer_tab,
        ui.open_layers,
        selection.col,
        selection.species,
        s.tick,
    );
    let now = time.elapsed_secs();
    let fresh = !added.is_empty() || lang.is_changed();
    match *last {
        Some(k) if k == key && !fresh => return,
        // Only the clock moved: refresh at most twice a second.
        Some(k)
            if k.5 != key.5
                && (k.0, k.1, k.2, k.3, k.4) == (key.0, key.1, key.2, key.3, key.4)
                && !fresh
                && now - *last_time < 0.5 =>
        {
            return;
        }
        _ => {}
    }
    *last = Some(key);
    *last_time = now;

    let w = px(if ui.drawer_open { DRAWER_W } else { 52.0 });
    if root_node.width != w {
        root_node.width = w;
    }
    commands.entity(head).despawn_children();
    commands.entity(body).despawn_children();
    commands.entity(head).with_children(|h| {
        if ui.drawer_open {
            for (tab, icon, key) in [
                (DrawerTab::Zone, Icon::Layers, "drawer-zone"),
                (DrawerTab::Species, Icon::Fish, "drawer-species"),
            ] {
                h.spawn(button_base(
                    UiAction::DrawerTab(tab),
                    ButtonLook {
                        active: alpha(TEAL, 0.2),
                        border_active: alpha(TEAL, 0.6),
                        ..ButtonLook::GHOST
                    },
                    row_node(34.0),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(icon, 16.0, INK));
                    b.spawn(heading(t(key), 13.0, INK));
                });
            }
            h.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
        }
        h.spawn(button_base(
            UiAction::DrawerToggle,
            ButtonLook::GHOST,
            Node {
                width: px(34),
                padding: UiRect::ZERO,
                ..row_node(34.0)
            },
        ))
        .with_children(|b| {
            b.spawn(icons.node(
                if ui.drawer_open {
                    Icon::ChevronRight
                } else {
                    Icon::ChevronLeft
                },
                18.0,
                INK,
            ));
        });
    });
    if !ui.drawer_open {
        return;
    }
    commands
        .entity(body)
        .with_children(|b| match ui.drawer_tab {
            DrawerTab::Zone => zone_view(b, s, &ui, selection.col, &icons),
            DrawerTab::Species => species_view(b, s, selection.species, &icons),
        });
}

/// C flies the camera to the picked zone.
fn center_key(
    controls: Controls,
    selection: Res<Selection>,
    sim: Res<SimRes>,
    mut cam: ResMut<OrbitCam>,
) {
    if controls.just_pressed(Action::CenterZone)
        && let Some(col) = selection.col
    {
        fly_to(&mut cam, &sim.0, col);
    }
}

fn row() -> Node {
    Node {
        column_gap: px(6),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn wrap_row() -> Node {
    Node {
        column_gap: px(6),
        row_gap: px(6),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        ..default()
    }
}

// ---------------------------------------------------------------------------------------
// Zone
// ---------------------------------------------------------------------------------------

struct Chem {
    symbol: &'static str,
    key: &'static str,
    value: f64,
    full: f64,
    color: Color,
    decimals: usize,
}

fn level_word(frac: f64) -> String {
    t(if frac < 0.05 {
        "level-trace"
    } else if frac < 0.25 {
        "level-low"
    } else if frac < 0.5 {
        "level-medium"
    } else if frac < 0.8 {
        "level-rich"
    } else {
        "level-plenty"
    })
}

fn zone_view(
    b: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    ui: &UiState,
    col: Option<usize>,
    icons: &Icons,
) {
    let Some(col) = col else {
        b.spawn(text(t("drawer-pick-zone"), 13.0, QUIET));
        return;
    };
    let w = &s.world;
    let (x, y) = w.col_xy(col);
    b.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|h| {
        h.spawn(heading(
            tf("zone-title", &targs! { "x" => x as i64, "y" => y as i64 }),
            20.0,
            INK,
        ));
        h.spawn(row()).with_children(|r| {
            r.spawn(text(
                tf(
                    "zone-depth",
                    &targs! { "depth" => w.columns[col].depth.round() as i64 },
                ),
                12.0,
                QUIET,
            ));
            if w.columns[col].ice {
                r.spawn(chip(t("zone-chip-ice"), ICE, false));
            }
            if w.vents.iter().any(|v| v.col == col && v.active) {
                r.spawn(chip(t("zone-chip-vent"), ORANGE, false));
            }
            if let Some(i) = w.seeps.iter().position(|&c| c == col) {
                let live = w.seep_active.get(i).copied().unwrap_or(false);
                r.spawn(chip(
                    t(if live {
                        "zone-chip-seep"
                    } else {
                        "zone-chip-seep-dormant"
                    }),
                    VIOLET,
                    !live,
                ));
            }
            if w.columns[col].tended_ticks > 0 {
                r.spawn(chip(t("zone-chip-tended"), GOLD, false));
            }
        });
        // Whether newcomers may settle here: they only come where Poseidon has worked lately.
        if s.data.world.tend_seasons > 0 {
            let ticks = w.columns[col].tended_ticks as u64;
            let line = if ticks > 0 {
                let seasons = ticks.div_ceil(s.ticks_per_season()) as i64;
                tf("zone-tended", &targs! { "seasons" => seasons })
            } else {
                t("zone-untended")
            };
            h.spawn(text(line, 12.0, if ticks > 0 { GOLD } else { QUIET }));
        }
    });
    for slot in 0..SLOTS {
        let cell = World::cell_index(col, slot);
        let env = &w.cells[cell];
        if !env.exists {
            continue;
        }
        let mut pops: Vec<(usize, f64)> = (0..w.n_species)
            .map(|sp| (sp, w.pop(cell, sp)))
            .filter(|p| p.1 > 0.05)
            .collect();
        pops.sort_by(|a, b| b.1.total_cmp(&a.1));
        let open = ui.open_layers[slot];
        b.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                ..panel_node(12.0)
            },
            BackgroundColor(CARD),
            BorderColor::all(LINE),
        ))
        .with_children(|sec| {
            sec.spawn(button_base(
                UiAction::ToggleLayer(slot),
                ButtonLook::GHOST,
                Node {
                    justify_content: JustifyContent::FlexStart,
                    border_radius: BorderRadius::all(px(11)),
                    ..row_node(42.0)
                },
            ))
            .with_children(|hdr| {
                hdr.spawn(icons.node(
                    if open {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    14.0,
                    QUIET,
                ));
                hdr.spawn(heading(i18n::band(Band::from_index(slot)), 14.0, INK));
                hdr.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                hdr.spawn(text(
                    tf("zone-life-count", &targs! { "count" => pops.len() as i64 }),
                    11.0,
                    QUIET,
                ));
                let light = crate::light::cell_light(s, col, slot);
                hdr.spawn(row()).with_children(|r| {
                    r.spawn(icons.node(Icon::Summer, 13.0, GOLD));
                    r.spawn(text(
                        match crate::light::percent_text(light) {
                            Some(pct) => tf("zone-light", &targs! { "percent" => pct }),
                            None => t("zone-light-dark"),
                        },
                        12.0,
                        BODY,
                    ));
                });
                hdr.spawn(row()).with_children(|r| {
                    r.spawn(icons.node(Icon::Thermo, 13.0, PINK));
                    r.spawn(text(
                        tf(
                            "zone-temp",
                            &targs! { "temp" => env.temperature.round() as i64 },
                        ),
                        12.0,
                        BODY,
                    ));
                });
            });
            if !open {
                return;
            }
            sec.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                padding: UiRect {
                    left: px(12),
                    right: px(12),
                    top: px(0),
                    bottom: px(12),
                },
                ..default()
            })
            .with_children(|inner| {
                inner.spawn(label(t("zone-water"), QUIET));
                let mut chems = vec![
                    Chem {
                        symbol: "N",
                        key: "chem-nitrate",
                        value: env.nitrate,
                        full: 15.0,
                        color: BLUE,
                        decimals: 1,
                    },
                    Chem {
                        symbol: "Fe",
                        key: "chem-iron",
                        value: env.iron,
                        full: 0.6,
                        color: ORANGE,
                        decimals: 2,
                    },
                    Chem {
                        symbol: "Si",
                        key: "chem-silica",
                        value: env.silica,
                        full: 12.0,
                        color: SAND,
                        decimals: 1,
                    },
                ];
                if env.sulfide > 0.05 {
                    chems.push(Chem {
                        symbol: "H2S",
                        key: "chem-sulfide",
                        value: env.sulfide,
                        full: 20.0,
                        color: SUN,
                        decimals: 1,
                    });
                }
                if env.methane > 0.05 {
                    chems.push(Chem {
                        symbol: "CH4",
                        key: "chem-methane",
                        value: env.methane,
                        full: 5.0,
                        color: VIOLET,
                        decimals: 1,
                    });
                }
                inner.spawn(wrap_row()).with_children(|grid| {
                    for c in chems {
                        chem_card(grid, &c);
                    }
                });
                inner.spawn(label(t("zone-life"), QUIET));
                if pops.is_empty() {
                    inner.spawn(text(t("zone-empty"), 12.0, QUIET));
                }
                for (sp, biomass) in pops.into_iter().take(8) {
                    organism_card(inner, s, sp, biomass, icons);
                }
            });
        });
    }
}

fn chem_card(grid: &mut ChildSpawnerCommands, c: &Chem) {
    let frac = (c.value / c.full).clamp(0.0, 1.0);
    grid.spawn((
        Node {
            width: px(116),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            padding: UiRect::all(px(8)),
            ..panel_node(10.0)
        },
        BackgroundColor(CARD_DEEP),
        BorderColor::all(alpha(c.color, 0.25)),
    ))
    .with_children(|card| {
        card.spawn(row()).with_children(|r| {
            r.spawn((
                Node {
                    min_width: px(26),
                    height: px(20),
                    padding: UiRect::horizontal(px(4)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(alpha(c.color, 0.2)),
                children![heading(c.symbol, 11.0, c.color)],
            ));
            r.spawn(text(t(c.key), 11.0, BODY));
        });
        card.spawn(Node {
            width: percent(100),
            ..default()
        })
        .with_children(|b| {
            b.spawn(bar(frac as f32, c.color, 5.0));
        });
        card.spawn(row()).with_children(|r| {
            r.spawn(heading(level_word(frac), 11.0, INK));
            r.spawn(text(format!("{:.*}", c.decimals, c.value), 11.0, QUIET));
        });
    });
}

fn organism_card(
    parent: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    sp: usize,
    biomass: f64,
    icons: &Icons,
) {
    let def = &s.data.species[sp];
    let kind = Kind::of(s, sp);
    parent
        .spawn(button_base(
            UiAction::Species(sp),
            ButtonLook::CARD,
            Node {
                column_gap: px(10),
                padding: UiRect::axes(px(8), px(6)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(10)),
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn(icons.tile(species_icon(s, sp), 32.0, kind.color(), 9.0));
            c.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                row_gap: px(3),
                ..default()
            })
            .with_children(|v| {
                v.spawn(heading(i18n::species_name(def), 13.0, INK));
                v.spawn(row()).with_children(|r| {
                    r.spawn(chip(
                        tf("tier-chip", &targs! { "tier" => def.tier as i64 }),
                        tier_color(def.tier),
                        true,
                    ));
                    r.spawn(chip(kind.label(), kind.color(), false));
                });
            });
            c.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|v| {
                v.spawn(heading(zone_amount(def, biomass), 13.0, INK));
                // Which way the whole species is heading, at a glance.
                let trend = s
                    .trend(sp)
                    .filter(|_| s.rules[sp].state == SpeciesState::Established);
                match trend {
                    Some(x) if x <= -0.05 => {
                        v.spawn(text(t("zone-trend-down"), 10.0, RED));
                    }
                    Some(x) if x >= 0.05 => {
                        v.spawn(text(t("zone-trend-up"), 10.0, GREEN));
                    }
                    _ => {
                        let unit = if def.counted() {
                            "zone-count"
                        } else {
                            "zone-cover"
                        };
                        v.spawn(text(t(unit), 10.0, QUIET));
                    }
                }
            });
        });
}

// The player never sees raw biomass. Animals show as a headcount; plants, plankton, and
// microbes show as how far past their minimum they are, or how much of a zone they fill.

/// A compact count: 7, 950, 1.2k, 24k, 3.1M, 2.0B.
fn format_count(n: f64) -> String {
    let n = n.max(0.0);
    if n >= 1e9 {
        format!("{:.1}B", n / 1e9)
    } else if n >= 1e6 {
        format!("{:.1}M", n / 1e6)
    } else if n >= 1e4 {
        format!("{:.0}k", n / 1e3)
    } else if n >= 1e3 {
        format!("{:.1}k", n / 1e3)
    } else {
        format!("{n:.0}")
    }
}

/// How many times its minimum a species has: 0.4, 2.5, 12.
fn format_times(x: f64) -> String {
    if x >= 10.0 {
        format!("{x:.0}")
    } else {
        format!("{x:.1}")
    }
}

/// One zone's amount of a species: animals in it (at least one, since a zone only lists
/// what is really there), or a level word for how much of its room it fills.
fn zone_amount(def: &sim::SpeciesDef, biomass: f64) -> String {
    match def.headcount(biomass) {
        Some(n) => format_count(n.round().max(1.0)),
        None => level_word(biomass / def.space_cap.max(1e-9)),
    }
}

/// A gain or loss over a season in animals. Plants and microbes turn over many times a
/// season, so their raw gains and losses read as nonsense percentages; they show the bars only.
fn change_amount(s: &sim::Sim, sp: usize, v: f64) -> Option<String> {
    s.data.species[sp]
        .headcount(v)
        .map(|n| format_count(n.round()))
}

/// One cause of loss: animals lost, or for plants and microbes its share of all losses.
fn loss_amount(s: &sim::Sim, sp: usize, v: f64, lost: f64) -> String {
    change_amount(s, sp, v).unwrap_or_else(|| {
        let pct = v / lost.max(1e-9) * 100.0;
        if pct >= 1.0 {
            format!("{pct:.0}%")
        } else {
            "<1%".into()
        }
    })
}

// ---------------------------------------------------------------------------------------
// Species
// ---------------------------------------------------------------------------------------

fn species_view(b: &mut ChildSpawnerCommands, s: &sim::Sim, sp: Option<usize>, icons: &Icons) {
    let Some(sp) = sp else {
        b.spawn(text(t("drawer-pick-species"), 13.0, QUIET));
        b.spawn(button_base(
            UiAction::OpenCodex,
            ButtonLook::OUTLINE,
            row_node(36.0),
        ))
        .with_children(|x| {
            x.spawn(icons.node(Icon::Codex, 16.0, TEAL_SOFT));
            x.spawn(heading(t("hud-codex"), 13.0, TEAL_SOFT));
        });
        return;
    };
    let def = &s.data.species[sp];
    let r = &s.rules[sp];
    let kind = Kind::of(s, sp);
    let (b_icon, b_color) = branch_look(def.branch);

    // Header.
    b.spawn(Node {
        column_gap: px(12),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|h| {
        h.spawn(icons.tile(species_icon(s, sp), 48.0, kind.color(), 14.0));
        h.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|v| {
            v.spawn(heading(i18n::species_name(def), 20.0, INK));
            v.spawn(wrap_row()).with_children(|c| {
                c.spawn(chip(
                    tf("tier-chip", &targs! { "tier" => def.tier as i64 }),
                    tier_color(def.tier),
                    true,
                ));
                c.spawn(chip(kind.label(), kind.color(), false));
                c.spawn(row()).with_children(|x| {
                    x.spawn(icons.node(b_icon, 13.0, b_color));
                    x.spawn(text(i18n::branch_tab(def.branch), 11.0, b_color));
                });
            });
        });
    });

    // Where it stands.
    let (state_word, state_color) = state_look(r.state);
    b.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            padding: UiRect::all(px(12)),
            flex_shrink: 0.0,
            ..panel_node(12.0)
        },
        BackgroundColor(alpha(state_color, 0.08)),
        BorderColor::all(alpha(state_color, 0.4)),
    ))
    .with_children(|c| {
        c.spawn(row()).with_children(|x| {
            x.spawn((
                Node {
                    width: px(8),
                    height: px(8),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(state_color),
            ));
            x.spawn(heading(state_word, 14.0, state_color));
        });
        match r.state {
            SpeciesState::Eligible => {
                let needed = s.attraction_needed(sp);
                c.spawn(text(
                    tf(
                        "sp-scouting",
                        &targs! { "count" => r.attraction as i64, "needed" => needed as i64 },
                    ),
                    12.0,
                    BODY,
                ));
                pips(c, r.attraction as u32, needed, BLUE);
                let (supply, _) = s.food_supply_at(sp);
                let want = s.attraction_threshold(sp);
                let ratio = if supply.is_finite() {
                    supply / want.max(1e-9)
                } else {
                    1.0
                };
                let (word, color) = if ratio >= 1.0 {
                    ("sp-food-plenty", GREEN)
                } else if ratio >= 0.5 {
                    ("sp-food-some", SUN)
                } else {
                    ("sp-food-scarce", RED)
                };
                c.spawn(row()).with_children(|x| {
                    x.spawn(text(t("sp-food"), 12.0, QUIET));
                    x.spawn(chip(
                        tf(
                            word,
                            &targs! { "percent" => (ratio * 100.0).min(100.0).round() as i64 },
                        ),
                        color,
                        false,
                    ));
                });
            }
            SpeciesState::Establishing { seasons_ok } => {
                c.spawn(text(
                    tf(
                        if def.counted() {
                            "sp-settling"
                        } else {
                            "sp-settling-cover"
                        },
                        &targs! {
                            "count" => seasons_ok as i64,
                            "needed" => def.establish_seasons as i64,
                            "mvp" => format_count(def.mvp_headcount()),
                        },
                    ),
                    12.0,
                    BODY,
                ));
                pips(c, seasons_ok, def.establish_seasons, BLUE);
            }
            SpeciesState::Cooldown { seasons_left } => {
                c.spawn(text(
                    tf("sp-cooldown", &targs! { "seasons" => seasons_left as i64 }),
                    12.0,
                    BODY,
                ));
            }
            SpeciesState::Locked if !s.tier_gate_open(sp) => {
                c.spawn(text(
                    tf(
                        "sp-locked-tier",
                        &targs! { "tier" => def.tier.saturating_sub(1) as i64 },
                    ),
                    12.0,
                    BODY,
                ));
            }
            SpeciesState::Locked => {
                c.spawn(text(t("sp-locked"), 12.0, BODY));
            }
            SpeciesState::Established => {}
        }
        let total = s.world.total(sp);
        c.spawn(text(
            match def.headcount(total) {
                Some(n) => tf(
                    "sp-population",
                    &targs! {
                        "count" => format_count(n.round()),
                        "mvp" => format_count(def.mvp_headcount()),
                    },
                ),
                None => tf(
                    "sp-cover",
                    &targs! { "times" => format_times(total / def.mvp.max(1e-9)) },
                ),
            },
            12.0,
            QUIET,
        ));
    });

    // How it's doing: trend, why, gains and losses, and each need.
    if s.world.total(sp) > 0.0 {
        doing_card(b, s, sp);
    }

    // What it eats.
    b.spawn(label(t("sp-eats"), QUIET));
    b.spawn(wrap_row()).with_children(|c| match def.role {
        Role::Producer => {
            let e = def.energy.unwrap_or(sim::Energy::Light);
            c.spawn(chip(
                tf("sp-energy", &targs! { "energy" => i18n::energy(e) }),
                SUN,
                false,
            ));
        }
        Role::SymbiontHost => {
            c.spawn(chip(t("food-symbiont"), VIOLET, false));
        }
        Role::Consumer => {
            for d in &def.diet {
                match s.species_index(&d.food) {
                    Some(j) => species_chip(c, s, j, GREEN),
                    None => {
                        c.spawn(chip(
                            t(if d.food == "detritus" {
                                "food-detritus"
                            } else {
                                "food-sulfide"
                            }),
                            SAND,
                            false,
                        ));
                    }
                }
            }
        }
    });
    // Who eats it.
    let eaters: Vec<usize> = (0..s.data.species.len())
        .filter(|&j| s.data.species[j].diet.iter().any(|d| d.food == def.id))
        .collect();
    b.spawn(label(t("sp-eaten-by"), QUIET));
    b.spawn(wrap_row()).with_children(|c| {
        if eaters.is_empty() {
            c.spawn(text(t("info-nobody-yet"), 12.0, QUIET));
        }
        for j in eaters {
            species_chip(c, s, j, PINK);
        }
    });

    // Where it lives.
    let bands: Vec<String> = def.bands.iter().map(|b| i18n::band(*b)).collect();
    let vent = match def.needs_vent_within {
        Some(0) => t("info-on-vent"),
        Some(r) => tf("info-near-vent", &targs! { "zones" => r as i64 }),
        None => String::new(),
    };
    b.spawn(text(
        tf(
            "info-lives-in",
            &targs! {
                "bands" => i18n::list(&bands),
                "low" => def.temp_range.0.round() as i64,
                "high" => def.temp_range.1.round() as i64,
            },
        ) + &vent,
        12.0,
        BODY,
    ));

    // Population over time.
    let max = r.history.iter().cloned().fold(0.0, f64::max);
    if max > 0.01 {
        b.spawn(label(t("sp-history"), QUIET));
        b.spawn(Node {
            height: px(54),
            column_gap: px(3),
            align_items: AlignItems::FlexEnd,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|g| {
            for v in r.history.iter().rev().take(24).rev() {
                g.spawn((
                    Node {
                        flex_grow: 1.0,
                        height: px((v / max * 50.0).max(1.0) as f32),
                        border_radius: BorderRadius::top(px(2)),
                        ..default()
                    },
                    BackgroundColor(alpha(kind.color(), 0.7)),
                ));
            }
        });
    }

    // The true bit.
    b.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            padding: UiRect::all(px(12)),
            flex_shrink: 0.0,
            ..panel_node(12.0)
        },
        BackgroundColor(alpha(GOLD, 0.06)),
        BorderColor::all(alpha(GOLD, 0.3)),
    ))
    .with_children(|c| {
        c.spawn(label(t("sp-fact"), GOLD));
        c.spawn(text(i18n::species_fact(def), 12.0, BODY));
    });

    b.spawn(button_base(
        UiAction::ShowOnMap(sp),
        ButtonLook::OUTLINE,
        row_node(36.0),
    ))
    .with_children(|x| {
        x.spawn(icons.node(Icon::Pin, 16.0, TEAL_SOFT));
        x.spawn(heading(t("sp-show-map"), 13.0, TEAL_SOFT));
    });
    b.spawn(button_base(
        UiAction::ShowFit(sp),
        ButtonLook::OUTLINE,
        row_node(36.0),
    ))
    .with_children(|x| {
        x.spawn(icons.node(Icon::Layers, 16.0, TEAL_SOFT));
        x.spawn(heading(t("sp-show-fit"), 13.0, TEAL_SOFT));
    });
}

/// Colour for a loss in the losses bar.
fn loss_color(c: Option<sim::Cause>) -> Color {
    match c {
        None => QUIET,
        Some(sim::Cause::Eaten(_)) => PINK,
        Some(sim::Cause::Crowding) => SAND,
        Some(sim::Cause::Cold) => BLUE,
        Some(sim::Cause::Heat) => ORANGE,
        Some(_) => VIOLET,
    }
}

fn grade_color(v: f64) -> Color {
    match doing::grade(v) {
        0 => RED,
        1 => ORANGE,
        2 => TEAL,
        _ => GREEN,
    }
}

/// A thin bar `frac` full.
fn meter(c: &mut ChildSpawnerCommands, frac: f64, color: Color) {
    c.spawn((
        Node {
            flex_grow: 1.0,
            height: px(8),
            border_radius: BorderRadius::all(px(4)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(alpha(LINE_STRONG, 0.35)),
    ))
    .with_children(|m| {
        m.spawn((
            Node {
                width: percent((frac.clamp(0.0, 1.0) * 100.0) as f32),
                height: percent(100),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(color),
        ));
    });
}

/// The "How it's doing" card.
fn doing_card(b: &mut ChildSpawnerCommands, s: &sim::Sim, sp: usize) {
    let Some(r) = s.report(sp) else {
        return;
    };
    let trend = r.trend.filter(|_| s.rules[sp].history.len() >= 2);
    let (headline, color) = match trend {
        Some(x) if x <= -0.02 => (
            tf(
                "doing-shrinking",
                &targs! { "percent" => (-x * 100.0).round() as i64 },
            ),
            RED,
        ),
        Some(x) if x >= 0.02 => (
            tf(
                "doing-growing",
                &targs! { "percent" => (x * 100.0).round().min(999.0) as i64 },
            ),
            GREEN,
        ),
        Some(_) => (t("doing-steady"), TEAL),
        None => (t("doing-new"), BLUE),
    };
    b.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::all(px(12)),
            flex_shrink: 0.0,
            ..panel_node(12.0)
        },
        BackgroundColor(alpha(color, 0.07)),
        BorderColor::all(alpha(color, 0.4)),
    ))
    .with_children(|c| {
        c.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|x| {
            x.spawn(label(t("doing-title"), color));
            x.spawn(text(
                t(if r.full_season {
                    "doing-last-season"
                } else {
                    "doing-so-far"
                }),
                11.0,
                QUIET,
            ));
        });
        c.spawn(heading(headline, 16.0, color));
        if let Some(k) = r.seasons_left.filter(|&k| k <= 12) {
            c.spawn(text(
                tf("doing-crash-in", &targs! { "seasons" => k as i64 }),
                12.0,
                BODY,
            ));
        }
        c.spawn(text(doing::cause_sentence(s, r.cause), 13.0, INK));

        // Gained against lost, on one scale.
        let lost: f64 = r.losses.iter().map(|l| l.1).sum();
        let scale = r.gained.max(lost).max(1e-9);
        for (key, amount, gained) in [
            ("doing-gained", r.gained, true),
            ("doing-lost", lost, false),
        ] {
            c.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(64),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    children![text(t(key), 12.0, BODY)],
                ));
                row.spawn((Node {
                    flex_grow: 1.0,
                    height: px(12),
                    ..default()
                },))
                    .with_children(|bar| {
                        if gained {
                            bar.spawn((
                                Node {
                                    width: percent((amount / scale * 100.0) as f32),
                                    height: percent(100),
                                    border_radius: BorderRadius::all(px(3)),
                                    ..default()
                                },
                                BackgroundColor(GREEN),
                            ));
                        } else {
                            for (cause, v) in &r.losses {
                                bar.spawn((
                                    Node {
                                        width: percent((v / scale * 100.0) as f32),
                                        height: percent(100),
                                        ..default()
                                    },
                                    BackgroundColor(loss_color(*cause)),
                                ));
                            }
                        }
                    });
                row.spawn((
                    Node {
                        width: px(48),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::FlexEnd,
                        ..default()
                    },
                    children![text(
                        change_amount(s, sp, amount)
                            .map(|n| format!("{}{n}", if gained { "+" } else { "−" }))
                            .unwrap_or_default(),
                        12.0,
                        if gained { GREEN } else { PINK },
                    )],
                ));
            });
        }
        // What the losses were, biggest first (tiny ones left out).
        c.spawn(wrap_row()).with_children(|w| {
            for (cause, v) in r.losses.iter().filter(|l| l.1 >= lost * 0.03).take(5) {
                w.spawn(row()).with_children(|x| {
                    x.spawn((
                        Node {
                            width: px(8),
                            height: px(8),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(loss_color(*cause)),
                    ));
                    x.spawn(text(
                        format!(
                            "{} {}",
                            doing::loss_label(s, *cause),
                            loss_amount(s, sp, *v, lost)
                        ),
                        11.0,
                        BODY,
                    ));
                });
            }
        });
    });

    // Each need as a meter.
    b.spawn(label(t("doing-needs"), QUIET));
    b.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|list| {
        for &(need, v) in &r.needs {
            let flagged = r.cause.is_some_and(|c| doing::cause_is_need(c, need));
            let color = if need == sim::Need::Breeding && v < 0.99 {
                BLUE
            } else {
                grade_color(v)
            };
            let mut word = doing::need_word(s, sp, need, v, r.temp);
            if flagged {
                word = tf("need-word-limit", &targs! { "text" => word });
            }
            list.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(112),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    children![text(doing::need_label(need), 12.0, INK)],
                ));
                meter(row, v, color);
                row.spawn((
                    Node {
                        width: px(132),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    children![text(word, 11.0, if flagged { color } else { BODY })],
                ));
            });
        }
    });

    // Triton's suggestion.
    if let Some(h) = r.cause.and_then(|c| doing::hint(s, sp, c)) {
        b.spawn((
            Node {
                padding: UiRect::axes(px(12), px(10)),
                flex_shrink: 0.0,
                ..panel_node(12.0)
            },
            BackgroundColor(alpha(TEAL, 0.08)),
            BorderColor::all(alpha(TEAL, 0.35)),
            children![text(
                tf("doing-tip", &targs! { "text" => h }),
                12.0,
                TEAL_SOFT
            )],
        ));
    }
}

fn pips(c: &mut ChildSpawnerCommands, have: u32, need: u32, color: Color) {
    c.spawn(Node {
        column_gap: px(4),
        ..default()
    })
    .with_children(|p| {
        for i in 0..need.min(40) {
            p.spawn((
                Node {
                    width: px(14),
                    height: px(6),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(if i < have {
                    color
                } else {
                    alpha(LINE_STRONG, 0.4)
                }),
            ));
        }
    });
}

/// A small clickable chip naming a species.
fn species_chip(c: &mut ChildSpawnerCommands, s: &sim::Sim, j: usize, color: Color) {
    let settled = s.rules[j].state == SpeciesState::Established;
    c.spawn(button_base(
        UiAction::Species(j),
        ButtonLook {
            normal: alpha(color, if settled { 0.16 } else { 0.05 }),
            hover: alpha(color, 0.3),
            active: alpha(color, 0.3),
            border: alpha(color, if settled { 0.5 } else { 0.25 }),
            border_active: color,
        },
        Node {
            height: px(24),
            padding: UiRect::horizontal(px(9)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(999)),
            ..default()
        },
    ))
    .with_children(|x| {
        x.spawn(text(
            i18n::species_name(&s.data.species[j]),
            11.0,
            if settled { INK } else { BODY },
        ));
    });
}
