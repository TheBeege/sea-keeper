//! Triton's short, skippable tutorial: a card above the power bar that walks through the
//! first few things to do, and moves on by itself when the player does them.

use super::hud::{BOTTOM, PowerFx};
use super::theme::*;
use super::{HudRoot, UiAction, UiState};
use crate::AppState;
use crate::i18n::{CurrentLang, t, tf};
use crate::settings::Settings;
use crate::sim_plugin::Speed;
use crate::targs;
use crate::view::Selection;
use bevy::prelude::*;
use sim::Branch;

pub const STEPS: usize = 5;

#[derive(Resource, Default)]
pub struct Guide {
    pub step: usize,
    pub active: bool,
}

impl Guide {
    pub fn start(&mut self, active: bool) {
        self.step = 0;
        self.active = active;
    }

    pub fn next(&mut self, settings: &mut Settings) {
        self.step += 1;
        if self.step >= STEPS {
            self.finish(settings);
        }
    }

    pub fn finish(&mut self, settings: &mut Settings) {
        self.active = false;
        if !settings.tutorial_done {
            settings.tutorial_done = true;
            if let Err(e) = settings.save() {
                warn!("could not save settings: {e}");
            }
        }
    }
}

pub struct GuidePlugin;

impl Plugin for GuidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Guide>().add_systems(
            Update,
            (advance, show).chain().run_if(in_state(AppState::Playing)),
        );
    }
}

#[derive(Component)]
struct GuideCard;

/// Move on when the player has done what the step asks.
fn advance(
    mut guide: ResMut<Guide>,
    mut settings: ResMut<Settings>,
    fx: Res<PowerFx>,
    speed: Res<Speed>,
    selection: Res<Selection>,
    ui: Res<UiState>,
) {
    if !guide.active {
        return;
    }
    let met = |step: usize| match step {
        1 => fx.uses > 0,
        2 => speed.multiplier >= 3.0,
        3 => selection.species.is_some() || ui.codex_open,
        _ => false,
    };
    // Doing any of the later steps while the welcome is up moves past it.
    let mut step = guide.step;
    if step == 0 && (1..=3).any(met) {
        step = 1;
    }
    while (1..=3).contains(&step) && met(step) {
        step += 1;
    }
    if step != guide.step {
        guide.step = step - 1;
        guide.next(&mut settings);
    }
}

fn place_key(b: Branch) -> &'static str {
    match b {
        Branch::Vents => "guide-welcome-vents",
        Branch::Seeps => "guide-welcome-seeps",
        Branch::OpenOcean => "guide-welcome-open",
        Branch::Kelp => "guide-welcome-kelp",
        Branch::Reef => "guide-welcome-reef",
        Branch::WhaleFall => "guide-welcome-whalefall",
        Branch::Polar => "guide-welcome-polar",
    }
}

#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    guide: Res<Guide>,
    ui: Res<UiState>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    card: Query<Entity, With<GuideCard>>,
    hud: Query<(), With<HudRoot>>,
    mut last: Local<Option<(bool, usize)>>,
) {
    let key = (guide.active, guide.step);
    let have_card = !card.is_empty();
    // The HUD is rebuilt on language changes; rebuild with it.
    if *last == Some(key) && !lang.is_changed() && (have_card || !guide.active) {
        return;
    }
    if hud.is_empty() {
        return;
    }
    *last = Some(key);
    for e in &card {
        commands.entity(e).despawn();
    }
    if !guide.active {
        return;
    }
    let step = guide.step;
    let (title, body) = match step {
        0 => ("guide-welcome-title", place_key(ui.home)),
        1 => ("guide-power-title", "guide-power"),
        2 => ("guide-speed-title", "guide-speed"),
        3 => ("guide-scout-title", "guide-scout"),
        _ => ("guide-done-title", "guide-done"),
    };
    commands
        .spawn((
            HudRoot,
            GuideCard,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(BOTTOM + 10.0),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                BlocksWorld,
                Node {
                    width: px(500),
                    column_gap: px(14),
                    padding: UiRect::all(px(14)),
                    ..panel_node(16.0)
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(alpha(TEAL, 0.5)),
                BoxShadow::new(Color::BLACK.with_alpha(0.4), px(0), px(8), px(0), px(24)),
            ))
            .with_children(|c| {
                c.spawn(icons.tile(Icon::Conch, 44.0, TEAL, 22.0));
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    row_gap: px(5),
                    ..default()
                })
                .with_children(|v| {
                    v.spawn(label(
                        tf(
                            "guide-step",
                            &targs! { "n" => (step + 1) as i64, "total" => STEPS as i64 },
                        ),
                        TEAL_SOFT,
                    ));
                    v.spawn(heading(t(title), 16.0, INK));
                    v.spawn(text(t(body), 13.0, BODY));
                    v.spawn(Node {
                        column_gap: px(8),
                        margin: UiRect::top(px(6)),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|b| {
                        let next = if step + 1 >= STEPS {
                            t("guide-finish")
                        } else {
                            t("guide-next")
                        };
                        b.spawn(button_base(
                            UiAction::GuideNext,
                            ButtonLook::PRIMARY,
                            row_node(32.0),
                        ))
                        .with_children(|x| {
                            x.spawn(heading(next, 13.0, ON_ACCENT));
                        });
                        if step + 1 < STEPS {
                            b.spawn(button_base(
                                UiAction::GuideSkip,
                                ButtonLook::GHOST,
                                row_node(32.0),
                            ))
                            .with_children(|x| {
                                x.spawn(text(t("guide-skip"), 13.0, QUIET));
                            });
                        }
                    });
                });
            });
        });
}
