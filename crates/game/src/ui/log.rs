//! The left column: the next challenge from Olympus, and Triton's log of what happened, newest
//! first, with a filter per kind of event and a "Show me" button on anything with a place.

use super::hud::{BOTTOM, LEFT_W, SIDE, TOP, kind_color, kind_icon};
use super::theme::*;
use super::{HudRoot, UiAction, UiState};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::sim_plugin::{Feed, LogKind, SimRes};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

pub struct LogPlugin;

impl Plugin for LogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_log)
            .add_systems(
                Update,
                spawn_log
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_changed::<CurrentLang>),
            )
            .add_systems(
                Update,
                (update_challenge, update_log).run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
struct LogRoot;
#[derive(Component)]
struct ChallengeCard;
#[derive(Component)]
struct LogList;
#[derive(Component)]
struct FilterRow;

const FILTERS: [Option<LogKind>; 6] = [
    None,
    Some(LogKind::Life),
    Some(LogKind::Earth),
    Some(LogKind::Seasons),
    Some(LogKind::Olympus),
    Some(LogKind::Trouble),
];

fn filter_label(f: Option<LogKind>) -> String {
    t(match f {
        None => "log-filter-all",
        Some(LogKind::Life) => "log-filter-life",
        Some(LogKind::Earth) => "log-filter-earth",
        Some(LogKind::Seasons) => "log-filter-seasons",
        Some(LogKind::Olympus) => "log-filter-olympus",
        Some(LogKind::Trouble) => "log-filter-trouble",
        Some(LogKind::Note) => "log-note",
    })
}

fn spawn_log(mut commands: Commands, old: Query<Entity, With<LogRoot>>, icons: Res<Icons>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    commands
        .spawn((
            HudRoot,
            LogRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP),
                left: px(SIDE),
                bottom: px(BOTTOM),
                width: px(LEFT_W),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
        ))
        .with_children(|col| {
            col.spawn((
                ChallengeCard,
                BlocksWorld,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(14)),
                    flex_shrink: 0.0,
                    ..panel_node(14.0)
                },
                BackgroundColor(PANEL),
                BorderColor::all(alpha(GOLD, 0.35)),
            ));
            col.spawn((
                BlocksWorld,
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_height: px(0),
                    row_gap: px(8),
                    padding: UiRect::all(px(12)),
                    ..panel_node(14.0)
                },
                BackgroundColor(PANEL),
                BorderColor::all(LINE),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Conch, 18.0, TEAL));
                    h.spawn(heading(t("log-title"), 15.0, INK));
                });
                p.spawn((
                    FilterRow,
                    Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(5),
                        row_gap: px(5),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ))
                .with_children(|row| {
                    for f in FILTERS {
                        let c = f.map(kind_color).unwrap_or(TEAL);
                        let look = ButtonLook {
                            normal: Color::NONE,
                            hover: alpha(c, 0.16),
                            active: alpha(c, 0.22),
                            border: alpha(c, 0.35),
                            border_active: c,
                        };
                        row.spawn(button_base(
                            UiAction::LogFilter(f),
                            look,
                            Node {
                                height: px(24),
                                padding: UiRect::horizontal(px(9)),
                                column_gap: px(5),
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px(999)),
                                ..default()
                            },
                        ))
                        .with_children(|b| {
                            if let Some(k) = f {
                                b.spawn((
                                    Node {
                                        width: px(7),
                                        height: px(7),
                                        border_radius: BorderRadius::all(px(4)),
                                        ..default()
                                    },
                                    BackgroundColor(kind_color(k)),
                                ));
                            }
                            b.spawn(text(filter_label(f), 11.0, INK));
                        });
                    }
                });
                p.spawn((
                    LogList,
                    ScrollArea,
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        min_height: px(0),
                        row_gap: px(6),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ));
            });
        });
}

