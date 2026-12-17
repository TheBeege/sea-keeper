//! The codex: every species of a branch laid out by tier, coloured by how it is doing, with
//! what the picked species eats and what eats it lit up.

use super::theme::*;
use super::{HudRoot, UiAction, UiState};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::sim_plugin::SimRes;
use crate::targs;
use crate::view::Selection;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use sim::{Branch, SpeciesState};
use std::hash::{Hash, Hasher};

pub struct CodexPlugin;

impl Plugin for CodexPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_codex.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
struct CodexRoot;

/// What the open codex was built from: branch, Book of Pranks open, picked species, state hash.
type CodexKey = (Branch, bool, Option<usize>, u64);

const BRANCH_ORDER: [Branch; 7] = [
    Branch::Vents,
    Branch::OpenOcean,
    Branch::Kelp,
    Branch::Seeps,
    Branch::Reef,
    Branch::Polar,
    Branch::WhaleFall,
];

fn state_code(st: SpeciesState) -> u8 {
    match st {
        SpeciesState::Locked => 0,
        SpeciesState::Eligible => 1,
        SpeciesState::Establishing { .. } => 2,
        SpeciesState::Established => 3,
        SpeciesState::Cooldown { .. } => 4,
    }
}

/// Below this height (in interface pixels, such as a phone on its side) the codex tightens up:
/// a one-line header with icon buttons, one sideways-scrolling row of tabs, and the endgames,
/// legend, and tiers scrolling together as one page. Matches the settings screen's cut-off.
const SHORT_H: f32 = 700.0;

/// The codex's main scrolling page; its scroll survives rebuilds on the same tab.
#[derive(Component)]
struct CodexScroll;

/// The row of tabs (inside a sideways scroller on a short screen).
#[derive(Component)]
struct CodexTabs;

/// The picked species' detail column; its scroll survives rebuilds for the same species.
#[derive(Component)]
struct DetailScroll;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_codex(
    mut commands: Commands,
    ui: Res<UiState>,
    selection: Res<Selection>,
    sim: Res<SimRes>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    root: Query<Entity, With<CodexRoot>>,
    hud: Query<(), With<HudRoot>>,
    profile: Res<crate::profile::Profile>,
    (windows, ui_scale, pages, details, tab_rows, scrolls): (
        Query<&Window, With<bevy::window::PrimaryWindow>>,
        Res<UiScale>,
        Query<&ScrollPosition, With<CodexScroll>>,
        Query<&ScrollPosition, (With<DetailScroll>, Without<CodexScroll>)>,
        Query<&ChildOf, With<CodexTabs>>,
        Query<&ScrollPosition>,
    ),
    mut last: Local<Option<(CodexKey, bool)>>,
) {
    if !ui.codex_open {
        for e in &root {
            commands.entity(e).despawn();
        }
        *last = None;
        return;
    }
    if hud.is_empty() {
        return;
    }
    let short = windows
        .single()
        .map(|w| w.height() / ui_scale.0.max(0.1) < SHORT_H)
        .unwrap_or(false);
    let s = &sim.0;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for r in &s.rules {
        state_code(r.state).hash(&mut h);
    }
    s.endgames_won.hash(&mut h);
    profile.pranks.hash(&mut h);
    let key = (
        ui.codex_branch,
        ui.codex_pranks,
        selection.species,
        h.finish(),
    );
    if *last == Some((key, short)) && !lang.is_changed() && !root.is_empty() {
        return;
    }
    // Keep the page where it was scrolled to while it shows the same tab (picking a species
    // or a species settling rebuilds the codex), and the detail while it shows the same species.
    let (page_scroll, detail_scroll) = match *last {
        Some(((b, pr, sp, _), _)) if !root.is_empty() && (b, pr) == (key.0, key.1) => (
            pages.iter().next().map(|p| p.0).unwrap_or_default(),
            if sp == key.2 {
                details.iter().next().map(|p| p.0).unwrap_or_default()
            } else {
                Vec2::ZERO
            },
        ),
        _ => (Vec2::ZERO, Vec2::ZERO),
    };
    // The tab row stays where it was scrolled to, so the tab just picked stays in view.
    let tabs_scroll = tab_rows
        .iter()
        .next()
        .and_then(|c| scrolls.get(c.parent()).ok())
        .map_or(0.0, |p| p.0.x);
    *last = Some((key, short));
    for e in &root {
        commands.entity(e).despawn();
    }
    let picked = selection.species;
    commands
        .spawn((
            HudRoot,
            CodexRoot,
            BlocksWorld,
            GlobalZIndex(50),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(if short { 6 } else { 28 })),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.02, 0.05, 0.7)),
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: percent(100),
                    max_width: px(1320),
                    height: percent(100),
                    max_height: px(860),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if short { 6 } else { 14 }),
                    padding: if short {
                        UiRect::axes(px(12), px(8))
                    } else {
                        UiRect::all(px(20))
                    },
                    ..panel_node(if short { 12.0 } else { 18.0 })
                },
                BackgroundColor(Color::srgb(0.035, 0.082, 0.145)),
                BorderColor::all(LINE),
            ))
            .with_children(|p| {
                header(p, &icons, short);
                tabs(p, s, &ui, &icons, &profile, short, tabs_scroll);
                // One page that scrolls: on a short screen the endgames and legend scroll with
                // the tiers, so the species get the whole height.
                let page = (
                    CodexScroll,
                    ScrollArea,
                    ScrollPosition(page_scroll),
                    Node {
                        flex_grow: 1.0,
                        min_height: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(if short { 10 } else { 12 }),
                        padding: UiRect::right(px(6)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                );
                if ui.codex_pranks {
                    p.spawn(page)
                        .with_children(|b| book_of_pranks(b, s, &profile, &icons, short));
                    return;
                }
                if !short {
                    endgames(p, s, &icons, false);
                    legend(p);
                }
                p.spawn(Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    column_gap: px(if short { 10 } else { 16 }),
                    ..default()
                })
                .with_children(|body| {
                    body.spawn(page).with_children(|tiers| {
                        if short {
                            endgames(tiers, s, &icons, true);
                            legend(tiers);
                        }
                        tier_rows(tiers, s, ui.codex_branch, picked, &icons)
                    });
                    body.spawn((
                        DetailScroll,
                        ScrollArea,
                        ScrollPosition(detail_scroll),
                        Node {
                            width: px(if short { 300 } else { 340 }),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(10),
                            padding: UiRect::all(px(if short { 10 } else { 14 })),
                            overflow: Overflow::scroll_y(),
                            ..panel_node(14.0)
                        },
                        BackgroundColor(CARD),
                        BorderColor::all(LINE),
                    ))
                    .with_children(|d| detail(d, s, picked, &icons));
                });
            });
        });
}

