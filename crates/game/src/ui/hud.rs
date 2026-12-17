//! The heads-up display: status chips and controls along the top, the power bar, the aiming
//! tooltip, the map-layer menu and legend, toasts, and the effects of a power on the sea.

use super::theme::*;
use super::{BlocksWorld, HudRoot, Targeting, UiAction, UiHover, UiState, despawn_all, fly_to};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::settings::{Action, Settings, SettingsScreen};
use crate::sim_plugin::{Feed, FeedLine, LogKind, SimRes, Speed};
use crate::targs;
use crate::view::{DepthSlice, Overlay, Pointer, Selection, col_center, depth_to_y};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use sim::{Power, Season, SpeciesState};

/// Layout, logical pixels.
pub const TOP: f32 = 76.0;
pub const SIDE: f32 = 16.0;
pub const LEFT_W: f32 = 340.0;
pub const DRAWER_W: f32 = 420.0;
/// Space kept clear at the bottom for the power bar.
pub const BOTTOM: f32 = 104.0;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerFx>()
            .init_resource::<Toasts>()
            .init_resource::<ShownBarLook>()
            .init_resource::<BarSeen>()
            .init_resource::<PowerTipShown>()
            .add_systems(OnEnter(AppState::Playing), reset_bar_seen)
            .add_systems(OnEnter(AppState::Playing), (spawn_hud, glide_home))
            .add_systems(
                Update,
                spawn_hud
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_changed::<CurrentLang>),
            )
            .add_systems(OnExit(AppState::Playing), despawn_all::<HudRoot>)
            .add_systems(
                Update,
                (
                    update_status,
                    update_powers,
                    choose_bar_look,
                    power_tooltip,
                    power_plate.after(power_tooltip),
                    place_bar,
                    aim_tooltip.after(place_bar),
                    layers_menu,
                    legend,
                    toasts,
                    draw_power_fx,
                    fit_top_bar,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

// ---------------------------------------------------------------------------------------
// Power effects
// ---------------------------------------------------------------------------------------

/// Recent power uses: a ring on the sea and a "-40" by the Glory counter.
#[derive(Resource, Default)]
pub struct PowerFx {
    rings: Vec<(Power, usize, f32)>,
    spent: Option<(f64, f32)>,
    clock: f32,
    /// Powers used this game (the tutorial watches it; reset when a game starts).
    pub uses: u32,
}

impl PowerFx {
    pub fn fire(&mut self, power: Power, col: usize, cost: f64) {
        self.rings.push((power, col, self.clock));
        self.spent = Some((cost, self.clock));
        self.uses += 1;
    }
}

pub fn power_color(p: Power) -> Color {
    match p {
        Power::EarthShake => ORANGE,
        Power::StirCurrents => BLUE,
        Power::SeedWaters => GREEN,
        Power::RaiseSeabed => VIOLET,
        Power::HalcyonDays => TEAL,
        Power::SpringTide => BLUE,
        Power::SerpentineVent => ORANGE,
        Power::ShrugShelf => SAND,
        Power::AeolusWinds => TEAL,
        Power::TritonsConch => PINK,
        Power::Proteus => GOLD,
    }
}

pub fn power_icon(p: Power) -> Icon {
    match p {
        Power::EarthShake => Icon::EarthShake,
        Power::StirCurrents => Icon::Stir,
        Power::SeedWaters => Icon::Seed,
        Power::RaiseSeabed => Icon::Raise,
        Power::HalcyonDays => Icon::Halcyon,
        Power::SpringTide => Icon::Spring,
        Power::SerpentineVent => Icon::Vents,
        Power::ShrugShelf => Icon::Shelf,
        Power::AeolusWinds => Icon::Aeolus,
        Power::TritonsConch => Icon::Conch,
        Power::Proteus => Icon::Trident,
    }
}

pub fn power_name(p: Power) -> String {
    i18n::power_name(p)
}

fn power_help(p: Power) -> String {
    t(match p {
        Power::EarthShake => "power-help-earth-shake",
        Power::StirCurrents => "power-help-stir-currents",
        Power::SeedWaters => "power-help-seed-waters",
        Power::RaiseSeabed => "power-help-raise-seabed",
        Power::HalcyonDays => "power-help-halcyon-days",
        Power::SpringTide => "power-help-spring-tide",
        Power::SerpentineVent => "power-help-serpentine-vent",
        Power::ShrugShelf => "power-help-shrug-shelf",
        Power::AeolusWinds => "power-help-aeolus-winds",
        Power::TritonsConch => "power-help-tritons-conch",
        Power::Proteus => "power-help-proteus",
    })
}

fn power_look_for(p: Power) -> String {
    t(match p {
        Power::EarthShake => "aim-look-earth-shake",
        Power::StirCurrents => "aim-look-stir-currents",
        Power::SeedWaters => "aim-look-seed-waters",
        Power::RaiseSeabed => "aim-look-raise-seabed",
        Power::HalcyonDays => "aim-look-halcyon-days",
        Power::SpringTide => "aim-look-spring-tide",
        Power::SerpentineVent => "aim-look-serpentine-vent",
        Power::ShrugShelf => "aim-look-shrug-shelf",
        Power::AeolusWinds => "aim-look-aeolus-winds",
        Power::TritonsConch => "aim-look-tritons-conch",
        Power::Proteus => "aim-look-proteus",
    })
}

fn draw_power_fx(time: Res<Time>, mut fx: ResMut<PowerFx>, sim: Res<SimRes>, mut gizmos: Gizmos) {
    fx.clock += time.delta_secs();
    let now = fx.clock;
    fx.rings.retain(|r| now - r.2 < 1.8);
    let w = &sim.0.world;
    for &(power, col, t0) in &fx.rings {
        let age = (now - t0) / 1.8;
        let c = col_center(w, col);
        let y = depth_to_y(w.columns[col].depth) + 1.0;
        // Reduced motion: the ring shows where the power landed but doesn't spread.
        let spread = if crate::access::reduce_motion() {
            0.6
        } else {
            age
        };
        let radius = 4.0 + spread * (10.0 + 14.0 * sim.0.power_def(power).radius as f32);
        let color = power_color(power).with_alpha((1.0 - age).powf(1.5));
        for k in 0..3 {
            gizmos.circle(
                Isometry3d::new(
                    Vec3::new(c.x, y + k as f32 * 0.6, c.z),
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                radius * (1.0 - k as f32 * 0.18),
                color,
            );
        }
    }
}

/// Fly to the starting place when a game begins, and show its zone in the drawer.
fn glide_home(
    sim: Res<SimRes>,
    mut fx: ResMut<PowerFx>,
    mut cam: ResMut<crate::camera::OrbitCam>,
    mut selection: ResMut<Selection>,
) {
    fx.uses = 0;
    let col = crate::camera::start_col(&sim.0);
    fly_to(&mut cam, &sim.0, col);
    selection.col = Some(col);
    selection.species = None;
}

// ---------------------------------------------------------------------------------------
// Building the HUD
// ---------------------------------------------------------------------------------------

#[derive(Component)]
struct GloryText;
#[derive(Component)]
struct GloryIncome;
#[derive(Component)]
struct GlorySpent;
#[derive(Component)]
struct SeasonText;
#[derive(Component)]
struct SeasonIcon;
#[derive(Component)]
struct SeasonFill;
#[derive(Component)]
struct SettledText;
#[derive(Component)]
struct SettledSub;
#[derive(Component)]
struct PauseIcon;
#[derive(Component)]
struct CutawayText;
#[derive(Component)]
struct PowerCost(Power);
#[derive(Component)]
struct PowerTile(Power);
/// On a tile, the cost is just the number ("15"); recharging shows an hourglass and seasons.
#[derive(Component)]
struct PowerCostShort;
/// A tile's hourglass, shown while its power recharges.
#[derive(Component)]
struct PowerWait(Power);
/// The three looks of the power bar, roomiest first.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum BarLook {
    /// Wide cards with name and cost, while they fit on one row (the early game).
    Cards,
    /// Tiles with the name under the icon, on wide screens.
    Named,
    /// Icon tiles; the name plate names them.
    Icons,
}

impl BarLook {
    const ALL: [BarLook; 3] = [BarLook::Cards, BarLook::Named, BarLook::Icons];
    fn gap(self) -> f32 {
        if self == BarLook::Cards { 10.0 } else { 6.0 }
    }
    fn pad(self) -> f32 {
        if self == BarLook::Cards { 10.0 } else { 7.0 }
    }
}

/// Space between the bottom of the screen and the name plate: the tile row and a gap.
const PLATE_GAP: f32 = TILE_H + 2.0 * 7.0 + 2.0 + 8.0;
const TILE_H: f32 = 66.0;

#[derive(Component)]
struct PowerPlate;
#[derive(Component)]
struct PlateIcon;
#[derive(Component)]
struct PlateName;
#[derive(Component)]
struct PlateStatus;
#[derive(Component)]
struct PlateKey;
#[derive(Component)]
struct AimTip;
/// Touch: the confirm and cancel buttons beside a placed power.
#[derive(Component)]
struct PlaceBar;
#[derive(Component)]
struct PlaceCost;
/// The tooltip over a power button after the cursor rests on it.
#[derive(Component)]
struct PowerTip;
#[derive(Component)]
struct LayersMenu;
#[derive(Component)]
struct Legend;
#[derive(Component)]
struct ToastSlot;
/// The top bar itself: its parts fit in its width, or `fit_top_bar` drops some (see `Fold`).
#[derive(Component)]
struct TopBar;
/// The stretchy gap between the status chips and the controls (not counted as content).
#[derive(Component)]
struct TopGap;
/// The time chip's line of text: one row ("Spring, year 3 · New moon"), or the moon under the
/// season once the bar is folded far enough.
#[derive(Component)]
struct SeasonLine;
#[derive(Component)]
struct MoonText;
/// The single speed button that cycles 1x, 3x, 10x, 30x once the bar has no room for all four.
#[derive(Component)]
struct SpeedCycleText;

/// How far the top bar has folded to fit the screen. Each step drops or tightens one more
/// part, in this order, until everything fits; buttons that go are also in the game menu.
#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Fold {
    /// Tool button labels (Layers, Cutaway, Codex): their icons stay.
    Labels = 1,
    /// The second line of the species chip.
    SubLine,
    /// The time chip puts the moon under the season instead of beside it.
    Season,
    /// The whole species chip (its numbers are also in the drawer's species tab).
    Chip,
    /// The stats button (the game menu has it).
    Stats,
    /// The photo mode and hide-HUD buttons (the game menu has both).
    Extras,
    /// The four speed buttons become one that cycles.
    Speeds,
}

impl Fold {
    const LAST: u8 = Fold::Speeds as u8;
}

/// A part of the top bar that `fit_top_bar` hides from this fold on (or, with `shows`, only
/// shows from it on).
#[derive(Component, Clone, Copy)]
struct Folds {
    at: Fold,
    shows: bool,
}

fn folds(at: Fold) -> Folds {
    Folds { at, shows: false }
}

fn status_chip(
    r: &mut ChildSpawnerCommands,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    r.spawn((
        BlocksWorld,
        Node {
            height: px(52),
            padding: UiRect::horizontal(px(14)),
            column_gap: px(10),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(build)
    .id()
}

fn group(r: &mut ChildSpawnerCommands, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    r.spawn((
        BlocksWorld,
        Node {
            height: px(52),
            padding: UiRect::horizontal(px(6)),
            column_gap: px(4),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(build);
}

fn tool_button(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: impl Component,
    icon: Icon,
    label_text: Option<String>,
) -> Entity {
    let mut node = row_node(40.0);
    if label_text.is_none() {
        node.width = px(40);
        node.padding = UiRect::ZERO;
    }
    r.spawn(super::theme::button_base(action, ButtonLook::GHOST, node))
        .with_children(|b| {
            b.spawn(icons.node(icon, 18.0, INK));
            if let Some(l) = label_text {
                b.spawn((folds(Fold::Labels), text(l, 14.0, INK)));
            }
        })
        .id()
}

fn spawn_hud(
    mut commands: Commands,
    old: Query<Entity, With<HudRoot>>,
    icons: Res<Icons>,
    settings: Res<Settings>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    // Top bar.
    commands
        .spawn((
            HudRoot,
            TopBar,
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                left: px(SIDE),
                right: px(SIDE),
                height: px(52),
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|r| {
            status_chip(r, |c| {
                c.spawn((BlocksWorld, icons.node(Icon::Glory, 22.0, GOLD)));
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|v| {
                    v.spawn((GloryText, heading("", 19.0, GOLD_SOFT)));
                    v.spawn((GloryIncome, text("", 11.0, QUIET)));
                });
                c.spawn((
                    GlorySpent,
                    Node {
                        padding: UiRect::axes(px(8), px(2)),
                        border_radius: BorderRadius::all(px(999)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(alpha(RED, 0.18)),
                    children![heading("", 13.0, Color::srgb(1.0, 0.7, 0.74))],
                ));
            });
            status_chip(r, |c| {
                c.spawn((SeasonIcon, icons.node(Icon::Spring, 22.0, SUN)));
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..default()
                })
                .with_children(|v| {
                    // Every season sits in one grid cell, hidden, and every moon phase in
                    // another, so each cell is as wide as its longest text in this language
                    // and the chip never changes size as the seasons turn. The HUD respawns on
                    // a language change.
                    let cell = || Node {
                        grid_row: GridPlacement::start(1),
                        grid_column: GridPlacement::start(1),
                        ..default()
                    };
                    v.spawn((
                        SeasonLine,
                        Node {
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|l| {
                        l.spawn(Node {
                            display: Display::Grid,
                            ..default()
                        })
                        .with_children(|g| {
                            g.spawn((SeasonText, heading("", 14.0, INK), cell()));
                            for line in season_sizes() {
                                g.spawn((heading(line, 14.0, INK), cell(), Visibility::Hidden));
                            }
                        });
                        l.spawn((folds(Fold::Season), heading(" · ", 14.0, INK)));
                        l.spawn(Node {
                            display: Display::Grid,
                            ..default()
                        })
                        .with_children(|g| {
                            g.spawn((MoonText, heading("", 14.0, INK), cell()));
                            for line in moon_sizes() {
                                g.spawn((heading(line, 14.0, INK), cell(), Visibility::Hidden));
                            }
                        });
                    });
                    v.spawn((
                        Node {
                            width: px(150),
                            height: px(4),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(alpha(LINE_STRONG, 0.35)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            SeasonFill,
                            Node {
                                width: percent(0),
                                height: percent(100),
                                border_radius: BorderRadius::all(px(2)),
                                ..default()
                            },
                            BackgroundColor(SUN),
                        ));
                    });
                });
            });
            let species_chip = status_chip(r, |c| {
                c.spawn(icons.node(Icon::Fish, 22.0, GREEN));
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|v| {
                    v.spawn((SettledText, heading("", 14.0, INK)));
                    v.spawn((SettledSub, folds(Fold::SubLine), text("", 11.0, QUIET)));
                });
            });
            r.commands().entity(species_chip).insert(folds(Fold::Chip));
            // Olympus: one portrait per god with its grudge meter, filled once a game exists.
            group(r, |g| {
                g.spawn((
                    crate::gods::OlympusChip,
                    BlocksWorld,
                    Node {
                        column_gap: px(1),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ));
            });
            r.spawn((
                TopGap,
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            group(r, |g| {
                g.spawn(button_base(
                    UiAction::Pause,
                    ButtonLook::GHOST,
                    Node {
                        width: px(40),
                        ..row_node(40.0)
                    },
                ))
                .with_children(|b| {
                    b.spawn((PauseIcon, icons.node(Icon::Pause, 16.0, INK)));
                });
                for m in SPEEDS {
                    g.spawn((
                        folds(Fold::Speeds),
                        button_base(
                            UiAction::Speed(m),
                            ButtonLook::SEGMENT,
                            Node {
                                min_width: px(44),
                                padding: UiRect::horizontal(px(8)),
                                ..row_node(40.0)
                            },
                        ),
                    ))
                    .with_children(|b| {
                        b.spawn(heading(
                            tf("speed-mult", &targs! { "mult" => m as f64 }),
                            14.0,
                            INK,
                        ));
                    });
                }
                g.spawn((
                    Folds {
                        at: Fold::Speeds,
                        shows: true,
                    },
                    button_base(
                        UiAction::SpeedCycle,
                        ButtonLook::SEGMENT,
                        Node {
                            min_width: px(44),
                            padding: UiRect::horizontal(px(8)),
                            ..row_node(40.0)
                        },
                    ),
                ))
                .with_children(|b| {
                    b.spawn((SpeedCycleText, heading("", 14.0, INK)));
                });
            });
            group(r, |g| {
                tool_button(
                    g,
                    &icons,
                    UiAction::LayersMenu,
                    Icon::Layers,
                    Some(t("btn-layers")),
                );
                g.spawn(button_base(
                    UiAction::Cutaway,
                    ButtonLook::GHOST,
                    row_node(40.0),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Cutaway, 18.0, INK));
                    b.spawn((
                        CutawayText,
                        folds(Fold::Labels),
                        text(t("btn-cutaway"), 14.0, INK),
                    ));
                });
                tool_button(
                    g,
                    &icons,
                    UiAction::OpenCodex,
                    Icon::Codex,
                    Some(t("hud-codex")),
                );
                let hide = tool_button(g, &icons, UiAction::HideHud, Icon::EyeOff, None);
                let photo = tool_button(
                    g,
                    &icons,
                    crate::photo::PhotoAction::Enter,
                    Icon::Camera,
                    None,
                );
                let stats = tool_button(
                    g,
                    &icons,
                    super::stats::StatsAction::Open,
                    Icon::Chart,
                    None,
                );
                g.commands().entity(hide).insert(folds(Fold::Extras));
                g.commands().entity(photo).insert(folds(Fold::Extras));
                g.commands().entity(stats).insert(folds(Fold::Stats));
                tool_button(
                    g,
                    &icons,
                    super::game_menu::GameMenuAction::Open,
                    Icon::Menu,
                    None,
                );
            });
        });
    // The chips and groups block the world (`status_chip` and `group` mark them); the gaps
    // between them don't.
    // Power bar, centred at the bottom. It comes in three looks, all laid out but only one
    // shown: full cards, named tiles and icon tiles. `choose_bar_look` shows the roomiest
    // one that fits on one row (locked powers stay hidden, see `update_powers`).
    // Each look's root is a full-width row that stays visible (hide.rs owns it), stacked on
    // the others: it must let clicks through, or the last one swallows every press meant for
    // the bar that's shown (only the hidden rows skip picking, not their visible roots).
    for look in BarLook::ALL {
        commands
            .spawn((
                HudRoot,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(SIDE),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    look,
                    BlocksWorld,
                    // `choose_bar_look` shows one. (The rows' roots belong to `hide.rs`.)
                    if look == BarLook::Cards {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                    Node {
                        flex_shrink: 0.0,
                        column_gap: px(look.gap()),
                        padding: UiRect::all(px(look.pad())),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(16)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(LINE),
                ))
                .with_children(|bar| {
                    for p in Power::ALL {
                        match look {
                            BarLook::Cards => power_card(bar, p, &icons, &settings),
                            BarLook::Named => power_tile(bar, p, &icons, &settings, true),
                            BarLook::Icons => power_tile(bar, p, &icons, &settings, false),
                        }
                    }
                });
            });
    }
    // The name plate above the tiles: the power under the cursor, else the one being aimed.
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(SIDE + PLATE_GAP),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                PowerPlate,
                GlobalZIndex(32),
                Pickable::IGNORE,
                Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(14), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(12)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(alpha(GOLD, 0.5)),
            ))
            .with_children(|pl| {
                pl.spawn((PlateIcon, icons.node(Icon::Trident, 18.0, GOLD)));
                pl.spawn((PlateName, text("", 14.0, INK)));
                pl.spawn((PlateStatus, text("", 12.0, GOLD_SOFT)));
                pl.spawn((
                    Node {
                        padding: UiRect::axes(px(4), px(0)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BorderColor::all(LINE_STRONG),
                    children![(PlateKey, text("", 10.0, QUIET))],
                ));
            });
        });
    // A power's tooltip, placed over its button by `power_tooltip`.
    commands.spawn((
        HudRoot,
        PowerTip,
        GlobalZIndex(41),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            width: px(POWER_TIP_W),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL_SOLID),
        BorderColor::all(alpha(GOLD, 0.5)),
    ));
    // Aim / hover tooltip, layers menu, legend and toast slots (filled by their systems).
    commands.spawn((
        HudRoot,
        AimTip,
        GlobalZIndex(40),
        Node {
            position_type: PositionType::Absolute,
            width: px(310),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL_SOLID),
        BorderColor::all(alpha(GOLD, 0.5)),
    ));
    // Touch: confirm or cancel a placed power, beside it on the sea.
    commands
        .spawn((
            HudRoot,
            PlaceBar,
            BlocksWorld,
            GlobalZIndex(41),
            Node {
                position_type: PositionType::Absolute,
                width: px(PLACE_BAR_W),
                height: px(PLACE_BAR_H),
                column_gap: px(8),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|bar| {
            bar.spawn(button_base(
                UiAction::CastPlaced,
                ButtonLook::PRIMARY,
                Node {
                    flex_grow: 1.0,
                    height: px(PLACE_BAR_H),
                    padding: UiRect::horizontal(px(12)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(6),
                    border_radius: BorderRadius::all(px(PLACE_BAR_H / 2.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Check, 24.0, PANEL_SOLID));
                b.spawn((PlaceCost, heading("", 16.0, PANEL_SOLID)));
                b.spawn(icons.node(Icon::Glory, 16.0, PANEL_SOLID));
            });
            bar.spawn(button_base(
                UiAction::CancelPlaced,
                ButtonLook::CARD,
                Node {
                    width: px(PLACE_BAR_H),
                    height: px(PLACE_BAR_H),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(PLACE_BAR_H / 2.0)),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Close, 20.0, INK));
            });
        });
    commands.spawn((
        HudRoot,
        LayersMenu,
        BlocksWorld,
        GlobalZIndex(30),
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP - 4.0),
            right: px(SIDE + 150.0),
            width: px(230),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            padding: UiRect::all(px(8)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL_SOLID),
        BorderColor::all(LINE),
    ));
    commands.spawn((
        HudRoot,
        Legend,
        BlocksWorld,
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP),
            right: px(SIDE + DRAWER_W + 12.0),
            width: px(250),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ));
    commands.spawn((
        HudRoot,
        ToastSlot,
        GlobalZIndex(35),
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP + 8.0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        // Full width: without this it blocks the panels under it while a toast shows.
        Pickable::IGNORE,
    ));
}

fn power_card(bar: &mut ChildSpawnerCommands, p: Power, icons: &Icons, settings: &Settings) {
    let look = ButtonLook {
        active: alpha(GOLD, 0.14),
        border_active: GOLD,
        ..ButtonLook::CARD
    };
    bar.spawn(button_base(
        UiAction::Power(p),
        look,
        Node {
            width: px(212),
            height: px(66),
            padding: UiRect {
                left: px(10),
                right: px(22),
                top: px(0),
                bottom: px(0),
            },
            column_gap: px(10),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
    ))
    .with_children(|b| {
        b.spawn((
            PowerTile(p),
            Node {
                width: px(44),
                height: px(44),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(22)),
                ..default()
            },
            BackgroundColor(alpha(power_color(p), 0.18)),
            BorderColor::all(Color::NONE),
            children![icons.node(power_icon(p), 22.0, power_color(p))],
        ));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|v| {
            v.spawn(heading(power_name(p), 13.0, INK));
            v.spawn((PowerCost(p), text("", 12.0, GOLD_SOFT)));
        });
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(5),
                right: px(7),
                padding: UiRect::axes(px(4), px(0)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BorderColor::all(LINE_STRONG),
            children![text(
                settings.bindings.label(Action::power(p.index())),
                10.0,
                QUIET
            )],
        ));
    });
}

/// A square power tile: the icon in its circle, the name under it when `named`, the cost
/// (or recharge) and the key in the corner.
fn power_tile(
    bar: &mut ChildSpawnerCommands,
    p: Power,
    icons: &Icons,
    settings: &Settings,
    named: bool,
) {
    let look = ButtonLook {
        active: alpha(GOLD, 0.14),
        border_active: GOLD,
        ..ButtonLook::CARD
    };
    let circle = if named { 30.0 } else { 38.0 };
    bar.spawn(button_base(
        UiAction::Power(p),
        look,
        Node {
            min_width: px(62),
            height: px(TILE_H),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(if named { 10.0 } else { 4.0 }), px(4)),
            row_gap: px(if named { 2.0 } else { 4.0 }),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
    ))
    .with_children(|b| {
        b.spawn((
            PowerTile(p),
            Node {
                width: px(circle),
                height: px(circle),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(circle / 2.0)),
                ..default()
            },
            BackgroundColor(alpha(power_color(p), 0.18)),
            BorderColor::all(Color::NONE),
            children![icons.node(
                power_icon(p),
                if named { 16.0 } else { 20.0 },
                power_color(p)
            )],
        ));
        if named {
            b.spawn((
                text(power_name(p), 11.0, INK),
                TextLayout {
                    justify: Justify::Center,
                    linebreak: LineBreak::NoWrap,
                },
            ));
        }
        b.spawn(Node {
            column_gap: px(3),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|c| {
            c.spawn((PowerWait(p), icons.node(Icon::Wait, 10.0, QUIET)));
            c.spawn((PowerCost(p), PowerCostShort, text("", 11.0, GOLD_SOFT)));
        });
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(3),
                right: px(4),
                padding: UiRect::axes(px(3), px(0)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BorderColor::all(LINE_STRONG),
            children![text(
                settings.bindings.label(Action::power(p.index())),
                9.0,
                QUIET
            )],
        ));
    });
}

// ---------------------------------------------------------------------------------------
// Keeping it current
// ---------------------------------------------------------------------------------------

/// The speeds the top bar offers, and the cycle button steps through.
pub const SPEEDS: [f32; 4] = [1.0, 3.0, 10.0, 30.0];

/// The top bar's season, such as "Spring, year 3".
fn season_text(season: Season, year: u32) -> String {
    tf(
        "top-season",
        &targs! { "season" => i18n::season(season), "year" => year as i64 },
    )
}

/// The top bar's moon, such as "Waning moon".
fn moon_text(moon: sim::MoonPhase) -> String {
    t(match moon {
        sim::MoonPhase::New => "moon-new",
        sim::MoonPhase::Waxing => "moon-waxing",
        sim::MoonPhase::Full => "moon-full",
        sim::MoonPhase::Waning => "moon-waning",
    })
}

/// The year the season text is sized for. Later years still show, and widen the chip.
const SEASON_SIZE_YEAR: u32 = 999;

/// Every season text the top bar can show (at a three-digit year), to size its cell.
fn season_sizes() -> Vec<String> {
    [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ]
    .into_iter()
    .map(|s| season_text(s, SEASON_SIZE_YEAR))
    .collect()
}

/// Every moon text, to size its cell.
fn moon_sizes() -> Vec<String> {
    use sim::MoonPhase::*;
    [New, Waxing, Full, Waning]
        .into_iter()
        .map(moon_text)
        .collect()
}

fn set_text(t: &mut Text, s: String) {
    if t.0 != s {
        t.0 = s;
    }
}

/// Glory a season from settled species, as last paid.
pub fn glory_income(s: &sim::Sim) -> f64 {
    let wc = &s.data.world;
    let mut count = 0.0;
    let mut g = wc.glory_tithe;
    for r in &s.rules {
        if r.state == SpeciesState::Established {
            g += r.last_glory;
            count += 1.0;
        }
    }
    g + wc.glory_per_species * count
}

pub fn season_icon(s: Season) -> Icon {
    match s {
        Season::Spring => Icon::Spring,
        Season::Summer => Icon::Summer,
        Season::Autumn => Icon::Autumn,
        Season::Winter => Icon::Winter,
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_status(
    sim: Res<SimRes>,
    speed: Res<Speed>,
    slice: Res<DepthSlice>,
    fx: Res<PowerFx>,
    icons: Res<Icons>,
    mut texts: ParamSet<(
        Query<&mut Text, With<GloryText>>,
        Query<&mut Text, With<GloryIncome>>,
        Query<&mut Text, With<SeasonText>>,
        Query<&mut Text, With<SettledText>>,
        Query<&mut Text, With<SettledSub>>,
        Query<&mut Text, With<CutawayText>>,
        Query<&mut Text, With<MoonText>>,
        Query<&mut Text, With<SpeedCycleText>>,
    )>,
    mut spent: Query<(&mut Node, &Children), (With<GlorySpent>, Without<SeasonFill>)>,
    mut spent_text: Query<
        &mut Text,
        (
            Without<GloryText>,
            Without<GloryIncome>,
            Without<SeasonText>,
            Without<SettledText>,
            Without<SettledSub>,
            Without<CutawayText>,
            Without<MoonText>,
            Without<SpeedCycleText>,
        ),
    >,
    mut fill: Query<&mut Node, (With<SeasonFill>, Without<GlorySpent>)>,
    mut images: Query<(&mut ImageNode, Has<SeasonIcon>, Has<PauseIcon>)>,
) {
    let s = &sim.0;
    for mut t in texts.p0().iter_mut() {
        set_text(
            &mut t,
            tf("top-glory", &targs! { "glory" => s.glory.floor() as i64 }),
        );
    }
    for mut t in texts.p1().iter_mut() {
        set_text(
            &mut t,
            tf(
                "top-glory-income",
                &targs! { "income" => glory_income(s).round() as i64 },
            ),
        );
    }
    for mut t in texts.p2().iter_mut() {
        set_text(&mut t, season_text(s.season(), s.year()));
    }
    for mut t in texts.p6().iter_mut() {
        set_text(&mut t, moon_text(s.moon_phase()));
    }
    // The cycle button shows the speed it runs at (or would run at, unpaused).
    let shown = if speed.multiplier > 0.0 {
        speed.multiplier
    } else {
        speed.last
    };
    for mut t in texts.p7().iter_mut() {
        set_text(&mut t, tf("speed-mult", &targs! { "mult" => shown as f64 }));
    }
    let count = |f: fn(&SpeciesState) -> bool| s.rules.iter().filter(|r| f(&r.state)).count();
    let settled = count(|st| *st == SpeciesState::Established);
    let arriving = count(|st| matches!(st, SpeciesState::Establishing { .. }));
    let could = count(|st| *st == SpeciesState::Eligible);
    for mut t in texts.p3().iter_mut() {
        set_text(
            &mut t,
            tf("top-settled", &targs! { "count" => settled as i64 }),
        );
    }
    for mut t in texts.p4().iter_mut() {
        set_text(
            &mut t,
            tf(
                "top-settled-sub",
                &targs! { "arriving" => arriving as i64, "could" => could as i64 },
            ),
        );
    }
    let cut_label = if slice.0 == 0 {
        t("btn-cutaway")
    } else {
        tf(
            "btn-cutaway-to",
            &targs! { "band" => t(["view-surface", "view-twilight", "view-midnight", "view-abyss"][slice.0.min(3)]) },
        )
    };
    for mut txt in texts.p5().iter_mut() {
        set_text(&mut txt, cut_label.clone());
    }
    let tps = s.ticks_per_season().max(1);
    let frac = (s.tick % tps) as f32 / tps as f32;
    for mut n in &mut fill {
        n.width = percent(frac * 100.0);
    }
    // "-40" by the Glory counter for a moment after spending.
    let show = fx.spent.filter(|(_, t0)| fx.clock - t0 < 2.5);
    for (mut n, children) in &mut spent {
        let d = if show.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != d {
            n.display = d;
        }
        if let Some((cost, _)) = show
            && let Some(&c) = children.first()
            && let Ok(mut t) = spent_text.get_mut(c)
        {
            set_text(&mut t, format!("-{}", cost.round() as i64));
        }
    }
    let season = icons.get(season_icon(s.season()));
    let pause = icons.get(if speed.multiplier == 0.0 {
        Icon::Play
    } else {
        Icon::Pause
    });
    for (mut img, is_season, is_pause) in &mut images {
        if is_season && img.image != season {
            img.image = season.clone();
        }
        if is_pause && img.image != pause {
            img.image = pause.clone();
        }
    }
}

/// What a power's card says under its name, and in which colour: its cost, the Glory it still
/// needs, or how long until it is back.
fn power_status(s: &sim::Sim, p: Power) -> (String, Color) {
    let cost = s.power_cost(p);
    let cd = s.cooldowns[p.index()];
    if cd > 0 {
        let seasons = (cd as u64).div_ceil(s.ticks_per_season().max(1));
        (
            tf("power-recharging", &targs! { "seasons" => seasons as i64 }),
            QUIET,
        )
    } else if s.glory < cost {
        (
            tf("power-needs", &targs! { "cost" => cost.round() as i64 }),
            RED,
        )
    } else {
        (
            tf("power-cost", &targs! { "cost" => cost.round() as i64 }),
            GOLD_SOFT,
        )
    }
}

/// A tile's short status: the cost as a bare number, or the seasons left (next to an
/// hourglass).
fn power_status_short(s: &sim::Sim, p: Power) -> (String, Color, bool) {
    let cost = s.power_cost(p);
    let cd = s.cooldowns[p.index()];
    if cd > 0 {
        let seasons = (cd as u64).div_ceil(s.ticks_per_season().max(1));
        (seasons.to_string(), QUIET, true)
    } else if s.glory < cost {
        (format!("{}", cost.round() as i64), RED, false)
    } else {
        (format!("{}", cost.round() as i64), GOLD_SOFT, false)
    }
}

#[allow(clippy::type_complexity)]
fn update_powers(
    sim: Res<SimRes>,
    mut costs: Query<(&PowerCost, Has<PowerCostShort>, &mut Text, &mut TextColor)>,
    mut tiles: Query<(&PowerTile, &mut BackgroundColor, &mut BorderColor)>,
    mut cards: Query<(&UiAction, &mut Node)>,
    mut waits: Query<(&PowerWait, &mut Node), Without<UiAction>>,
) {
    let s = &sim.0;
    for (action, mut node) in &mut cards {
        let UiAction::Power(p) = action else { continue };
        let display = if s.is_unlocked(*p) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (pc, short, mut t, mut color) in &mut costs {
        let (txt, c) = if short {
            let (txt, c, _) = power_status_short(s, pc.0);
            (txt, c)
        } else {
            power_status(s, pc.0)
        };
        set_text(&mut t, txt);
        if color.0 != c {
            color.0 = c;
        }
    }
    for (w, mut node) in &mut waits {
        let display = if s.cooldowns[w.0.index()] > 0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (pt, mut bg, mut border) in &mut tiles {
        let p = pt.0;
        let ready = s.cooldowns[p.index()] == 0 && s.glory >= s.power_cost(p);
        let a = if ready { 0.18 } else { 0.07 };
        let want = alpha(power_color(p), a);
        if bg.0 != want {
            bg.0 = want;
        }
        let b = BorderColor::all(if s.cooldowns[p.index()] > 0 {
            alpha(power_color(p), 0.35)
        } else {
            Color::NONE
        });
        if *border != b {
            *border = b;
        }
    }
}

/// Size of the touch confirm bar, logical pixels.
const PLACE_BAR_W: f32 = 168.0;
const PLACE_BAR_H: f32 = 52.0;

/// Touch: find where the placed power is on screen (for dragging it, see `touch::TouchAim`),
/// and put the confirm bar beside it, on the side away from the aim tip.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn place_bar(
    sim: Res<SimRes>,
    targeting: Res<Targeting>,
    placed: Res<super::Placed>,
    mut aim: ResMut<crate::touch::TouchAim>,
    windows: Query<&Window>,
    cams: Query<(&Camera, &GlobalTransform), With<crate::camera::MainCamera>>,
    ui_scale: Res<UiScale>,
    mut bar: Query<&mut Node, With<PlaceBar>>,
    mut cost: Query<&mut Text, With<PlaceCost>>,
) {
    let ghost = (|| {
        let col = placed.col(&targeting)?;
        let power = targeting.0?;
        let window = windows.iter().next()?;
        let (camera, cam_t) = cams.single().ok()?;
        let w = &sim.0.world;
        let c = col_center(w, col);
        let floor = Vec3::new(c.x, depth_to_y(w.columns[col].depth), c.z);
        // Viewport to window coordinates (they differ when the view is drawn smaller).
        let to_window = |p: Vec3| -> Option<Vec2> {
            let v = camera.world_to_viewport(cam_t, p).ok()?;
            Some(match camera.logical_viewport_size() {
                Some(view) if view.x > 0.0 && view.y > 0.0 => {
                    v * Vec2::new(window.width(), window.height()) / view
                }
                _ => v,
            })
        };
        let centre = to_window(floor)?;
        let reach = crate::view::COL * (sim.0.power_def(power).radius as f32 + 0.5);
        let r = [Vec3::X, Vec3::Z]
            .into_iter()
            .filter_map(|d| to_window(floor + d * reach))
            .map(|p| p.distance(centre))
            .fold(0.0, f32::max);
        Some((centre, r, power))
    })();
    let want = ghost.map(|(c, r, _)| (c, r));
    if aim.ghost != want {
        aim.ghost = want;
    }
    let Ok(mut node) = bar.single_mut() else {
        return;
    };
    let Some((centre, r, power)) = ghost else {
        if node.display != Display::None {
            node.display = Display::None;
        }
        return;
    };
    let k = ui_scale.0.max(0.1);
    let win = windows
        .iter()
        .next()
        .map(|w| Vec2::new(w.width(), w.height()))
        .unwrap_or(Vec2::ZERO)
        / k;
    let p = centre / k;
    let r = (r / k).min(win.x * 0.25);
    // The aim tip opens to the right of the area unless that runs off screen (see
    // aim_tooltip); the bar goes on the other side, kept on screen.
    let tip_right = p.x + r + 340.0 <= win.x;
    let left = if tip_right {
        p.x - r - 12.0 - PLACE_BAR_W
    } else {
        p.x + r + 12.0
    };
    node.left = px(left.clamp(8.0, (win.x - 8.0 - PLACE_BAR_W).max(8.0)));
    node.top = px((p.y - PLACE_BAR_H / 2.0).clamp(TOP, (win.y - BOTTOM - PLACE_BAR_H).max(TOP)));
    node.display = Display::Flex;
    if let Ok(mut text) = cost.single_mut() {
        let want = format!("-{}", sim.0.power_cost(power).round() as i64);
        if text.0 != want {
            text.0 = want;
        }
    }
}

/// Follows the cursor: what the aimed power will do here, or what this zone is.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn aim_tooltip(
    mut commands: Commands,
    windows: Query<&Window>,
    targeting: Res<Targeting>,
    pointer: Res<Pointer>,
    hover: Res<UiHover>,
    sim: Res<SimRes>,
    screen: Res<SettingsScreen>,
    ui: Res<UiState>,
    ui_scale: Res<UiScale>,
    icons: Res<Icons>,
    mut tip: Query<(Entity, &mut Node, &mut BorderColor), With<AimTip>>,
    mut last: Local<Option<(Option<Power>, Option<usize>, bool, u64, bool)>>,
    (placed, aim): (Res<super::Placed>, Res<crate::touch::TouchAim>),
) {
    let Ok((entity, mut node, mut border)) = tip.single_mut() else {
        return;
    };
    // Touch: an aimed power's tip sits beside where it is placed, not at the last finger.
    let placing = crate::touch::enabled() && targeting.0.is_some();
    let (cursor, col) = if placing {
        (
            aim.ghost.map(|(c, r)| c + Vec2::new(r, 0.0)),
            placed.col(&targeting),
        )
    } else {
        (
            windows.iter().next().and_then(|w| w.cursor_position()),
            pointer.hovered_col,
        )
    };
    let (Some(cursor), Some(col)) = (cursor, col) else {
        node.display = Display::None;
        *last = None;
        return;
    };
    if (hover.0 && !placing) || screen.open || ui.codex_open {
        node.display = Display::None;
        *last = None;
        return;
    }
    let scale = ui_scale.0.max(0.1);
    let win = windows
        .iter()
        .next()
        .map(|w| Vec2::new(w.width(), w.height()))
        .unwrap_or(Vec2::ZERO)
        / scale;
    let p = cursor / scale;
    let x = if p.x + 340.0 > win.x {
        p.x - 330.0
    } else {
        p.x + 22.0
    };
    node.left = px(x);
    // Below the cursor in the top half of the screen, above it in the bottom half.
    if p.y < win.y * 0.5 {
        node.top = px((p.y + 22.0).max(TOP));
        node.bottom = Val::Auto;
    } else {
        node.top = Val::Auto;
        node.bottom = px(win.y - p.y + 16.0);
    }
    node.display = Display::Flex;
    let s = &sim.0;
    let check = targeting
        .0
        .map(|power| s.check_command(&sim::Command { power, col }));
    let ok = check.as_ref().is_none_or(|r| r.is_ok());
    let key = (
        targeting.0,
        Some(col),
        ok,
        s.tick / s.ticks_per_season().max(1),
        // Ice comes and goes mid-season; redraw so the "Iced over" chip keeps up.
        s.world.columns[col].ice,
    );
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    commands.entity(entity).despawn_children();
    let (cx, cy) = s.world.col_xy(col);
    let depth = s.world.columns[col].depth;
    match targeting.0 {
        Some(power) => {
            *border = BorderColor::all(alpha(if ok { GOLD } else { RED }, 0.6));
            let reason = match check {
                Some(Err(e)) => Some(i18n::command_error(&e)),
                _ => None,
            };
            commands.entity(entity).with_children(|c| {
                c.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(power_icon(power), 18.0, power_color(power)));
                    h.spawn(heading(
                        tf("aim-title", &targs! { "power" => power_name(power) }),
                        15.0,
                        INK,
                    ));
                });
                c.spawn(text(power_help(power), 13.0, BODY));
                c.spawn(text(power_look_for(power), 12.0, TEAL_SOFT));
                match reason {
                    // Touch: the confirm button beside the area shows the cost.
                    None if placing => {
                        c.spawn(text(t("aim-place-touch"), 12.0, GREEN));
                    }
                    None => {
                        c.spawn(Node {
                            column_gap: px(6),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|r| {
                            r.spawn(icons.node(Icon::Check, 14.0, GREEN));
                            r.spawn(heading(
                                tf(
                                    "aim-click",
                                    &targs! { "cost" => s.power_cost(power).round() as i64 },
                                ),
                                13.0,
                                GREEN,
                            ));
                        });
                    }
                    Some(r) => {
                        c.spawn(Node {
                            column_gap: px(6),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(icons.node(Icon::Warn, 14.0, RED));
                            row.spawn(heading(r, 13.0, RED));
                        });
                    }
                }
                if !placing {
                    c.spawn(text(t("aim-cancel"), 11.0, QUIET));
                }
            });
        }
        None => {
            *border = BorderColor::all(LINE);
            let w = &s.world;
            let life = (0..sim::SLOTS)
                .flat_map(|sl| {
                    let cell = sim::World::cell_index(col, sl);
                    (0..w.n_species).filter(move |&sp| w.pop(cell, sp) > 0.05)
                })
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let vent = w.vents.iter().any(|v| v.col == col && v.active);
            let ice = w.columns[col].ice;
            commands.entity(entity).with_children(|c| {
                c.spawn(heading(
                    tf("hover-zone", &targs! { "x" => cx as i64, "y" => cy as i64 }),
                    14.0,
                    INK,
                ));
                c.spawn(text(
                    tf(
                        "hover-zone-sub",
                        &targs! { "depth" => depth.round() as i64, "count" => life as i64 },
                    ),
                    12.0,
                    BODY,
                ));
                if ice {
                    c.spawn(chip(t("zone-chip-ice"), ICE, false));
                }
                if vent {
                    c.spawn(chip(t("zone-chip-vent"), ORANGE, false));
                }
                c.spawn(text(t("hover-click"), 11.0, QUIET));
            });
        }
    }
    // Hover tips are smaller.
    node.width = px(if targeting.0.is_some() { 310.0 } else { 220.0 });
}

pub fn overlay_color(o: Overlay) -> Color {
    match o {
        Overlay::None => QUIET,
        Overlay::Nitrate => BLUE,
        Overlay::Iron => ORANGE,
        Overlay::Silica => SAND,
        Overlay::Sulfide => SUN,
        Overlay::Temperature => PINK,
        Overlay::Light => GOLD,
        Overlay::Species => GREEN,
        Overlay::Fit => TEAL,
        Overlay::Currents => ICE,
        Overlay::UpDown => VIOLET,
        Overlay::Flow3d => TEAL_SOFT,
    }
}

pub const OVERLAYS: [Overlay; 12] = [
    Overlay::None,
    Overlay::Nitrate,
    Overlay::Iron,
    Overlay::Silica,
    Overlay::Sulfide,
    Overlay::Temperature,
    Overlay::Light,
    Overlay::Currents,
    Overlay::UpDown,
    Overlay::Flow3d,
    Overlay::Species,
    Overlay::Fit,
];

fn layers_menu(
    mut commands: Commands,
    ui: Res<UiState>,
    selection: Res<Selection>,
    lang: Res<CurrentLang>,
    mut menu: Query<(Entity, &mut Node), With<LayersMenu>>,
    mut built: Local<Option<(bool, crate::i18n::Lang)>>,
) {
    let Ok((entity, mut node)) = menu.single_mut() else {
        return;
    };
    let d = if ui.layers_menu {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != d {
        node.display = d;
    }
    if !ui.layers_menu {
        *built = None;
        return;
    }
    // Rebuild only when the rows would change. Rebuilding under a finger or cursor drops the
    // press, so the layer it was choosing never switches on.
    let want = (selection.species.is_some(), lang.0);
    if built.as_ref() == Some(&want) {
        return;
    }
    *built = Some(want);
    commands.entity(entity).despawn_children();
    commands.entity(entity).with_children(|m| {
        for o in OVERLAYS {
            if o.needs_species() && selection.species.is_none() {
                continue;
            }
            m.spawn(button_base(
                UiAction::SetOverlay(o),
                ButtonLook::GHOST,
                Node {
                    justify_content: JustifyContent::FlexStart,
                    ..row_node(34.0)
                },
            ))
            .with_children(|b| {
                b.spawn((
                    Node {
                        width: px(12),
                        height: px(12),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(overlay_color(o)),
                ));
                b.spawn(text(o.label_long(), 14.0, INK));
            });
        }
    });
}

/// What the map's colours mean while a layer is shown.
#[allow(clippy::too_many_arguments)]
fn legend(
    mut commands: Commands,
    overlay: Res<Overlay>,
    slice: Res<DepthSlice>,
    selection: Res<Selection>,
    sim: Res<SimRes>,
    ui: Res<UiState>,
    lang: Res<CurrentLang>,
    mut q: Query<(Entity, &mut Node), With<Legend>>,
) {
    let Ok((entity, mut node)) = q.single_mut() else {
        return;
    };
    let d = if *overlay == Overlay::None {
        Display::None
    } else {
        Display::Flex
    };
    if node.display != d {
        node.display = d;
    }
    node.right = px(SIDE
        + if ui.drawer_open {
            DRAWER_W + 12.0
        } else {
            60.0
        });
    if !(overlay.is_changed() || slice.is_changed() || selection.is_changed() || lang.is_changed())
    {
        return;
    }
    commands.entity(entity).despawn_children();
    let what = match (*overlay, selection.species) {
        (Overlay::Species, Some(s)) => i18n::species_name(&sim.0.data.species[s]),
        (Overlay::Fit, Some(s)) => tf(
            "legend-fit",
            &targs! { "species" => i18n::species_name(&sim.0.data.species[s]) },
        ),
        (o, _) => o.label_long(),
    };
    let band = t([
        "view-surface",
        "view-twilight",
        "view-midnight",
        "view-abyss",
    ][slice.0.min(3)]);
    // Scale ends, in the layer's own words where it has them.
    let (low, high, note) = match *overlay {
        Overlay::Light => (
            t("legend-dark"),
            t("legend-full-sun"),
            Some(t("legend-light-note")),
        ),
        Overlay::Temperature => (
            tf("zone-temp", &targs! { "temp" => 0 }),
            tf("zone-temp", &targs! { "temp" => 35 }),
            None,
        ),
        Overlay::Fit => (
            t("legend-fit-low"),
            t("legend-fit-high"),
            Some(t("legend-fit-note")),
        ),
        Overlay::Currents => (
            t("legend-colder"),
            t("legend-warmer"),
            // Only the sunlit and twilight bands move sideways.
            Some(t(if slice.0 >= 2 {
                "legend-currents-deep"
            } else {
                "legend-currents-note"
            })),
        ),
        Overlay::UpDown => (
            t("legend-rising"),
            t("legend-sinking"),
            Some(t("legend-updown-note")),
        ),
        Overlay::Flow3d => (
            tf("zone-temp", &targs! { "temp" => 0 }),
            tf("zone-temp", &targs! { "temp" => 35 }),
            Some(t("legend-flow3d-note")),
        ),
        _ => (t("legend-low"), t("legend-high"), None),
    };
    let two_sided = overlay.two_sided();
    commands.entity(entity).with_children(|c| {
        c.spawn(heading(what, 14.0, INK));
        c.spawn(text(
            tf("legend-where", &targs! { "band" => band }),
            11.0,
            QUIET,
        ));
        c.spawn(Node {
            height: px(10),
            border_radius: BorderRadius::all(px(5)),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|g| {
            let steps = if two_sided {
                crate::light::STEPS2
            } else {
                crate::light::STEPS
            };
            for i in 0..steps {
                g.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    BackgroundColor(if two_sided {
                        crate::light::step2_color(i)
                    } else {
                        crate::light::step_color(i)
                    }),
                ));
            }
        });
        c.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|r| {
            r.spawn(text(low, 11.0, BODY));
            r.spawn(text(high, 11.0, BODY));
        });
        if let Some(note) = note {
            c.spawn(text(note, 11.0, QUIET));
        }
    });
}

/// Toasts for big moments: one at a time, newest waiting its turn.
#[derive(Resource, Default)]
pub struct Toasts {
    seen: u64,
    queue: Vec<FeedLine>,
    showing: Option<f32>,
}

pub fn kind_color(k: LogKind) -> Color {
    if crate::access::colour_safe() {
        use crate::access::okabe;
        return match k {
            LogKind::Life => okabe::GREEN,
            LogKind::Earth => okabe::ORANGE,
            LogKind::Seasons => okabe::SKY,
            LogKind::Olympus => okabe::YELLOW,
            LogKind::Trouble => okabe::PURPLE,
            LogKind::Note => okabe::GREY,
        };
    }
    match k {
        LogKind::Life => GREEN,
        LogKind::Earth => ORANGE,
        LogKind::Seasons => BLUE,
        LogKind::Olympus => GOLD,
        LogKind::Trouble => RED,
        LogKind::Note => TEAL,
    }
}

pub fn kind_icon(k: LogKind) -> Icon {
    match k {
        LogKind::Life => Icon::Fish,
        LogKind::Earth => Icon::EarthShake,
        LogKind::Seasons => Icon::Summer,
        LogKind::Olympus => Icon::Glory,
        LogKind::Trouble => Icon::Warn,
        LogKind::Note => Icon::Conch,
    }
}

fn toasts(
    mut commands: Commands,
    time: Res<Time>,
    feed: Res<Feed>,
    mut toasts: ResMut<Toasts>,
    icons: Res<Icons>,
    slot: Query<Entity, With<ToastSlot>>,
) {
    let Ok(slot) = slot.single() else { return };
    if feed.pushed < toasts.seen {
        // A new game cleared the log.
        toasts.seen = 0;
    }
    if feed.pushed > toasts.seen {
        let new = (feed.pushed - toasts.seen) as usize;
        let start = feed.lines.len().saturating_sub(new);
        let fresh: Vec<FeedLine> = feed.lines[start..]
            .iter()
            .filter(|l| l.toast)
            .cloned()
            .collect();
        toasts.queue.extend(fresh);
        // Keep only the latest few if a lot happened at once.
        let n = toasts.queue.len();
        if n > 3 {
            toasts.queue.drain(..n - 3);
        }
        toasts.seen = feed.pushed;
    }
    let now = time.elapsed_secs();
    if let Some(t0) = toasts.showing {
        if now - t0 < 4.0 {
            return;
        }
        toasts.showing = None;
        commands.entity(slot).despawn_children();
    }
    if toasts.queue.is_empty() {
        return;
    }
    let line = toasts.queue.remove(0);
    toasts.showing = Some(now);
    let color = kind_color(line.kind);
    commands.entity(slot).with_children(|s| {
        s.spawn((
            Node {
                max_width: px(640),
                column_gap: px(12),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(18), px(10)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(999)),
                ..default()
            },
            BackgroundColor(PANEL_SOLID),
            BorderColor::all(alpha(color, 0.6)),
        ))
        .with_children(|t| {
            t.spawn(icons.node(kind_icon(line.kind), 20.0, color));
            t.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                ..default()
            })
            .with_children(|v| {
                v.spawn(heading(line.title.clone(), 15.0, INK));
                v.spawn(text(line.text.clone(), 13.0, BODY));
            });
        });
    });
}

