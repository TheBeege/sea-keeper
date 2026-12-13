//! The key moment card: the game has paused on a big first (see `crate::moments`), and this
//! says what happened, with a button to carry on and one to the moment settings.

use super::theme::*;
use super::{HudRoot, UiAction};
use crate::AppState;
use crate::i18n::{CurrentLang, t, tf};
use crate::moments::{ActiveMoment, MomentKind};
use crate::settings::{SettingsScreen, Tab};
use crate::sim_plugin::{SimRes, Speed};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

pub struct MomentCardPlugin;

impl Plugin for MomentCardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show.run_if(in_state(AppState::Playing)))
            .add_observer(on_activate);
    }
}

#[derive(Component)]
struct MomentRoot;

fn look(kind: MomentKind, tier: Option<u8>) -> (Icon, Color) {
    match kind {
        MomentKind::NewTier | MomentKind::EverySpecies => {
            (Icon::Fish, tier.map(tier_color).unwrap_or(TEAL))
        }
        MomentKind::TierSettled => (Icon::Check, tier.map(tier_color).unwrap_or(GREEN)),
        MomentKind::FirstWhale => (Icon::Fish, BLUE),
        MomentKind::Apex => (Icon::Trident, GOLD),
        MomentKind::WhaleFall => (Icon::WhaleFall, BONE),
        MomentKind::Challenge => (Icon::Laurel, GOLD),
        MomentKind::Power => (Icon::Conch, GOLD),
    }
}

fn show(
    mut commands: Commands,
    active: Res<ActiveMoment>,
    sim: Res<SimRes>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    root: Query<Entity, With<MomentRoot>>,
) {
    if !active.is_changed() && !lang.is_changed() {
        return;
    }
    for e in &root {
        commands.entity(e).despawn();
    }
    let Some((m, line)) = &active.0 else {
        return;
    };
    let (icon, color) = look(m.kind, m.tier);
    let headline = tf(
        m.kind.headline_id(),
        &targs! { "tier" => m.tier.unwrap_or(0) as i64 },
    );
    let species = m.species.and_then(|s| sim.0.data.species.get(s));
    commands
        .spawn((
            HudRoot,
            MomentRoot,
            GlobalZIndex(36),
            Node {
                position_type: PositionType::Absolute,
                top: px(super::hud::TOP + 72.0),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|slot| {
            slot.spawn((
                BlocksWorld,
                Node {
                    width: px(560),
                    column_gap: px(16),
                    padding: UiRect::new(px(20), px(20), px(16), px(16)),
                    ..panel_node(18.0)
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(alpha(color, 0.75)),
            ))
            .with_children(|card| {
                card.spawn((
                    Node {
                        width: px(56),
                        height: px(56),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(999)),
                        ..default()
                    },
                    BackgroundColor(alpha(color, 0.16)),
                ))
                .with_children(|i| {
                    i.spawn(icons.node(icon, 32.0, color));
                });
                card.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    row_gap: px(6),
                    ..default()
                })
                .with_children(|c| {
                    c.spawn(Node {
                        column_gap: px(8),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn(label(t("moment-badge"), GOLD_SOFT));
                        if let Some(tier) = m.tier.filter(|t| *t >= 1) {
                            r.spawn(chip(
                                tf("moment-tier", &targs! { "tier" => tier as i64 }),
                                tier_color(tier),
                                true,
                            ));
                        }
                    });
                    c.spawn(heading(headline, 22.0, INK));
                    if !line.title.is_empty() {
                        c.spawn(heading(line.title.clone(), 15.0, color));
                    }
                    c.spawn(text(line.text.clone(), 13.0, BODY));
                    if let Some(sp) = species
                        && !sp.fact.is_empty()
                    {
                        c.spawn(text(crate::i18n::species_fact(sp), 12.0, QUIET));
                    }
                    c.spawn(Node {
                        column_gap: px(10),
                        margin: UiRect::top(px(8)),
                        ..default()
                    })
                    .with_children(|b| {
                        b.spawn(button_base(
                            UiAction::CarryOn,
                            ButtonLook::PRIMARY,
                            row_node(36.0),
                        ))
                        .with_children(|b| {
                            b.spawn(icons.node(Icon::Play, 14.0, ON_ACCENT));
                            b.spawn(heading(t("moment-carry-on"), 14.0, ON_ACCENT));
                        });
                        b.spawn(button_base(
                            UiAction::MomentSettings,
                            ButtonLook::OUTLINE,
                            row_node(36.0),
                        ))
                        .with_children(|b| {
                            b.spawn(icons.node(Icon::Gear, 14.0, TEAL_SOFT));
                            b.spawn(text(t("moment-settings"), 13.0, TEAL_SOFT));
                        });
                    });
                });
            });
        });
}

fn on_activate(
    ev: On<Activate>,
    actions: Query<&UiAction>,
    mut speed: ResMut<Speed>,
    mut screen: ResMut<SettingsScreen>,
) {
    match actions.get(ev.entity) {
        Ok(UiAction::CarryOn) => {
            let last = speed.last;
            speed.set(last);
        }
        Ok(UiAction::MomentSettings) => {
            screen.open = true;
            screen.tab = Tab::Moments;
        }
        _ => {}
    }
}
