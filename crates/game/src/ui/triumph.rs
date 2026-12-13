//! "Olympus concedes": the screen shown when an endgame is won. The game carries on after.

use super::theme::*;
use super::{HudRoot, UiAction};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::profile::Celebration;
use crate::sim_plugin::SimRes;
use crate::targs;
use bevy::prelude::*;

pub struct TriumphPlugin;

impl Plugin for TriumphPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
struct TriumphRoot;

fn show(
    mut commands: Commands,
    party: Res<Celebration>,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    root: Query<Entity, With<TriumphRoot>>,
) {
    if !party.is_changed() && !lang.is_changed() {
        return;
    }
    for e in &root {
        commands.entity(e).despawn();
    }
    let Some(i) = party.0 else {
        return;
    };
    let Some(e) = sim.0.data.endgames.endgames.get(i) else {
        return;
    };
    let won = sim.0.endgames_won.iter().filter(|w| **w).count();
    let total = sim.0.data.endgames.endgames.len();
    commands
        .spawn((
            HudRoot,
            TriumphRoot,
            BlocksWorld,
            GlobalZIndex(80),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.02, 0.05, 0.72)),
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: px(620),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(14),
                    padding: UiRect::new(px(36), px(36), px(32), px(28)),
                    ..panel_node(20.0)
                },
                BackgroundColor(Color::srgb(0.035, 0.082, 0.145)),
                BorderColor::all(alpha(GOLD, 0.7)),
            ))
            .with_children(|p| {
                p.spawn(icons.node(Icon::Laurel, 64.0, GOLD));
                p.spawn(heading(t("triumph-kicker"), 15.0, GOLD_SOFT));
                p.spawn(heading(i18n::endgame_title(e), 40.0, INK));
                p.spawn((
                    text(i18n::endgame_done(e), 16.0, BODY),
                    TextLayout::justify(Justify::Center),
                ));
                p.spawn(text(
                    tf(
                        "triumph-reward",
                        &targs! { "reward" => e.reward.round() as i64 },
                    ),
                    15.0,
                    GOLD,
                ));
                p.spawn((
                    text(
                        tf(
                            "triumph-laurels",
                            &targs! { "count" => won as i64, "total" => total as i64 },
                        ),
                        13.0,
                        QUIET,
                    ),
                    TextLayout::justify(Justify::Center),
                ));
                p.spawn(button_base(
                    UiAction::CloseTriumph,
                    ButtonLook {
                        normal: alpha(GOLD, 0.16),
                        border: alpha(GOLD, 0.7),
                        ..ButtonLook::OUTLINE
                    },
                    Node {
                        margin: UiRect::top(px(8)),
                        ..row_node(46.0)
                    },
                ))
                .with_children(|b| {
                    b.spawn(heading(t("triumph-continue"), 16.0, INK));
                });
            });
        });
}
