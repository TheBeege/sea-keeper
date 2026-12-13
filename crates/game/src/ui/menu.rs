//! The main menu: the title, one card per starting branch, and Continue / Settings / language.

use super::theme::*;
use super::{UiAction, despawn_all};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::profile::Profile;
use crate::settings::SettingsAction;
use crate::sim_plugin::{DataRes, MAP_SIZES, MapSize};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use sim::Start;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                spawn_menu
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_changed::<CurrentLang>),
            )
            .add_systems(Update, update_map_specs.run_if(in_state(AppState::Menu)))
            .add_systems(OnExit(AppState::Menu), despawn_all::<MenuRoot>);
    }
}

#[derive(Component)]
struct MenuRoot;

/// How a starting branch is shown on its card.
pub struct BranchLook {
    pub start: Start,
    pub icon: Icon,
    pub color: Color,
    pub blurb: &'static str,
    pub energy: &'static str,
    /// 1 gentle, 2 steady, 3 hard.
    pub level: usize,
}

pub const BRANCHES: [BranchLook; 6] = [
    BranchLook {
        start: Start::Vents,
        icon: Icon::Vents,
        color: ORANGE,
        blurb: "branch-blurb-vents",
        energy: "branch-energy-vents",
        level: 1,
    },
    BranchLook {
        start: Start::OpenOcean,
        icon: Icon::Ocean,
        color: BLUE,
        blurb: "branch-blurb-open",
        energy: "branch-energy-open",
        level: 1,
    },
    BranchLook {
        start: Start::Kelp,
        icon: Icon::Kelp,
        color: GREEN,
        blurb: "branch-blurb-kelp",
        energy: "branch-energy-kelp",
        level: 2,
    },
    BranchLook {
        start: Start::Seeps,
        icon: Icon::Seeps,
        color: VIOLET,
        blurb: "branch-blurb-seeps",
        energy: "branch-energy-seeps",
        level: 2,
    },
    BranchLook {
        start: Start::Reef,
        icon: Icon::Reef,
        color: PINK,
        blurb: "branch-blurb-reef",
        energy: "branch-energy-reef",
        level: 3,
    },
    BranchLook {
        start: Start::WhaleFall,
        icon: Icon::WhaleFall,
        color: BONE,
        blurb: "branch-blurb-whalefall",
        energy: "branch-energy-whalefall",
        level: 2,
    },
];

fn spawn_menu(
    mut commands: Commands,
    old: Query<Entity, With<MenuRoot>>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    profile: Res<Profile>,
    data: Res<DataRes>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let root = commands
        .spawn((
            MenuRoot,
            BlocksWorld,
            // Scrolls when the screen is too short for it (the interface also shrinks to fit
            // small screens, see `settings::fit_scale`).
            ScrollArea,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::new(px(24), px(24), px(32), px(24)),
                row_gap: px(14),
                overflow: Overflow::scroll_y(),
                // Without this the widest row (the branch cards) sets the screen's minimum
                // width, and on a narrow screen the menu runs off both sides.
                min_width: px(0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.027, 0.067, 0.122)),
        ))
        .id();
    commands.entity(root).with_children(|r| {
        // Title: Poseidon over Sea Keeper, with the trident.
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            margin: UiRect::top(px(8)),
            ..default()
        })
        .with_children(|title| {
            title
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|k| {
                    k.spawn(icons.node(Icon::Trident, 22.0, TEAL));
                    k.spawn(heading(t("menu-kicker"), 18.0, TEAL_SOFT));
                });
            title.spawn(heading(t("menu-title"), 60.0, INK));
        });
        r.spawn((
            text(t("menu-intro"), 18.0, BODY),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: px(760),
                ..default()
            },
        ));
        r.spawn((
            label(t("menu-choose"), QUIET),
            Node {
                margin: UiRect::top(px(6)),
                ..default()
            },
        ));
        if !profile.laurels.is_empty() {
            r.spawn(Node {
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|l| {
                l.spawn(icons.node(Icon::Laurel, 18.0, GOLD));
                l.spawn(text(
                    tf(
                        "menu-laurels",
                        &targs! {
                            "count" => profile.laurels.len() as i64,
                            "glory" => (profile.laurels.len() as f64 * data.0.endgames.laurel_glory).round() as i64,
                        },
                    ),
                    14.0,
                    GOLD_SOFT,
                ));
            });
        }
        // One card per starting branch.
        r.spawn(Node {
            column_gap: px(16),
            justify_content: JustifyContent::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(16),
            // Full width so the cards wrap on a narrow screen instead of running off it.
            width: percent(100),
            max_width: px(1400),
            flex_shrink: 0.0,
            margin: UiRect::top(px(8)),
            ..default()
        })
        .with_children(|row| {
            for b in &BRANCHES {
                let locked = b.start == Start::WhaleFall && !profile.whale_fall;
                branch_card(row, b, &icons, locked);
            }
        });
        // Map size for a new game, with what it asks of the computer.
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8),
            margin: UiRect::top(px(6)),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                column_gap: px(12),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(label(t("map-size"), QUIET));
                row.spawn((
                    Node {
                        column_gap: px(4),
                        padding: UiRect::all(px(4)),
                        ..panel_node(12.0)
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(LINE),
                ))
                .with_children(|seg| {
                    for (n, key, ..) in MAP_SIZES {
                        seg.spawn(button_base(
                            UiAction::MapSize(n),
                            ButtonLook::SEGMENT,
                            Node {
                                min_width: px(104),
                                ..row_node(36.0)
                            },
                        ))
                        .with_children(|b| {
                            b.spawn(heading(t(key), 14.0, INK));
                            b.spawn(text(format!("{n}x{n}"), 12.0, QUIET));
                        });
                    }
                });
            });
            col.spawn((
                MapSpecs,
                text("", 12.0, QUIET),
                TextLayout::justify(Justify::Center),
            ));
        });
        r.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        // Continue, settings, language.
        r.spawn(Node {
            column_gap: px(12),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            if crate::sim_plugin::autosave_path().exists() {
                row.spawn(button_base(
                    UiAction::Continue,
                    ButtonLook {
                        normal: alpha(TEAL, 0.14),
                        border: alpha(TEAL, 0.6),
                        ..ButtonLook::OUTLINE
                    },
                    row_node(48.0),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Play, 16.0, INK));
                    b.spawn(heading(t("menu-continue"), 16.0, INK));
                });
            }
            row.spawn(button_base(
                SettingsAction::Open,
                ButtonLook {
                    normal: PANEL,
                    ..ButtonLook::OUTLINE
                },
                row_node(48.0),
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Gear, 18.0, INK));
                b.spawn(text(t("settings-open"), 15.0, INK));
            });
            row.spawn(button_base(
                SettingsAction::Open,
                ButtonLook {
                    normal: PANEL,
                    ..ButtonLook::OUTLINE
                },
                row_node(48.0),
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Globe, 18.0, INK));
                b.spawn(text(i18n::endonym(lang.0), 15.0, INK));
            });
        });
    });
}

