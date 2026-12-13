//! Menu, top bar, power bar, Triton's feed, codex, species page and cell inspector.

use crate::AppState;
use crate::camera::OrbitCam;
use crate::i18n::{self, CurrentLang, Lang, font, t, tf};
use crate::settings::{Action, Controls, ControlsHint, Settings, SettingsAction};
use crate::sim_plugin::{Feed, MAP_SIZES, MapSize, NewGame, SimRes, Speed};
use crate::targs;
use crate::view::{DepthSlice, Overlay, Pointer, Selection, col_center, depth_to_y};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use sim::{Band, Branch, Command, MoonPhase, Power, Role, SLOTS, SpeciesState, Start, World};

const TOP_BAR: f32 = 44.0;
const PANEL_W: f32 = 400.0;
/// Tall enough for three rows of power buttons once every power is unlocked.
const POWER_BAR_H: f32 = 112.0;
const POWER_BAR_W: f32 = 846.0;
const GOALS_W: f32 = 330.0;
const GOALS_H: f32 = 130.0;

pub(crate) const BG: Color = Color::srgba(0.02, 0.05, 0.1, 0.88);
pub(crate) const BTN: Color = Color::srgb(0.1, 0.2, 0.32);
pub(crate) const BTN_HOVER: Color = Color::srgb(0.16, 0.3, 0.46);
pub(crate) const BTN_PRESS: Color = Color::srgb(0.3, 0.5, 0.7);
pub(crate) const BTN_ACTIVE: Color = Color::srgb(0.55, 0.42, 0.12);
pub(crate) const INK: Color = Color::srgb(0.92, 0.95, 1.0);
pub(crate) const QUIET: Color = Color::srgb(0.6, 0.7, 0.8);

/// Is the cursor over a UI panel (so the world should ignore it)?
/// `ui_scale` is the current `UiScale`, which grows or shrinks every panel.
pub fn cursor_over_ui(p: Vec2, window: &Window, ui_scale: f32) -> bool {
    let scale = ui_scale.max(0.1);
    let p = p / scale;
    let (w, h) = (window.width() / scale, window.height() / scale);
    p.y < TOP_BAR
        || p.x > w - PANEL_W
        || (p.y > h - POWER_BAR_H && p.x < POWER_BAR_W)
        || (p.x < GOALS_W && p.y < TOP_BAR + GOALS_H)
}

/// Which branch the codex shows.
#[derive(Resource)]
pub struct CodexFilter(pub Branch);

/// The power being aimed, if any.
#[derive(Resource, Default)]
pub struct Targeting(pub Option<Power>);

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum UiAction {
    Start(Start),
    MapSize(usize),
    Continue,
    Lang(Lang),
    CodexTab(Branch),
    Speed(f32),
    Pause,
    Power(Power),
    Codex(usize),
    Overlay,
    SliceUp,
    SliceDown,
}

#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct MapSpecsText;
#[derive(Component)]
struct HudRoot;
#[derive(Component)]
struct TopText;
#[derive(Component)]
struct FeedText;
#[derive(Component)]
struct InfoText;
#[derive(Component)]
struct ChartBar(usize);
#[derive(Component)]
struct ChartBox;
#[derive(Component)]
struct ButtonLabel;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Targeting>()
            .insert_resource(CodexFilter(Branch::Vents))
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                spawn_menu
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_changed::<CurrentLang>),
            )
            .add_systems(OnExit(AppState::Menu), despawn::<MenuRoot>)
            .add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(
                Update,
                spawn_hud
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_changed::<CurrentLang>),
            )
            .add_systems(Update, button_colors)
            .add_systems(Update, update_map_specs.run_if(in_state(AppState::Menu)))
            .add_systems(
                Update,
                (
                    power_keys,
                    world_click,
                    update_top,
                    update_powers,
                    update_feed,
                    update_goals,
                    update_codex,
                    update_info,
                )
                    .run_if(in_state(AppState::Playing)),
            )
            .add_observer(on_activate);
    }
}

fn despawn<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn button(action: UiAction, label: impl Into<String>, width: f32) -> impl Bundle {
    sized_button(action, label, width, 14.0, 30.0)
}

