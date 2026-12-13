//! The achievements screen: every achievement as a card, earned ones in gold, with progress
//! bars for the counting ones. Opens from the main menu and from the codex.

use super::UiAction;
use super::theme::*;
use crate::achievements::Achievements;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::sim_plugin::{DataRes, SimRes};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use sim::achievements::{AchievementDef, AchievementKind};

/// Is the achievements screen open?
#[derive(Resource, Default)]
pub struct AchievementsOpen(pub bool);

pub struct AchievementsUiPlugin;

impl Plugin for AchievementsUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AchievementsOpen>()
            .add_systems(Update, update_screen);
    }
}

#[derive(Component)]
struct AchievementsRoot;

/// Which picture goes with an achievement.
fn look(def: &AchievementDef) -> (Icon, Color) {
    use AchievementKind as K;
    match &def.kind {
        K::Settled | K::SettledAtOnce(_) => (Icon::Fish, GREEN),
        K::GoalDone | K::AllGoals => (Icon::Glory, GOLD),
        K::PowerUsed | K::AllPowersUnlocked => (Icon::Trident, TEAL),
        K::Tier(t) => (Icon::Predator, tier_color(*t)),
        K::StartTier(start, _) | K::StartSpecies(start, _) => {
            branch_look(super::home_branch(*start))
        }
        K::Species(id) if id == "sea_bunny" => (Icon::SeaBunny, PINK),
        K::Species(_) | K::SpeciesEver(_) => (Icon::Codex, BLUE),
        K::Year(_) => (Icon::Winter, BLUE),
        K::Endgame(_) | K::AllEndgames => (Icon::Laurel, GOLD),
        K::WhaleFall => (Icon::WhaleFall, BONE),
        K::SeepWoken => (Icon::Seeps, VIOLET),
        K::ActiveVents(_) => (Icon::Vents, ORANGE),
        K::Comeback => (Icon::Producer, GREEN),
        K::Prophecy => (Icon::Conch, VIOLET),
        K::PranksEver(_) | K::PrankEveryGod => (Icon::Bolt, SUN),
        K::Meddled => (Icon::Hammer, RED),
        K::Offering => (Icon::Glory, GOLD),
    }
}

#[allow(clippy::too_many_arguments)]
fn update_screen(
    mut commands: Commands,
    open: Res<AchievementsOpen>,
    ach: Res<Achievements>,
    data: Res<DataRes>,
    sim: Option<Res<SimRes>>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    root: Query<Entity, With<AchievementsRoot>>,
    mut last: Local<Option<usize>>,
) {
    if !open.0 {
        for e in &root {
            commands.entity(e).despawn();
        }
        *last = None;
        return;
    }
    // Rebuild when something new is earned or the language changes.
    let key = ach.record.unlocked.len()
        + ach.record.species_settled.len() * 1000
        + ach.record.pranks.len() * 1_000_000;
    if *last == Some(key) && !lang.is_changed() && !root.is_empty() {
        return;
    }
    *last = Some(key);
    for e in &root {
        commands.entity(e).despawn();
    }
    let sim = sim.as_ref().map(|s| &s.0);
    let earned = ach
        .defs
        .iter()
        .filter(|d| ach.record.is_unlocked(&d.id))
        .count();
    commands
        .spawn((
            AchievementsRoot,
            BlocksWorld,
            GlobalZIndex(60),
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
                    max_width: px(1180),
                    height: percent(100),
                    max_height: px(860),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                    padding: UiRect::all(px(20)),
                    ..panel_node(18.0)
                },
                BackgroundColor(Color::srgb(0.035, 0.082, 0.145)),
                BorderColor::all(LINE),
            ))
            .with_children(|p| {
                // Header: title, how many earned, close.
                p.spawn(Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Laurel, 24.0, GOLD));
                    h.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|v| {
                        v.spawn(heading(t("ach-title"), 22.0, INK));
                        v.spawn(text(
                            tf(
                                "ach-count",
                                &targs! { "have" => earned as i64, "total" => ach.defs.len() as i64 },
                            ),
                            12.0,
                            QUIET,
                        ));
                    });
                    h.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    });
                    h.spawn(button_base(
                        UiAction::CloseAchievements,
                        ButtonLook::OUTLINE,
                        row_node(36.0),
                    ))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Close, 14.0, INK));
                        b.spawn(text(t("codex-close"), 13.0, INK));
                    });
                });
                p.spawn(bar(
                    earned as f32 / ach.defs.len().max(1) as f32,
                    GOLD,
                    6.0,
                ));
                p.spawn((
                    ScrollArea,
                    Node {
                        flex_grow: 1.0,
                        min_height: px(0),
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        column_gap: px(12),
                        row_gap: px(12),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ))
                .with_children(|grid| {
                    for def in &ach.defs {
                        card(grid, def, &ach, &data.0, sim, &icons);
                    }
                });
            });
        });
}

fn card(
    grid: &mut ChildSpawnerCommands,
    def: &AchievementDef,
    ach: &Achievements,
    data: &sim::GameData,
    sim: Option<&sim::Sim>,
    icons: &Icons,
) {
    let done = ach.record.is_unlocked(&def.id);
    let (icon, color) = look(def);
    let secret = def.hidden && !done;
    grid.spawn((
        Node {
            width: px(270),
            min_height: px(96),
            column_gap: px(12),
            padding: UiRect::all(px(12)),
            ..panel_node(12.0)
        },
        BackgroundColor(if done { alpha(GOLD, 0.08) } else { CARD }),
        BorderColor::all(if done { alpha(GOLD, 0.55) } else { LINE }),
    ))
    .with_children(|c| {
        c.spawn(icons.tile(
            icon,
            44.0,
            if done { color } else { alpha(color, 0.3) },
            10.0,
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            flex_shrink: 1.0,
            row_gap: px(4),
            ..default()
        })
        .with_children(|v| {
            v.spawn(Node {
                column_gap: px(6),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|r| {
                let title = if secret {
                    "???".to_string()
                } else {
                    i18n::achievement_title(def)
                };
                r.spawn(heading(title, 15.0, if done { GOLD_SOFT } else { INK }));
                if done {
                    r.spawn(icons.node(Icon::Check, 14.0, GOLD));
                }
            });
            let body = if secret {
                t("ach-hidden")
            } else {
                i18n::achievement_text(def)
            };
            v.spawn(text(body, 13.0, if done { BODY } else { QUIET }));
            if !done && let Some((have, need)) = ach.record.progress(def, data, sim) {
                v.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    margin: UiRect::top(px(2)),
                    ..default()
                })
                .with_children(|r| {
                    r.spawn(bar(have as f32 / need.max(1) as f32, color, 4.0));
                    r.spawn(text(format!("{have}/{need}"), 11.0, QUIET));
                });
            }
        });
    });
}