/// The first challenge still open, with a progress bar.
fn update_challenge(
    mut commands: Commands,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    card: Query<Entity, With<ChallengeCard>>,
    added: Query<(), Added<ChallengeCard>>,
    mut last: Local<Option<(usize, usize, usize, usize)>>,
) {
    let Ok(card) = card.single() else { return };
    let s = &sim.0;
    let active = s.active_goals();
    let key = match active.first() {
        Some(&g) => {
            let (have, need) = s.goal_progress(g);
            (g, have, need, active.len())
        }
        None => (usize::MAX, 0, 0, 0),
    };
    if *last == Some(key) && !lang.is_changed() && added.is_empty() {
        return;
    }
    *last = Some(key);
    commands.entity(card).despawn_children();
    commands.entity(card).with_children(|c| {
        c.spawn(Node {
            column_gap: px(6),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|h| {
            h.spawn(icons.node(Icon::Glory, 14.0, GOLD));
            h.spawn(label(t("challenge-next"), GOLD));
        });
        let Some(&g) = active.first() else {
            c.spawn(text(t("goals-all-done"), 13.0, BODY));
            return;
        };
        let d = &s.data.goals[g];
        let (have, need) = (key.1, key.2);
        c.spawn(heading(i18n::goal_title(d), 16.0, INK));
        c.spawn(text(i18n::goal_text(d), 13.0, BODY));
        c.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            margin: UiRect::top(px(2)),
            ..default()
        })
        .with_children(|r| {
            r.spawn(bar(have as f32 / need.max(1) as f32, GOLD, 6.0));
            r.spawn(text(
                tf(
                    "challenge-progress",
                    &targs! { "have" => have.min(need) as i64, "need" => need as i64 },
                ),
                12.0,
                QUIET,
            ));
            r.spawn(chip(
                tf(
                    "challenge-reward",
                    &targs! { "reward" => d.reward.round() as i64 },
                ),
                GOLD,
                false,
            ));
        });
        if active.len() > 1 {
            c.spawn(text(
                tf(
                    "challenge-more",
                    &targs! { "count" => (active.len() - 1) as i64 },
                ),
                11.0,
                QUIET,
            ));
        }
    });
}

/// Triton's log, newest first, rebuilt when something new arrives or the filter changes.
#[allow(clippy::too_many_arguments)]
fn update_log(
    mut commands: Commands,
    feed: Res<Feed>,
    ui: Res<UiState>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    list: Query<Entity, With<LogList>>,
    added: Query<(), Added<LogList>>,
    mut last: Local<Option<(u64, Option<LogKind>)>>,
) {
    let Ok(list) = list.single() else { return };
    let key = (feed.pushed, ui.log_filter);
    if *last == Some(key) && !lang.is_changed() && added.is_empty() {
        return;
    }
    *last = Some(key);
    commands.entity(list).despawn_children();
    let shown: Vec<_> = feed
        .lines
        .iter()
        .rev()
        .filter(|l| ui.log_filter.is_none_or(|f| f == l.kind))
        .take(40)
        .collect();
    commands.entity(list).with_children(|c| {
        if shown.is_empty() {
            c.spawn(text(t("log-empty"), 12.0, QUIET));
        }
        for line in shown {
            let color = kind_color(line.kind);
            c.spawn((
                Node {
                    column_gap: px(10),
                    padding: UiRect::all(px(8)),
                    border_radius: BorderRadius::all(px(10)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(CARD),
            ))
            .with_children(|e| {
                e.spawn(icons.tile(kind_icon(line.kind), 28.0, color, 8.0));
                e.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    row_gap: px(2),
                    ..default()
                })
                .with_children(|v| {
                    v.spawn(Node {
                        column_gap: px(6),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|h| {
                        let title = if line.title.is_empty() {
                            filter_label(Some(line.kind))
                        } else {
                            line.title.clone()
                        };
                        h.spawn(heading(title, 13.0, color));
                        if let Some((season, year)) = line.when {
                            h.spawn(text(
                                tf(
                                    "log-when",
                                    &targs! { "season" => i18n::season(season), "year" => year as i64 },
                                ),
                                11.0,
                                QUIET,
                            ));
                        }
                    });
                    v.spawn(text(line.text.clone(), 12.0, BODY));
                    if line.col.is_some() || line.species.is_some() {
                        v.spawn(Node {
                            column_gap: px(6),
                            margin: UiRect::top(px(3)),
                            ..default()
                        })
                        .with_children(|b| {
                            if let Some(col) = line.col {
                                small_button(b, &icons, UiAction::ShowMe(col), Icon::Pin, t("log-show-me"));
                            }
                            if let Some(sp) = line.species {
                                small_button(b, &icons, UiAction::Species(sp), Icon::Fish, t("log-about"));
                            }
                        });
                    }
                });
            });
        }
    });
}

fn small_button(
    b: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: UiAction,
    icon: Icon,
    label_text: String,
) {
    b.spawn(button_base(
        action,
        ButtonLook::OUTLINE,
        Node {
            height: px(24),
            padding: UiRect::horizontal(px(8)),
            column_gap: px(5),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(7)),
            ..default()
        },
    ))
    .with_children(|c| {
        c.spawn(icons.node(icon, 12.0, TEAL_SOFT));
        c.spawn(text(label_text, 11.0, TEAL_SOFT));
    });
}