#[derive(Component)]
struct MapSpecs;

/// Recommended specs for the chosen map size, under the size buttons.
fn update_map_specs(size: Res<MapSize>, mut q: Query<&mut Text, With<MapSpecs>>) {
    let (cores, ram, gpu) = MAP_SIZES
        .iter()
        .find(|m| m.0 >= size.0)
        .or(MAP_SIZES.last())
        .map(|m| (m.2, m.3, m.4))
        .unwrap_or((4, 8, true));
    let line = tf(
        "map-specs",
        &targs! {
            "cores" => cores as i64,
            "ram" => ram as i64,
            "gpu" => t(if gpu { "map-gpu-dedicated" } else { "map-gpu-integrated" }),
        },
    );
    let full = format!("{line} {}", t("map-specs-note"));
    for mut text in &mut q {
        if text.0 != full {
            text.0 = full.clone();
        }
    }
}

fn branch_card(parent: &mut ChildSpawnerCommands, b: &BranchLook, icons: &Icons, locked: bool) {
    let look = ButtonLook {
        normal: alpha(Color::srgb(0.039, 0.094, 0.165), 0.92),
        hover: alpha(Color::srgb(0.063, 0.149, 0.243), 0.96),
        border: LINE,
        border_active: TEAL,
        ..ButtonLook::CARD
    };
    let node = Node {
        width: px(212),
        min_height: px(300),
        flex_direction: FlexDirection::Column,
        row_gap: px(12),
        padding: UiRect::new(px(18), px(18), px(24), px(18)),
        border_radius: BorderRadius::all(px(16)),
        ..default()
    };
    if locked {
        // Not a button yet: dimmed, with what unlocks it.
        parent
            .spawn((
                Node {
                    border: UiRect::all(px(1)),
                    ..node
                },
                BackgroundColor(alpha(Color::srgb(0.039, 0.094, 0.165), 0.6)),
                BorderColor::all(LINE),
            ))
            .with_children(|c| {
                c.spawn(icons.tile(b.icon, 56.0, alpha(b.color, 0.35), 14.0));
                c.spawn(heading(i18n::start_label(b.start), 22.0, QUIET));
                c.spawn((
                    text(t("branch-locked-whalefall"), 14.0, QUIET),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
            });
        return;
    }
    parent
        .spawn(button_base(UiAction::Start(b.start), look, node))
        .with_children(|c| {
            if b.start == Start::Vents {
                c.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(-12),
                        left: px(18),
                        padding: UiRect::axes(px(10), px(3)),
                        border_radius: BorderRadius::all(px(999)),
                        ..default()
                    },
                    BackgroundColor(TEAL),
                    children![heading(t("menu-suggested"), 12.0, ON_ACCENT)],
                ));
            }
            c.spawn(icons.tile(b.icon, 56.0, b.color, 14.0));
            c.spawn(heading(i18n::start_label(b.start), 22.0, INK));
            c.spawn((
                text(t(b.blurb), 14.0, BODY),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            c.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            })
            .with_children(|d| {
                for i in 0..3 {
                    d.spawn((
                        Node {
                            width: px(18),
                            height: px(6),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(if i < b.level { TEAL } else { LINE }),
                    ));
                }
                d.spawn(text(
                    t(
                        ["difficulty-gentle", "difficulty-steady", "difficulty-hard"]
                            [b.level.clamp(1, 3) - 1],
                    ),
                    13.0,
                    BODY,
                ));
            });
            c.spawn(text(
                tf("branch-energy", &targs! { "energy" => t(b.energy) }),
                12.0,
                QUIET,
            ));
        });
}