/// How far the top bar is folded, and when it last changed.
#[derive(Default)]
struct BarFold {
    level: u8,
    /// Frames to wait for the last change to be laid out before measuring again.
    settle: u8,
    /// The window's size in interface pixels when last measured: a new size starts over.
    room: Vec2,
}

/// Fold the top bar one step at a time while its parts are wider than the bar, so every
/// button stays on screen whatever the screen width, interface size and language. It starts
/// unfolded again whenever the window or interface size changes or the HUD is rebuilt.
#[allow(clippy::type_complexity)]
fn fit_top_bar(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<UiScale>,
    bar: Query<(&ComputedNode, &Children, Ref<TopBar>)>,
    mut nodes: ParamSet<(
        Query<(&ComputedNode, &Node), Without<TopGap>>,
        Query<(&Folds, &mut Node)>,
        Query<&mut Node, With<SeasonLine>>,
    )>,
    mut state: Local<BarFold>,
) {
    let Ok(w) = windows.single() else { return };
    let Ok((bar_node, kids, bar_ref)) = bar.single() else {
        return;
    };
    let room = Vec2::new(w.width(), w.height()) / scale.0.max(0.1);
    let mut level = state.level;
    if bar_ref.is_added() || room != state.room {
        state.room = room;
        level = 0;
        state.settle = 2;
    } else if state.settle > 0 {
        state.settle -= 1;
    } else if level < Fold::LAST {
        // Content width: every shown part of the bar and the gaps between them.
        let mut width = 0.0;
        let mut shown = 0;
        let parts = nodes.p0();
        for k in kids.iter() {
            let Ok((c, n)) = parts.get(k) else {
                continue;
            };
            if n.display == Display::None {
                continue;
            }
            width += c.size().x;
            shown += 1;
        }
        let gap = 10.0 / bar_node.inverse_scale_factor();
        width += gap * (shown.max(1) - 1) as f32;
        if width > bar_node.size().x + 0.5 {
            level += 1;
            state.settle = 2;
        }
    }
    state.level = level;
    for (f, mut node) in nodes.p1().iter_mut() {
        let folded = level >= f.at as u8;
        let d = if folded != f.shows {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != d {
            node.display = d;
        }
    }
    let dir = if level >= Fold::Season as u8 {
        FlexDirection::Column
    } else {
        FlexDirection::Row
    };
    for mut node in nodes.p2().iter_mut() {
        if node.flex_direction != dir {
            node.flex_direction = dir;
            node.align_items = if dir == FlexDirection::Column {
                AlignItems::Start
            } else {
                AlignItems::Center
            };
        }
    }
}

// ---------------------------------------------------------------------------------------
// Power bar look and name plate
// ---------------------------------------------------------------------------------------

/// The power bar look on screen now (the name plate only shows with the tile looks).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
struct ShownBarLook(BarLook);

impl Default for ShownBarLook {
    fn default() -> Self {
        ShownBarLook(BarLook::Cards)
    }
}

/// Which look to show: the roomiest one whose row fits in `room` (interface px).
/// `widths` are the measured rows, in `BarLook::ALL` order.
fn pick_bar_look(widths: [f32; 3], room: f32) -> BarLook {
    BarLook::ALL
        .into_iter()
        .zip(widths)
        .find(|&(_, w)| w <= room)
        .map(|(look, _)| look)
        .unwrap_or(BarLook::Icons)
}

/// What `choose_bar_look` last saw, to tell an unlock from a resize. Reset when a game starts.
#[derive(Resource, Default)]
struct BarSeen {
    look: Option<BarLook>,
    unlocked: usize,
    /// When the number of unlocked powers last went up.
    grew_at: Option<f32>,
}

fn reset_bar_seen(mut seen: ResMut<BarSeen>) {
    *seen = BarSeen::default();
}

/// Should switching bars tell the player? Only when a power unlocked a moment ago pushed the
/// cards off one row (the new card is measured a frame after it unlocks), not when the
/// window shrank or the interface grew.
fn bar_change_toast(before: Option<BarLook>, look: BarLook, since_unlock: Option<f32>) -> bool {
    before == Some(BarLook::Cards)
        && look != BarLook::Cards
        && since_unlock.is_some_and(|t| t < 1.0)
}

/// Every look of the bar is laid out (hidden ones too), so their widths can be measured;
/// show the roomiest that fits on one row.
#[allow(clippy::too_many_arguments)]
fn choose_bar_look(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<UiScale>,
    sim: Res<SimRes>,
    mut bars: Query<(&BarLook, &ComputedNode, &mut Visibility)>,
    mut shown: ResMut<ShownBarLook>,
    mut seen: ResMut<BarSeen>,
    mut feed: ResMut<Feed>,
    time: Res<Time>,
) {
    let Ok(w) = windows.single() else { return };
    let room = w.width() / scale.0.max(0.01) - 2.0 * SIDE;
    let mut widths = [0.0; 3];
    for (look, node, _) in &bars {
        let i = BarLook::ALL.iter().position(|l| l == look).unwrap_or(0);
        widths[i] = node.size().x * node.inverse_scale_factor;
    }
    let look = pick_bar_look(widths, room);
    for (bar, _, mut vis) in &mut bars {
        let want = if *bar == look {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
    }
    if shown.0 != look {
        shown.0 = look;
    }
    let unlocked = Power::ALL
        .into_iter()
        .filter(|p| sim.0.is_unlocked(*p))
        .count();
    let now = time.elapsed_secs();
    // One or two powers at once is play; more is a save being loaded.
    if seen.look.is_some() && unlocked > seen.unlocked {
        seen.grew_at = (unlocked - seen.unlocked <= 2).then_some(now);
    }
    seen.unlocked = unlocked;
    if seen.look != Some(look) {
        if bar_change_toast(seen.look, look, seen.grew_at.map(|t| now - t)) {
            feed.add(FeedLine {
                kind: LogKind::Note,
                title: t("powerbar-tiles-title"),
                text: t("powerbar-tiles-text"),
                col: None,
                species: None,
                when: None,
                toast: true,
            });
        }
        seen.look = Some(look);
    }
}

// ---------------------------------------------------------------------------------------
// Power tooltips
// ---------------------------------------------------------------------------------------

/// How long the cursor (or a finger) rests on a power before its tooltip opens, seconds.
const POWER_TIP_DELAY: f32 = 0.5;
/// After a tooltip closes, the next one opens at once for this long, so sliding along the
/// bar reads each power without waiting again.
const POWER_TIP_GRACE: f32 = 0.4;
const POWER_TIP_W: f32 = 320.0;

/// The power whose tooltip is open (the name plate hides while one is).
#[derive(Resource, Default)]
struct PowerTipShown(Option<Power>);

/// Where `power_tooltip` is up to.
#[derive(Default)]
struct TipClock {
    /// The power under the cursor, and when the cursor reached it.
    resting: Option<(Power, f32)>,
    /// When a tooltip was last open.
    last_open: Option<f32>,
    /// A click closed this power's tooltip; it stays closed until the cursor leaves.
    closed_by_click: Option<Power>,
    /// What the tooltip's contents were built for.
    built: Option<(Entity, Power, String, bool)>,
}

/// Should a tooltip be open now? `resting` is the power under the cursor and since when.
fn tip_due(resting: Option<(Power, f32)>, last_open: Option<f32>, now: f32) -> bool {
    let Some((_, since)) = resting else {
        return false;
    };
    now - since >= POWER_TIP_DELAY || last_open.is_some_and(|t| now - t <= POWER_TIP_GRACE)
}

/// Where a tooltip goes: centred over its button and kept on screen (logical pixels).
/// Returns `left` and `bottom`.
fn tip_place(button_center_x: f32, button_top: f32, win: Vec2) -> (f32, f32) {
    let max_left = (win.x - POWER_TIP_W - SIDE).max(SIDE);
    let left = (button_center_x - POWER_TIP_W / 2.0).clamp(SIDE, max_left);
    (left, (win.y - button_top + 8.0).max(0.0))
}

/// Rest the cursor on a power (or long-press it on a touch screen) to read what it does,
/// what to aim it at, what it costs, and its key. The controller's cursor works as a mouse.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn power_tooltip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    windows: Query<&Window>,
    ui_scale: Res<UiScale>,
    sim: Res<SimRes>,
    settings: Res<Settings>,
    screen: Res<SettingsScreen>,
    ui: Res<UiState>,
    icons: Res<Icons>,
    mut hold: ResMut<crate::touch::TouchHold>,
    mut shown: ResMut<PowerTipShown>,
    buttons: Query<(
        &UiAction,
        &Hovered,
        &InheritedVisibility,
        Has<Pressed>,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
    mut tip: Query<(Entity, &mut Node), With<PowerTip>>,
    mut clock: Local<TipClock>,
) {
    let Ok((entity, mut node)) = tip.single_mut() else {
        return;
    };
    let now = time.elapsed_secs();
    let touch = crate::touch::enabled();
    let under = buttons.iter().find_map(|(a, h, v, pressed, n, t)| match a {
        UiAction::Power(p) if h.get() && v.get() => Some((*p, pressed, n, t)),
        _ => None,
    });
    // On a touch screen the cursor stays where the last tap was, so only a finger that is
    // still down counts, and only once it has rested for the delay.
    let under = under.filter(|_| !touch || hold.held > 0.0);
    let power = under.map(|(p, ..)| p);
    if clock.resting.map(|(p, _)| p) != power {
        clock.resting = power.map(|p| (p, now));
        clock.closed_by_click = None;
    }
    if let Some((p, true, ..)) = under
        && !touch
    {
        clock.closed_by_click = Some(p);
    }
    let resting = if touch {
        // Time the press itself, not how long the cursor has sat there.
        power.map(|p| (p, now - hold.held))
    } else {
        clock.resting
    };
    let open = !screen.open
        && !ui.codex_open
        && clock.closed_by_click.is_none()
        // No sliding along on touch: a quick tap just after a long press should still aim.
        && tip_due(resting, clock.last_open.filter(|_| !touch), now);
    let Some((p, _, button, transform)) = under.filter(|_| open) else {
        if node.display != Display::None {
            node.display = Display::None;
        }
        if shown.0.is_some() {
            shown.0 = None;
        }
        return;
    };
    clock.last_open = Some(now);
    if touch && !hold.cancel_click {
        // The finger lifting off now shouldn't also aim the power.
        hold.cancel_click = true;
    }
    if shown.0 != Some(p) {
        shown.0 = Some(p);
    }
    // Place it over the button.
    let inv = button.inverse_scale_factor;
    let scale = ui_scale.0.max(0.1);
    let win = windows
        .iter()
        .next()
        .map(|w| Vec2::new(w.width(), w.height()))
        .unwrap_or(Vec2::ZERO)
        / scale;
    let center = transform.translation * inv;
    let top = center.y - button.size().y * inv / 2.0;
    let (left, bottom) = tip_place(center.x, top, win);
    node.left = px(left);
    node.bottom = px(bottom);
    node.top = Val::Auto;
    if node.display != Display::Flex {
        node.display = Display::Flex;
    }
    // Contents, rebuilt only when what they say changes.
    let (status, status_color) = power_status(&sim.0, p);
    let key = (entity, p, status.clone(), touch);
    if clock.built.as_ref() == Some(&key) {
        return;
    }
    clock.built = Some(key);
    commands.entity(entity).despawn_children();
    let key_label = settings.bindings.label(Action::power(p.index()));
    commands.entity(entity).with_children(|c| {
        c.spawn(Node {
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|h| {
            h.spawn(icons.node(power_icon(p), 18.0, power_color(p)));
            h.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![heading(power_name(p), 15.0, INK)],
            ));
            if !touch && !key_label.is_empty() {
                h.spawn((
                    Node {
                        padding: UiRect::axes(px(5), px(0)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BorderColor::all(LINE_STRONG),
                    children![text(key_label, 11.0, QUIET)],
                ));
            }
        });
        c.spawn(text(status, 13.0, status_color));
        c.spawn(text(power_help(p), 13.0, BODY));
        c.spawn(text(power_look_for(p), 12.0, TEAL_SOFT));
        c.spawn(text(
            t(if touch {
                "power-tip-tap"
            } else {
                "power-tip-click"
            }),
            11.0,
            QUIET,
        ));
    });
}

/// The plate above the tiles names the power under the cursor, else the one being aimed
/// (a controller's bumpers aim too), with its cost or recharge and its key.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn power_plate(
    sim: Res<SimRes>,
    shown: Res<ShownBarLook>,
    tip: Res<PowerTipShown>,
    targeting: Res<Targeting>,
    settings: Res<Settings>,
    icons: Res<Icons>,
    buttons: Query<(&UiAction, &Hovered, &InheritedVisibility)>,
    mut plate: Query<&mut Node, With<PowerPlate>>,
    mut icon: Query<&mut ImageNode, With<PlateIcon>>,
    mut texts: Query<
        (&mut Text, &mut TextColor, Has<PlateName>, Has<PlateStatus>),
        Or<(With<PlateName>, With<PlateStatus>, With<PlateKey>)>,
    >,
) {
    let Ok(mut node) = plate.single_mut() else {
        return;
    };
    let hovered = buttons.iter().find_map(|(a, h, v)| match a {
        UiAction::Power(p) if h.get() && v.get() => Some(*p),
        _ => None,
    });
    let power = if shown.0 == BarLook::Cards || tip.0.is_some() {
        None
    } else {
        hovered.or(targeting.0)
    };
    let display = if power.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
    let Some(p) = power else { return };
    if let Ok(mut img) = icon.single_mut() {
        let want = icons.get(power_icon(p));
        if img.image != want {
            img.image = want;
        }
        img.color = power_color(p);
    }
    let (status, status_color) = power_status(&sim.0, p);
    for (mut t, mut color, is_name, is_status) in &mut texts {
        let (want, c) = if is_name {
            (power_name(p), INK)
        } else if is_status {
            (status.clone(), status_color)
        } else {
            (settings.bindings.label(Action::power(p.index())), QUIET)
        };
        set_text(&mut t, want);
        if color.0 != c {
            color.0 = c;
        }
    }
}

#[cfg(test)]
mod bar_tests {
    use super::*;

    #[test]
    fn tooltip_waits_a_moment_then_slides_along() {
        let p = Power::SeedWaters;
        assert!(!tip_due(None, None, 5.0));
        assert!(!tip_due(Some((p, 5.0)), None, 5.2));
        assert!(tip_due(Some((p, 5.0)), None, 5.0 + POWER_TIP_DELAY));
        // Just after another tooltip closed, the next opens at once.
        assert!(tip_due(Some((p, 5.0)), Some(4.9), 5.0));
        assert!(!tip_due(Some((p, 5.0)), Some(4.0), 5.0));
    }

    #[test]
    fn tooltip_stays_on_screen() {
        let win = Vec2::new(1280.0, 720.0);
        // Centred over a button in the middle, its bottom 8 px above the button.
        assert_eq!(tip_place(640.0, 600.0, win), (480.0, 128.0));
        // Kept off the edges.
        assert_eq!(tip_place(20.0, 600.0, win).0, SIDE);
        assert_eq!(tip_place(1270.0, 600.0, win).0, 1280.0 - POWER_TIP_W - SIDE);
    }

    #[test]
    fn roomiest_look_that_fits() {
        let w = [1100.0, 900.0, 700.0];
        assert_eq!(pick_bar_look(w, 1200.0), BarLook::Cards);
        assert_eq!(pick_bar_look(w, 1000.0), BarLook::Named);
        assert_eq!(pick_bar_look(w, 800.0), BarLook::Icons);
        // Nothing fits: the smallest look still shows.
        assert_eq!(pick_bar_look(w, 500.0), BarLook::Icons);
    }

    #[test]
    fn toast_only_when_an_unlock_pushes_cards_off() {
        let cards = Some(BarLook::Cards);
        assert!(bar_change_toast(cards, BarLook::Named, Some(0.02)));
        assert!(bar_change_toast(cards, BarLook::Icons, Some(0.0)));
        // Window made smaller long after the last unlock, or no unlock this game.
        assert!(!bar_change_toast(cards, BarLook::Icons, Some(30.0)));
        assert!(!bar_change_toast(cards, BarLook::Icons, None));
        // A game just started or loaded, or already on tiles.
        assert!(!bar_change_toast(None, BarLook::Icons, Some(0.0)));
        assert!(!bar_change_toast(
            Some(BarLook::Named),
            BarLook::Icons,
            Some(0.0)
        ));
    }
}