pub(crate) fn sized_button<A: Component>(
    action: A,
    label: impl Into<String>,
    width: f32,
    size: f32,
    min_h: f32,
) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            width: px(width),
            min_height: px(min_h),
            padding: UiRect::axes(px(6), px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(BTN),
        children![(
            ButtonLabel,
            Text::new(label),
            font(size),
            TextLayout::justify(Justify::Center),
            TextColor(INK)
        )],
    )
}

fn spawn_menu(mut commands: Commands, old: Query<Entity, With<MenuRoot>>, settings: Res<Settings>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    commands.spawn((
        MenuRoot,
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(16),
                padding: UiRect::all(px(32)),
                width: px(640),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(BG),
            children![
                (Text::new(t("menu-title")), font(48.0), TextColor(INK)),
                (
                    Text::new(t("menu-intro")),
                    font(17.0),
                    i18n::layout(),
                    TextColor(QUIET),
                ),
                (
                    Node {
                        column_gap: px(10),
                        ..default()
                    },
                    children![
                        start_button(Start::Vents),
                        start_button(Start::Seeps),
                        start_button(Start::OpenOcean),
                        start_button(Start::Kelp),
                        start_button(Start::Reef),
                    ]
                ),
                (Text::new(t("map-size")), font(15.0), TextColor(QUIET)),
                (
                    Node {
                        column_gap: px(10),
                        margin: UiRect::top(px(-8)),
                        ..default()
                    },
                    children![
                        map_size_button(0),
                        map_size_button(1),
                        map_size_button(2),
                        map_size_button(3),
                    ]
                ),
                (
                    MapSpecsText,
                    Text::new(""),
                    font(13.0),
                    i18n::layout(),
                    TextColor(QUIET),
                ),
                crate::settings::settings_button(SettingsAction::Open, t("settings-open"), 160.0),
                (
                    ControlsHint,
                    Text::new(crate::settings::controls_hint(&settings)),
                    font(13.0),
                    i18n::layout(),
                    TextColor(QUIET),
                ),
            ]
        )],
    ));
    if crate::sim_plugin::autosave_path().exists() {
        commands.spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                top: percent(72),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![button(UiAction::Continue, t("menu-continue"), 300.0)],
        ));
    }
    // Language picker, each language named in itself.
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(24),
                width: percent(100),
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                ..default()
            },
        ))
        .with_children(|row| {
            for l in Lang::ALL {
                row.spawn(sized_button(
                    UiAction::Lang(l),
                    i18n::endonym(l),
                    104.0,
                    15.0,
                    32.0,
                ));
            }
        });
}

fn map_size_button(i: usize) -> impl Bundle {
    let (n, key, ..) = MAP_SIZES[i];
    button(UiAction::MapSize(n), format!("{} {n}x{n}", t(key)), 112.0)
}

/// Recommended specs for the chosen map size, under the size buttons.
fn update_map_specs(size: Res<MapSize>, mut q: Query<&mut Text, With<MapSpecsText>>) {
    let (cores, ram, gpu) = MAP_SIZES
        .iter()
        .find(|m| m.0 >= size.0)
        .or(MAP_SIZES.last())
        .map(|m| (m.2, m.3, m.4))
        .unwrap_or((4, 8, true));
    for mut text in &mut q {
        let line = tf(
            "map-specs",
            &targs! {
                "cores" => cores as i64,
                "ram" => ram as i64,
                "gpu" => t(if gpu { "map-gpu-dedicated" } else { "map-gpu-integrated" }),
            },
        );
        let full = format!("{line}\n{}", t("map-specs-note"));
        if text.0 != full {
            text.0 = full;
        }
    }
}

fn start_button(start: Start) -> impl Bundle {
    button(UiAction::Start(start), i18n::start_label(start), 112.0)
}

