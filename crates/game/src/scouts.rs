//! Needs bubbles: over the sea, the species scouting for a home say what they wait on,
//! and offer the power that helps. A tap on the power aims it.

use crate::AppState;
use crate::gods::pinned_root;
use crate::i18n::{self, t, tf};
use crate::sim_plugin::SimRes;
use crate::targs;
use crate::ui::UiAction;
use crate::ui::despawn_all;
use crate::ui::hud::{power_color, power_icon};
use crate::ui::theme::*;
use crate::view::col_center;
use bevy::prelude::*;
use sim::{Sim, Wait, Waiting};

pub struct ScoutsPlugin;

impl Plugin for ScoutsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .add_systems(
                OnExit(AppState::Playing),
                (despawn_all::<Bubble>, |mut s: ResMut<Shown>| *s = default()),
            )
            .add_systems(Update, sync.run_if(in_state(AppState::Playing)));
    }
}

/// Most bubbles on the sea at once.
const MAX: usize = 3;

#[derive(Component)]
struct Bubble;

/// What the bubbles on screen say, so they're only rebuilt when that changes.
#[derive(Resource, Default)]
struct Shown {
    key: Vec<(usize, usize, u8, u8)>,
    checked: f32,
}

/// One bubble: the lead species at a spot, how many others wait there too.
struct Spot {
    lead: Waiting,
    others: usize,
}

fn spots(s: &Sim) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for w in s.waiting() {
        if let Some(sp) = out.iter_mut().find(|sp| sp.lead.col == w.col) {
            sp.others += 1;
        } else if out.len() < MAX {
            out.push(Spot { lead: w, others: 0 });
        }
    }
    out
}

fn key(spots: &[Spot]) -> Vec<(usize, usize, u8, u8)> {
    spots
        .iter()
        .map(|sp| {
            let w = &sp.lead;
            let (kind, pct) = match w.wait {
                Wait::Tending => (0, 0.0),
                Wait::Food(r) => (1, r),
                Wait::Coming => (2, w.progress),
            };
            (
                w.species,
                w.col,
                kind,
                (pct * 10.0) as u8 + sp.others as u8 * 16,
            )
        })
        .collect()
}

fn line(w: &Waiting) -> (String, Color) {
    match w.wait {
        Wait::Tending => (t("scout-untended"), SUN),
        Wait::Food(r) => (
            tf(
                "scout-hungry",
                &targs! { "percent" => (r * 100.0).round() as i64 },
            ),
            if r >= 0.5 { SUN } else { PINK },
        ),
        Wait::Coming => (
            tf(
                "scout-coming",
                &targs! { "percent" => (w.progress * 100.0).round() as i64 },
            ),
            GREEN,
        ),
    }
}

fn sync(
    mut commands: Commands,
    sim: Res<SimRes>,
    time: Res<Time>,
    icons: Res<Icons>,
    mut shown: ResMut<Shown>,
    bubbles: Query<Entity, With<Bubble>>,
) {
    let now = time.elapsed_secs();
    if now - shown.checked < 0.5 {
        return;
    }
    shown.checked = now;
    let s = &sim.0;
    let spots = spots(s);
    let k = key(&spots);
    if k == shown.key {
        return;
    }
    shown.key = k;
    for e in &bubbles {
        commands.entity(e).despawn();
    }
    for sp in spots {
        let w = sp.lead;
        let c = col_center(&s.world, w.col);
        let at = Vec3::new(c.x, 4.0, c.z);
        let mut name = i18n::species_name(&s.data.species[w.species]);
        if sp.others > 0 {
            name = tf(
                "scout-and-more",
                &targs! { "species" => name, "count" => sp.others as i64 },
            );
        }
        let (msg, color) = line(&w);
        let power = (w.wait != Wait::Coming && s.is_unlocked(w.power)).then_some(w.power);
        commands
            .spawn((pinned_root(at, Vec2::new(-70.0, -40.0)), Bubble))
            .with_children(|p| {
                p.spawn((
                    BlocksWorld,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(10), px(6)),
                        row_gap: px(4),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(alpha(color, 0.7)),
                ))
                .with_children(|b| {
                    b.spawn(text(name, 12.0, BODY));
                    b.spawn(text(msg, 12.0, color));
                    if let Some(pw) = power {
                        b.spawn(button_base(
                            UiAction::Power(pw),
                            ButtonLook::OUTLINE,
                            Node {
                                height: px(26),
                                padding: UiRect::horizontal(px(8)),
                                align_items: AlignItems::Center,
                                column_gap: px(6),
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            },
                        ))
                        .with_children(|r| {
                            r.spawn(icons.node(power_icon(pw), 16.0, power_color(pw)));
                            r.spawn(text(
                                tf("scout-use", &targs! { "power" => i18n::power_name(pw) }),
                                12.0,
                                BODY,
                            ));
                        });
                    }
                });
            });
    }
}