fn header(p: &mut ChildSpawnerCommands, icons: &Icons, short: bool) {
    p.spawn(Node {
        column_gap: px(if short { 8 } else { 10 }),
        align_items: AlignItems::Center,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|h| {
        h.spawn(icons.node(Icon::Codex, if short { 18.0 } else { 24.0 }, TEAL));
        if short {
            // Title only; the buttons keep their labels when there is room for them.
            h.spawn(heading(t("codex-title"), 17.0, INK));
        } else {
            h.spawn(Node {
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|v| {
                v.spawn(heading(t("codex-title"), 22.0, INK));
                v.spawn(text(t("codex-sub"), 12.0, QUIET));
            });
        }
        h.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        let size = if short { 30.0 } else { 36.0 };
        let buttons: [(UiAction, Icon, Color, &str); 2] = [
            (UiAction::OpenAchievements, Icon::Laurel, GOLD, "ach-open"),
            (UiAction::CloseCodex, Icon::Close, INK, "codex-close"),
        ];
        h.spawn(button_base(
            super::stats::StatsAction::Open,
            ButtonLook::OUTLINE,
            row_node(size),
        ))
        .with_children(|b| {
            b.spawn(icons.node(Icon::Chart, 14.0, TEAL));
            b.spawn(text(t("stats-open"), 13.0, INK));
        });
        for (action, icon, color, key) in buttons {
            h.spawn(button_base(action, ButtonLook::OUTLINE, row_node(size)))
                .with_children(|b| {
                    b.spawn(icons.node(icon, 14.0, color));
                    b.spawn(text(t(key), 13.0, INK));
                });
        }
    });
}

fn tabs(
    p: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    ui: &UiState,
    icons: &Icons,
    profile: &crate::profile::Profile,
    short: bool,
    scroll: f32,
) {
    // On a short screen the tabs sit in one row that scrolls sideways, so they never take more
    // than one line of the page.
    let row = if short {
        super::hscroll::spawn_scrolled(p, 1320.0, 6.0, scroll)
    } else {
        p.spawn(Node {
            column_gap: px(8),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            flex_shrink: 0.0,
            ..default()
        })
        .id()
    };
    p.commands().entity(row).insert(CodexTabs);
    let tab_node = || row_node(if short { 32.0 } else { 40.0 });
    let icon_size = if short { 15.0 } else { 18.0 };
    p.commands().entity(row).with_children(|row| {
        for b in BRANCH_ORDER {
            let (icon, color) = branch_look(b);
            let in_branch: Vec<usize> = (0..s.data.species.len())
                .filter(|&i| in_tab(s, i, b))
                .collect();
            let settled = in_branch
                .iter()
                .filter(|&&i| s.rules[i].state == SpeciesState::Established)
                .count();
            let look = ButtonLook {
                normal: Color::NONE,
                hover: alpha(color, 0.14),
                active: alpha(color, 0.2),
                border: LINE,
                border_active: color,
            };
            row.spawn(button_base(UiAction::CodexBranch(b), look, tab_node()))
                .with_children(|x| {
                    x.spawn(icons.node(icon, icon_size, color));
                    x.spawn(heading(i18n::branch_tab(b), 13.0, INK));
                    x.spawn(text(
                        tf(
                            "codex-count",
                            &targs! { "settled" => settled as i64, "total" => in_branch.len() as i64 },
                        ),
                        12.0,
                        if !ui.codex_pranks && b == ui.codex_branch {
                            color
                        } else {
                            QUIET
                        },
                    ));
                });
        }
        if s.data.gods.pranks.is_empty() {
            return;
        }
        let look = ButtonLook {
            normal: Color::NONE,
            hover: alpha(GOLD, 0.14),
            active: alpha(GOLD, 0.2),
            border: LINE,
            border_active: GOLD,
        };
        let seen = pranks_seen(s, profile);
        row.spawn(button_base(UiAction::CodexPranks, look, tab_node()))
            .with_children(|x| {
                x.spawn(icons.node(Icon::Trident, icon_size, GOLD));
                x.spawn(heading(t("codex-pranks-tab"), 13.0, INK));
                x.spawn(text(
                    tf(
                        "codex-count",
                        &targs! { "settled" => seen as i64, "total" => s.data.gods.pranks.len() as i64 },
                    ),
                    12.0,
                    if ui.codex_pranks { GOLD } else { QUIET },
                ));
            });
    });
}

fn pranks_seen(s: &sim::Sim, profile: &crate::profile::Profile) -> usize {
    s.data
        .gods
        .pranks
        .iter()
        .filter(|p| profile.pranks.contains(&p.id))
        .count()
}

/// Every prank, grouped by god: the story once pulled, a hint before.
fn book_of_pranks(
    p: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    profile: &crate::profile::Profile,
    icons: &Icons,
    short: bool,
) {
    p.spawn(text(t("codex-pranks-sub"), 12.0, QUIET));
    for g in 0..s.data.gods.gods.len() {
        let id = &s.data.gods.gods[g].id;
        let (icon, color) = crate::gods::god_look(id);
        let god = i18n::god_name(s, g);
        p.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|h| {
            h.spawn(icons.tile(icon, 34.0, color, 17.0));
            h.spawn(heading(god.clone(), 16.0, INK));
            h.spawn(text(t(&format!("god-when-{id}")), 12.0, QUIET));
        });
        p.spawn(Node {
            column_gap: px(10),
            row_gap: px(10),
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|row| {
            for pi in s.pranks_on(g).collect::<Vec<_>>() {
                let def = &s.data.gods.pranks[pi];
                let Some(sp) = s.species_index(&def.species) else {
                    continue;
                };
                let name = i18n::species_name(&s.data.species[sp]);
                let pulled = profile.pranks.contains(&def.id);
                row.spawn((
                    Node {
                        // Two to a row on a phone, growing to fill it.
                        width: px(if short { 340 } else { 390 }),
                        flex_grow: if short { 1.0 } else { 0.0 },
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        padding: UiRect::axes(px(12), px(9)),
                        ..panel_node(10.0)
                    },
                    BackgroundColor(if pulled { alpha(GOLD, 0.08) } else { CARD }),
                    BorderColor::all(if pulled { alpha(GOLD, 0.7) } else { LINE }),
                ))
                .with_children(|c| {
                    c.spawn(Node {
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|h| {
                        h.spawn(icons.node(Icon::Fish, 16.0, if pulled { GOLD } else { QUIET }));
                        h.spawn(heading(name.clone(), 14.0, INK));
                        h.spawn(text(t("codex-pranks-vs"), 11.0, QUIET));
                        h.spawn(icons.node(icon, 14.0, color));
                        h.spawn(text(god.clone(), 13.0, color));
                    });
                    if pulled {
                        c.spawn(text(
                            format!("\u{201c}{}\u{201d}", i18n::prank_line(s, pi)),
                            12.0,
                            GOLD_SOFT,
                        ));
                        c.spawn(text(i18n::prank_story(s, pi), 11.0, BODY));
                    } else {
                        c.spawn(text(
                            tf(
                                "codex-pranks-locked",
                                &targs! { "species" => name, "god" => god.clone() },
                            ),
                            11.0,
                            QUIET,
                        ));
                    }
                });
            }
        });
    }
}

/// The endgames: one card per route plus the capstone, with progress toward each.
/// On a short screen each card is one line (title and progress), so the species show first.
fn endgames(p: &mut ChildSpawnerCommands, s: &sim::Sim, icons: &Icons, short: bool) {
    if s.data.endgames.endgames.is_empty() {
        return;
    }
    p.spawn(Node {
        column_gap: px(8),
        row_gap: px(8),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Stretch,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        for (i, e) in s.data.endgames.endgames.iter().enumerate() {
            let won = s.endgame_won(i);
            let (have, need) = s.endgame_progress(i);
            let color = match e.route {
                Some(sim::Route::Deep) => ORANGE,
                Some(sim::Route::OpenWater) => BLUE,
                Some(sim::Route::Coastal) => GREEN,
                Some(sim::Route::Polar) => ICE,
                None => GOLD,
            };
            row.spawn((
                Node {
                    width: px(if short { 220 } else { 300 }),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    padding: UiRect::axes(px(12), px(if short { 6 } else { 8 })),
                    ..panel_node(10.0)
                },
                BackgroundColor(if won { alpha(GOLD, 0.1) } else { CARD }),
                BorderColor::all(if won { alpha(GOLD, 0.8) } else { LINE }),
            ))
            .with_children(|c| {
                c.spawn(Node {
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Laurel, 16.0, if won { GOLD } else { color }));
                    h.spawn(heading(i18n::endgame_title(e), 14.0, INK));
                    h.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    });
                    h.spawn(text(
                        if won {
                            t("endgame-won")
                        } else {
                            tf(
                                "codex-count",
                                &targs! { "settled" => have as i64, "total" => need as i64 },
                            )
                        },
                        12.0,
                        if won { GOLD } else { QUIET },
                    ));
                });
                if !short {
                    c.spawn(text(i18n::endgame_text(e), 11.0, BODY));
                }
            });
        }
    });
}