fn spawn_hud(
    mut commands: Commands,
    sim: Res<SimRes>,
    old: Query<Entity, With<HudRoot>>,
    filter: Res<CodexFilter>,
    mut cam: ResMut<OrbitCam>,
) {
    // Rebuilt (for example after a language change) rather than entered fresh: leave the
    // camera where the player put it.
    let rebuilt = !old.is_empty();
    for e in &old {
        commands.entity(e).despawn();
    }
    // Glide the camera to where the chosen branch lives.
    let w = &sim.0.world;
    let col = match filter.0 {
        Branch::Vents => w.ridge_column(),
        Branch::Seeps => w.seeps.get(1).copied().unwrap_or(0),
        Branch::OpenOcean => w.col_index(w.width / 3, w.height / 2),
        Branch::Kelp => w.col_index(1, w.height / 3),
        Branch::Reef => w.col_index(
            (w.width as f64 * 0.78) as usize,
            (w.height as f64 * 0.84) as usize,
        ),
    };
    let c = col_center(w, col);
    if !rebuilt {
        cam.target = Some(Vec3::new(
            c.x,
            depth_to_y(w.columns[col].depth.min(1500.0)) * 0.5,
            c.z,
        ));
    }
    // Olympus's challenges, top left.
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP_BAR + 6.0),
                left: px(6),
                width: px(GOALS_W),
                height: px(GOALS_H),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(8)),
                row_gap: px(4),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|p| {
            p.spawn((Text::new(t("hud-challenges")), font(15.0), TextColor(INK)));
            p.spawn((
                GoalsText,
                Text::new(""),
                font(12.0),
                i18n::layout(),
                TextColor(QUIET),
            ));
        });
    // Top bar.
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: px(TOP_BAR),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(12)),
            column_gap: px(8),
            ..default()
        },
        BackgroundColor(BG),
        children![
            (
                TopText,
                Text::new(""),
                font(15.0),
                i18n::layout(),
                TextColor(INK),
                Node {
                    flex_grow: 1.0,
                    ..default()
                }
            ),
            button(UiAction::Pause, t("btn-pause"), 70.0),
            button(
                UiAction::Speed(1.0),
                tf("speed-mult", &targs! { "mult" => 1 }),
                44.0
            ),
            button(
                UiAction::Speed(3.0),
                tf("speed-mult", &targs! { "mult" => 3 }),
                44.0
            ),
            button(
                UiAction::Speed(10.0),
                tf("speed-mult", &targs! { "mult" => 10 }),
                50.0
            ),
            button(
                UiAction::Speed(30.0),
                tf("speed-mult", &targs! { "mult" => 30 }),
                50.0
            ),
            button(UiAction::Overlay, t("btn-overlay"), 90.0),
            button(UiAction::SliceUp, t("btn-shallower"), 100.0),
            button(UiAction::SliceDown, t("btn-deeper"), 80.0),
            crate::settings::settings_button(SettingsAction::Open, t("settings-open"), 90.0),
        ],
    ));
    // Power bar.
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                left: px(0),
                width: px(POWER_BAR_W),
                height: px(POWER_BAR_H),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                align_content: AlignContent::Center,
                padding: UiRect::axes(px(12), px(6)),
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|bar| {
            // Locked powers stay hidden until they unlock (see `update_powers`).
            for p in Power::ALL {
                bar.spawn(sized_button(UiAction::Power(p), "", 156.0, 12.0, 30.0));
            }
        });
    // Right panel.
    let panel = commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP_BAR),
                right: px(0),
                width: px(PANEL_W),
                bottom: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10)),
                row_gap: px(8),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .id();
    commands.entity(panel).with_children(|p| {
        p.spawn((Text::new(t("hud-feed")), font(15.0), TextColor(INK)));
        p.spawn(Node {
            height: px(170),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|c| {
            c.spawn((
                FeedText,
                Text::new(""),
                font(13.0),
                i18n::layout(),
                TextColor(QUIET),
            ));
        });
        p.spawn(Node {
            height: px(170),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|c| {
            c.spawn((
                InfoText,
                Text::new(""),
                font(13.0),
                i18n::layout(),
                TextColor(INK),
            ));
        });
        p.spawn((
            ChartBox,
            Node {
                height: px(50),
                align_items: AlignItems::FlexEnd,
                column_gap: px(2),
                ..default()
            },
        ))
        .with_children(|c| {
            for i in 0..20 {
                c.spawn((
                    ChartBar(i),
                    Node {
                        width: px(14),
                        height: px(0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.35, 0.75, 0.6)),
                ));
            }
        });
        p.spawn(Node {
            column_gap: px(4),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|c| {
            c.spawn((Text::new(t("hud-codex")), font(15.0), TextColor(INK)));
            for b in Branch::ALL {
                c.spawn(sized_button(
                    UiAction::CodexTab(b),
                    i18n::branch_tab(b),
                    62.0,
                    11.0,
                    22.0,
                ));
            }
        });
        p.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(3),
            ..default()
        })
        .with_children(|c| {
            for (i, _) in sim.0.data.species.iter().enumerate() {
                c.spawn(sized_button(UiAction::Codex(i), "", 122.0, 12.0, 24.0));
            }
        });
    });
}