fn legend(p: &mut ChildSpawnerCommands) {
    p.spawn(Node {
        column_gap: px(14),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        align_items: AlignItems::Center,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|l| {
        for (key, c) in [
            ("state-established", GREEN),
            ("state-establishing", BLUE),
            ("state-eligible", BODY),
            ("state-cooldown", RED),
            ("state-locked", QUIET),
            ("codex-eats", GREEN),
            ("codex-eaten-by", PINK),
        ] {
            l.spawn(Node {
                column_gap: px(5),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|x| {
                x.spawn((
                    Node {
                        width: px(10),
                        height: px(10),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BorderColor::all(c),
                ));
                x.spawn(text(t(key), 11.0, BODY));
            });
        }
    });
}

/// Does species `i` belong on branch tab `b`? Its own branch always; from tier 4 up, also
/// every branch of its route, and of any route whose tier 4+ animals it eats (orcas show
/// up everywhere).
fn in_tab(s: &sim::Sim, i: usize, b: Branch) -> bool {
    let def = &s.data.species[i];
    if def.branch == b {
        return true;
    }
    if def.tier < 4 {
        return false;
    }
    def.branch.route() == b.route()
        || def.diet.iter().any(|d| {
            s.data
                .species
                .iter()
                .any(|o| o.id == d.food && o.tier >= 4 && o.branch.route() == b.route())
        })
}

fn tier_rows(
    p: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    branch: Branch,
    picked: Option<usize>,
    icons: &Icons,
) {
    let in_branch: Vec<usize> = (0..s.data.species.len())
        .filter(|&i| in_tab(s, i, branch))
        .collect();
    let mut tiers: Vec<u8> = in_branch.iter().map(|&i| s.data.species[i].tier).collect();
    tiers.sort_unstable();
    tiers.dedup();
    let picked_def = picked.map(|j| &s.data.species[j]);
    for tier in tiers {
        p.spawn(Node {
            column_gap: px(12),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: px(64),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(4),
                padding: UiRect::top(px(8)),
                ..default()
            })
            .with_children(|l| {
                l.spawn(chip(
                    tf("tier-chip", &targs! { "tier" => tier as i64 }),
                    tier_color(tier),
                    true,
                ));
            });
            row.spawn(Node {
                flex_grow: 1.0,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|cards| {
                for &i in in_branch
                    .iter()
                    .filter(|&&i| s.data.species[i].tier == tier)
                {
                    let def = &s.data.species[i];
                    let eaten_by_picked =
                        picked_def.is_some_and(|p| p.diet.iter().any(|d| d.food == def.id));
                    let eats_picked =
                        picked_def.is_some_and(|p| def.diet.iter().any(|d| d.food == p.id));
                    species_card(
                        cards,
                        s,
                        i,
                        picked == Some(i),
                        eaten_by_picked,
                        eats_picked,
                        icons,
                    );
                }
            });
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn species_card(
    cards: &mut ChildSpawnerCommands,
    s: &sim::Sim,
    i: usize,
    is_picked: bool,
    food_of_picked: bool,
    eats_picked: bool,
    icons: &Icons,
) {
    let def = &s.data.species[i];
    let st = s.rules[i].state;
    let kind = Kind::of(s, i);
    let (word, state_color) = state_look(st);
    let locked = st == SpeciesState::Locked;
    let border = if is_picked {
        GOLD
    } else if food_of_picked {
        GREEN
    } else if eats_picked {
        PINK
    } else {
        match st {
            SpeciesState::Established => alpha(GREEN, 0.7),
            SpeciesState::Establishing { .. } => alpha(BLUE, 0.7),
            SpeciesState::Cooldown { .. } => alpha(RED, 0.6),
            _ => LINE,
        }
    };
    let normal = if food_of_picked {
        alpha(GREEN, 0.12)
    } else if eats_picked {
        alpha(PINK, 0.12)
    } else {
        CARD
    };
    let ink = if locked { QUIET } else { INK };
    cards
        .spawn(button_base(
            UiAction::Species(i),
            ButtonLook {
                normal,
                hover: alpha(TEAL, 0.14),
                active: alpha(GOLD, 0.14),
                border,
                border_active: GOLD,
            },
            Node {
                width: px(178),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|h| {
                h.spawn(icons.tile(
                    species_icon(s, i),
                    30.0,
                    if locked { QUIET } else { kind.color() },
                    8.0,
                ));
                h.spawn(Node {
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_children(|n| {
                    n.spawn(heading(i18n::species_name(def), 12.0, ink));
                });
            });
            c.spawn(Node {
                column_gap: px(5),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|r| {
                r.spawn(chip(
                    kind.label(),
                    if locked { QUIET } else { kind.color() },
                    false,
                ));
            });
            c.spawn(text(word, 11.0, state_color));
        });
}

fn detail(d: &mut ChildSpawnerCommands, s: &sim::Sim, picked: Option<usize>, icons: &Icons) {
    let Some(i) = picked else {
        d.spawn(icons.node(Icon::Codex, 28.0, QUIET));
        d.spawn(text(t("codex-pick"), 13.0, QUIET));
        return;
    };
    let def = &s.data.species[i];
    let kind = Kind::of(s, i);
    let (word, state_color) = state_look(s.rules[i].state);
    d.spawn(icons.tile(species_icon(s, i), 52.0, kind.color(), 14.0));
    d.spawn(heading(i18n::species_name(def), 19.0, INK));
    d.spawn(Node {
        column_gap: px(6),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..default()
    })
    .with_children(|c| {
        c.spawn(chip(
            tf("tier-chip", &targs! { "tier" => def.tier as i64 }),
            tier_color(def.tier),
            true,
        ));
        c.spawn(chip(kind.label(), kind.color(), false));
        c.spawn(chip(word, state_color, true));
    });
    d.spawn(label(t("sp-fact"), GOLD));
    d.spawn(text(i18n::species_fact(def), 12.0, BODY));
    d.spawn(Node {
        column_gap: px(8),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        margin: UiRect::top(px(4)),
        ..default()
    })
    .with_children(|b| {
        b.spawn(button_base(
            UiAction::ShowOnMap(i),
            ButtonLook::PRIMARY,
            row_node(36.0),
        ))
        .with_children(|x| {
            x.spawn(icons.node(Icon::Pin, 15.0, ON_ACCENT));
            x.spawn(heading(t("sp-show-map"), 13.0, ON_ACCENT));
        });
        b.spawn(button_base(
            UiAction::CloseCodex,
            ButtonLook::OUTLINE,
            row_node(36.0),
        ))
        .with_children(|x| {
            x.spawn(icons.node(Icon::ChevronRight, 15.0, INK));
            x.spawn(text(t("codex-details"), 13.0, INK));
        });
    });
}