fn button_colors(
    targeting: Res<Targeting>,
    selection: Res<Selection>,
    filter: Res<CodexFilter>,
    map_size: Res<MapSize>,
    mut q: Query<(&Hovered, Has<Pressed>, &UiAction, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, action, mut bg) in &mut q {
        let active = match action {
            UiAction::Power(p) => targeting.0 == Some(*p),
            UiAction::Codex(s) => selection.species == Some(*s),
            UiAction::CodexTab(b) => filter.0 == *b,
            UiAction::MapSize(n) => map_size.0 == *n,
            _ => false,
        };
        bg.0 = if pressed {
            BTN_PRESS
        } else if active {
            BTN_ACTIVE
        } else if hovered.get() {
            BTN_HOVER
        } else {
            BTN
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn on_activate(
    ev: On<Activate>,
    actions: Query<&UiAction>,
    mut commands: Commands,
    mut speed: ResMut<Speed>,
    mut targeting: ResMut<Targeting>,
    mut selection: ResMut<Selection>,
    mut overlay: ResMut<Overlay>,
    mut slice: ResMut<DepthSlice>,
    mut lang: ResMut<CurrentLang>,
    mut settings: ResMut<Settings>,
) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    match *action {
        UiAction::Start(start) => {
            commands.insert_resource(NewGame(Some(start)));
            commands.insert_resource(CodexFilter(match start {
                Start::Vents => Branch::Vents,
                Start::OpenOcean => Branch::OpenOcean,
                Start::Kelp => Branch::Kelp,
                Start::Seeps => Branch::Seeps,
                Start::Reef => Branch::Reef,
            }));
        }
        UiAction::MapSize(n) => commands.insert_resource(MapSize(n)),
        UiAction::Continue => commands.insert_resource(NewGame(None)),
        UiAction::Lang(l) => {
            if lang.0 != l {
                i18n::choose_language(l, &mut lang, &mut settings);
            }
        }
        UiAction::CodexTab(b) => commands.insert_resource(CodexFilter(b)),
        UiAction::Speed(m) => speed.set(m),
        UiAction::Pause => speed.toggle_pause(),
        UiAction::Power(p) => {
            targeting.0 = if targeting.0 == Some(p) {
                None
            } else {
                Some(p)
            };
        }
        UiAction::Codex(s) => {
            selection.species = if selection.species == Some(s) {
                None
            } else {
                Some(s)
            };
            if selection.species.is_some() && *overlay == Overlay::None {
                *overlay = Overlay::Species;
            }
        }
        UiAction::Overlay => *overlay = overlay.next(),
        UiAction::SliceUp => slice.0 = slice.0.saturating_sub(1),
        UiAction::SliceDown => slice.0 = (slice.0 + 1).min(3),
    }
}

fn power_keys(controls: Controls, sim: Res<SimRes>, mut targeting: ResMut<Targeting>) {
    // Esc (cancel aiming) is handled with the settings screen's Esc in settings.rs.
    for p in Power::ALL {
        if sim.0.is_unlocked(p) && controls.just_pressed(Action::power(p.index())) {
            targeting.0 = if targeting.0 == Some(p) {
                None
            } else {
                Some(p)
            };
        }
    }
}

fn world_click(
    controls: Controls,
    pointer: Res<Pointer>,
    mut targeting: ResMut<Targeting>,
    mut selection: ResMut<Selection>,
    mut sim: ResMut<SimRes>,
    mut feed: ResMut<Feed>,
) {
    if !controls.mouse_just_pressed(MouseButton::Left) {
        return;
    }
    let Some(col) = pointer.hovered_col else {
        return;
    };
    match targeting.0 {
        Some(power) => match sim.0.queue(Command { power, col }) {
            Ok(()) => {
                if !controls.key_pressed(KeyCode::ShiftLeft)
                    && !controls.key_pressed(KeyCode::ShiftRight)
                {
                    targeting.0 = None;
                }
            }
            Err(e) => feed.push(
                tf("cant-do", &targs! { "reason" => i18n::command_error(&e) }),
                None,
            ),
        },
        None => selection.col = Some(col),
    }
}

/// What a power does, shown while aiming it or hovering its button.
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

pub(crate) fn power_name(p: Power) -> String {
    i18n::power_name(p)
}

fn update_top(
    sim: Res<SimRes>,
    speed: Res<Speed>,
    overlay: Res<Overlay>,
    slice: Res<DepthSlice>,
    targeting: Res<Targeting>,
    mut q: Query<&mut Text, With<TopText>>,
) {
    let s = &sim.0;
    let speed_txt = if speed.multiplier == 0.0 {
        t("top-paused")
    } else {
        tf("speed-mult", &targs! { "mult" => speed.multiplier as f64 })
    };
    let band = t([
        "view-surface",
        "view-twilight",
        "view-midnight",
        "view-abyss",
    ][slice.0.min(3)]);
    let mut text = tf(
        "top-status",
        &targs! {
            "glory" => s.glory.floor() as i64,
            "season" => i18n::season(s.season()),
            "year" => s.year() as i64,
            "speed" => speed_txt,
            "overlay" => overlay.label(),
            "band" => band,
            "settled" => s.established_count() as i64,
            "total" => s.data.species.len() as i64,
        },
    );
    text.push_str("   |   ");
    text.push_str(&t(match s.moon_phase() {
        MoonPhase::New => "moon-new",
        MoonPhase::Waxing => "moon-waxing",
        MoonPhase::Full => "moon-full",
        MoonPhase::Waning => "moon-waning",
    }));
    if let Some(p) = targeting.0 {
        text.push_str("   |   ");
        text.push_str(&tf("top-aiming", &targs! { "power" => power_name(p) }));
    }
    for mut t in &mut q {
        if **t != text {
            **t = text.clone();
        }
    }
}

fn update_powers(
    sim: Res<SimRes>,
    settings: Res<Settings>,
    mut buttons: Query<(&UiAction, &Children, &mut Node)>,
    mut labels: Query<&mut Text, With<ButtonLabel>>,
) {
    let s = &sim.0;
    for (action, children, mut node) in &mut buttons {
        let UiAction::Power(p) = action else { continue };
        let display = if s.is_unlocked(*p) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let cd = s.cooldowns[p.index()];
        let key = settings.bindings.label(Action::power(p.index()));
        let args = targs! {
            "key" => key,
            "name" => power_name(*p),
            "cost" => s.power_cost(*p).round() as i64,
            "weeks" => cd as i64,
        };
        let txt = if cd > 0 {
            tf("power-button-cooldown", &args)
        } else {
            tf("power-button", &args)
        };
        if let Some(&child) = children.first()
            && let Ok(mut t) = labels.get_mut(child)
            && **t != txt
        {
            **t = txt;
        }
    }
}

#[derive(Component)]
struct GoalsText;

fn update_goals(sim: Res<SimRes>, mut q: Query<&mut Text, With<GoalsText>>) {
    let s = &sim.0;
    let active = s.active_goals();
    let text = if active.is_empty() {
        t("goals-all-done")
    } else {
        active
            .iter()
            .map(|&g| {
                let d = &s.data.goals[g];
                tf(
                    "goal-line",
                    &targs! {
                        "title" => i18n::goal_title(d),
                        "reward" => d.reward.round() as i64,
                        "text" => i18n::goal_text(d),
                    },
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    for mut t in &mut q {
        if **t != text {
            **t = text.clone();
        }
    }
}

fn update_feed(feed: Res<Feed>, mut q: Query<&mut Text, With<FeedText>>) {
    if !feed.is_changed() {
        return;
    }
    let lines: Vec<&str> = feed
        .lines
        .iter()
        .rev()
        .take(6)
        .map(|l| l.text.as_str())
        .collect();
    for mut t in &mut q {
        **t = lines.join("\n");
    }
}

fn state_label(state: SpeciesState) -> String {
    t(match state {
        SpeciesState::Locked => "state-locked",
        SpeciesState::Eligible => "state-eligible",
        SpeciesState::Establishing { .. } => "state-establishing",
        SpeciesState::Established => "state-established",
        SpeciesState::Cooldown { .. } => "state-cooldown",
    })
}

fn update_codex(
    sim: Res<SimRes>,
    filter: Res<CodexFilter>,
    mut buttons: Query<(&UiAction, &Children, &mut Node)>,
    mut labels: Query<&mut Text, With<ButtonLabel>>,
) {
    let s = &sim.0;
    for (action, children, mut node) in &mut buttons {
        let UiAction::Codex(i) = action else { continue };
        let def = &s.data.species[*i];
        let display = if def.branch == filter.0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let mark = match s.rules[*i].state {
            SpeciesState::Established => "#",
            SpeciesState::Establishing { .. } => "+",
            SpeciesState::Eligible => "?",
            SpeciesState::Cooldown { .. } => "x",
            SpeciesState::Locked => ".",
        };
        let txt = tf(
            "codex-entry",
            &targs! { "mark" => mark, "tier" => def.tier as i64, "name" => i18n::species_name(def) },
        );
        if let Some(&child) = children.first()
            && let Ok(mut t) = labels.get_mut(child)
            && **t != txt
        {
            **t = txt;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_info(
    sim: Res<SimRes>,
    selection: Res<Selection>,
    pointer: Res<Pointer>,
    mut cam: ResMut<OrbitCam>,
    controls: Controls,
    mut text: Query<&mut Text, With<InfoText>>,
    mut bars: Query<(&ChartBar, &mut Node)>,
    targeting: Res<Targeting>,
    power_buttons: Query<(&UiAction, &Hovered)>,
) {
    let s = &sim.0;
    let mut out = String::new();
    let hovered_power = power_buttons.iter().find_map(|(a, h)| match a {
        UiAction::Power(p) if h.get() => Some(*p),
        _ => None,
    });
    if let Some(p) = hovered_power.or(targeting.0) {
        out.push_str(&power_help(p));
        out.push_str("\n\n");
    }
    let mut history: Vec<f64> = Vec::new();
    if let Some(sp) = selection.species {
        let def = &s.data.species[sp];
        let r = &s.rules[sp];
        let diet: Vec<String> = def
            .diet
            .iter()
            .map(|d| {
                s.species_index(&d.food)
                    .map(|j| i18n::species_name(&s.data.species[j]))
                    .unwrap_or_else(|| d.food.clone())
            })
            .collect();
        let eaten_by: Vec<String> = s
            .data
            .species
            .iter()
            .filter(|o| o.diet.iter().any(|d| d.food == def.id))
            .map(i18n::species_name)
            .collect();
        let food = match def.role {
            Role::Producer => tf(
                "food-producer",
                &targs! { "energy" => i18n::energy(def.energy.unwrap_or(sim::Energy::Light)) },
            ),
            Role::SymbiontHost => t("food-symbiont"),
            Role::Consumer => i18n::list(&diet),
        };
        let progress = match r.state {
            SpeciesState::Eligible => {
                let (supply, _) = s.food_supply_at(sp);
                let tier = (def.tier as usize).min(4);
                let needed = s.data.world.attraction_multiple
                    * s.data.world.tier_attraction_multiple[tier]
                    * s.founder_needs(sp);
                let percent = if supply.is_finite() {
                    (supply / needed.max(1e-9) * 100.0).min(999.0)
                } else {
                    100.0
                };
                tf(
                    "info-scouts",
                    &targs! {
                        "count" => r.attraction_count as i64,
                        "needed" => s.attraction_needed(sp) as i64,
                        "percent" => percent.round() as i64,
                    },
                ) + "\n"
            }
            SpeciesState::Establishing { seasons_ok } => {
                tf(
                    "info-settling",
                    &targs! {
                        "count" => seasons_ok as i64,
                        "needed" => def.establish_seasons as i64,
                        "mvp" => def.mvp.round() as i64,
                    },
                ) + "\n"
            }
            _ => String::new(),
        };
        let bands: Vec<String> = def.bands.iter().map(|b| i18n::band(*b)).collect();
        let vent = match def.needs_vent_within {
            Some(0) => t("info-on-vent"),
            Some(r) => tf("info-near-vent", &targs! { "zones" => r as i64 }),
            None => String::new(),
        };
        let lines = [
            tf(
                "info-species-header",
                &targs! {
                    "name" => i18n::species_name(def),
                    "tier" => def.tier as i64,
                    "branch" => i18n::branch(def.branch),
                    "state" => state_label(r.state),
                },
            ),
            tf(
                "info-biomass",
                &targs! {
                    "biomass" => format!("{:.1}", s.world.total(sp)),
                    "mvp" => def.mvp.round() as i64,
                },
            ),
            progress + &tf("info-eats", &targs! { "food" => food }),
            tf(
                "info-eaten-by",
                &targs! {
                    "eaters" => if eaten_by.is_empty() {
                        t("info-nobody-yet")
                    } else {
                        i18n::list(&eaten_by)
                    },
                },
            ),
            tf(
                "info-lives-in",
                &targs! {
                    "bands" => i18n::list(&bands),
                    "low" => def.temp_range.0.round() as i64,
                    "high" => def.temp_range.1.round() as i64,
                },
            ) + &vent,
            tf("info-fact", &targs! { "fact" => i18n::species_fact(def) }),
        ];
        for line in lines {
            out.push_str(&line);
            out.push('\n');
        }
        history = r.history.clone();
    }
    let col = pointer.hovered_col.or(selection.col);
    if let Some(col) = col {
        let w = &s.world;
        let depth = w.columns[col].depth;
        let (x, y) = w.col_xy(col);
        out.push('\n');
        out.push_str(&tf(
            "zone-header",
            &targs! { "x" => x as i64, "y" => y as i64, "depth" => depth.round() as i64 },
        ));
        if w.vents.iter().any(|v| v.col == col && v.active) {
            out.push_str(&t("zone-active-vent"));
        }
        out.push('\n');
        for slot in 0..SLOTS {
            let cell = World::cell_index(col, slot);
            let env = &w.cells[cell];
            if !env.exists {
                continue;
            }
            let mut pops: Vec<(f64, String)> = (0..w.n_species)
                .map(|sp| (w.pop(cell, sp), sp))
                .filter(|p| p.0 > 0.05)
                .map(|(b, sp)| (b, i18n::species_name(&s.data.species[sp])))
                .collect();
            pops.sort_by(|a, b| b.0.total_cmp(&a.0));
            let life: Vec<String> = pops
                .iter()
                .take(3)
                .map(|(b, n)| format!("{n} {b:.0}"))
                .collect();
            let methane = if env.methane > 0.05 {
                format!(", CH4 {:.1}", env.methane)
            } else {
                String::new()
            };
            out.push_str(&tf(
                "zone-layer",
                &targs! {
                    "band" => i18n::band(Band::from_index(slot)),
                    "temp" => env.temperature.round() as i64,
                    "n" => format!("{:.1}", env.nitrate),
                    "fe" => format!("{:.2}", env.iron),
                    "si" => format!("{:.1}", env.silica),
                    "h2s" => format!("{:.1}", env.sulfide),
                    "methane" => methane,
                    "life" => if life.is_empty() { t("zone-empty") } else { i18n::list(&life) },
                },
            ));
            out.push('\n');
        }
        if controls.just_pressed(Action::CenterZone) {
            let c = col_center(w, col);
            cam.target = Some(Vec3::new(c.x, depth_to_y(depth) * 0.5, c.z));
        }
    }
    if out.is_empty() {
        out = t("info-help");
    }
    for mut t in &mut text {
        if **t != out {
            **t = out.clone();
        }
    }
    let max = history.iter().cloned().fold(0.0, f64::max).max(1e-9);
    let offset = 20usize.saturating_sub(history.len());
    for (bar, mut node) in &mut bars {
        let v = if bar.0 >= offset {
            history[bar.0 - offset]
        } else {
            0.0
        };
        node.height = px((v / max * 50.0) as f32);
    }
}
