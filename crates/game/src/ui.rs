//! Menu, top bar, power bar, Triton's feed, codex, species page and cell inspector.

use crate::AppState;
use crate::camera::OrbitCam;
use crate::settings::{Action, Controls, ControlsHint, Settings, SettingsAction};
use crate::sim_plugin::{Feed, NewGame, SimRes, Speed};
use crate::view::{DepthSlice, Overlay, Pointer, Selection, col_center, depth_to_y};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use sim::{Band, Branch, Command, Power, Role, SLOTS, SpeciesState, Start, World};

const TOP_BAR: f32 = 44.0;
const PANEL_W: f32 = 400.0;
const POWER_BAR_H: f32 = 70.0;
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
    Continue,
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
            .add_systems(OnExit(AppState::Menu), despawn::<MenuRoot>)
            .add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(Update, button_colors)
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

pub(crate) fn font(size: f32) -> TextFont {
    TextFont {
        font_size: FontSize::Px(size),
        ..default()
    }
}

fn button(action: UiAction, label: &str, width: f32) -> impl Bundle {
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
            Text::new(label.into()),
            font(size),
            TextColor(INK)
        )],
    )
}

fn spawn_menu(mut commands: Commands, settings: Res<Settings>) {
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
                (Text::new("POSEIDON"), font(48.0), TextColor(INK)),
                (
                    Text::new(
                        "The sea is empty and Olympus is laughing. You can't command a single \
                         fish, but you can shake the seafloor, stir the currents and seed the \
                         water. Build the conditions, and life will come."
                    ),
                    font(17.0),
                    TextColor(QUIET),
                ),
                (
                    Node {
                        column_gap: px(10),
                        ..default()
                    },
                    children![
                        button(UiAction::Start(Start::Vents), "Vents", 112.0),
                        button(UiAction::Start(Start::Seeps), "Cold seeps", 112.0),
                        button(UiAction::Start(Start::OpenOcean), "Open ocean", 112.0),
                        button(UiAction::Start(Start::Kelp), "Kelp forest", 112.0),
                        button(UiAction::Start(Start::Reef), "Coral reef", 112.0),
                    ]
                ),
                crate::settings::settings_button(
                    SettingsAction::Open,
                    crate::settings::text("settings-open"),
                    160.0
                ),
                (
                    ControlsHint,
                    Text::new(crate::settings::controls_hint(&settings)),
                    font(13.0),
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
            children![button(
                UiAction::Continue,
                "Continue where you left off",
                300.0
            )],
        ));
    }
}

fn spawn_hud(
    mut commands: Commands,
    sim: Res<SimRes>,
    old: Query<Entity, With<HudRoot>>,
    filter: Res<CodexFilter>,
    mut cam: ResMut<OrbitCam>,
) {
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
    cam.target = Some(Vec3::new(
        c.x,
        depth_to_y(w.columns[col].depth.min(1500.0)) * 0.5,
        c.z,
    ));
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
            p.spawn((
                Text::new("Olympus's challenges"),
                font(15.0),
                TextColor(INK),
            ));
            p.spawn((GoalsText, Text::new(""), font(12.0), TextColor(QUIET)));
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
                TextColor(INK),
                Node {
                    flex_grow: 1.0,
                    ..default()
                }
            ),
            button(UiAction::Pause, "Pause", 70.0),
            button(UiAction::Speed(1.0), "1x", 44.0),
            button(UiAction::Speed(3.0), "3x", 44.0),
            button(UiAction::Speed(10.0), "10x", 50.0),
            button(UiAction::Speed(30.0), "30x", 50.0),
            button(UiAction::Overlay, "Overlay", 90.0),
            button(UiAction::SliceUp, "Shallower", 100.0),
            button(UiAction::SliceDown, "Deeper", 80.0),
            crate::settings::settings_button(
                SettingsAction::Open,
                crate::settings::text("settings-open"),
                90.0
            ),
        ],
    ));
    // Power bar.
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(0),
            left: px(0),
            width: px(POWER_BAR_W),
            height: px(POWER_BAR_H),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(12)),
            column_gap: px(10),
            ..default()
        },
        BackgroundColor(BG),
        children![
            button(UiAction::Power(Power::EarthShake), "", 196.0),
            button(UiAction::Power(Power::StirCurrents), "", 196.0),
            button(UiAction::Power(Power::SeedWaters), "", 196.0),
            button(UiAction::Power(Power::RaiseSeabed), "", 196.0),
        ],
    ));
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
        p.spawn((Text::new("Triton's feed"), font(15.0), TextColor(INK)));
        p.spawn(Node {
            height: px(170),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|c| {
            c.spawn((FeedText, Text::new(""), font(13.0), TextColor(QUIET)));
        });
        p.spawn(Node {
            height: px(170),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|c| {
            c.spawn((InfoText, Text::new(""), font(13.0), TextColor(INK)));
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
            c.spawn((Text::new("Codex"), font(15.0), TextColor(INK)));
            for b in Branch::ALL {
                let label = match b {
                    Branch::Vents => "Vents",
                    Branch::Seeps => "Seeps",
                    Branch::OpenOcean => "Open ocean",
                    Branch::Kelp => "Kelp",
                    Branch::Reef => "Reef",
                };
                c.spawn(sized_button(UiAction::CodexTab(b), label, 62.0, 11.0, 22.0));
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
    mut q: Query<(&Hovered, Has<Pressed>, &UiAction, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, action, mut bg) in &mut q {
        let active = match action {
            UiAction::Power(p) => targeting.0 == Some(*p),
            UiAction::Codex(s) => selection.species == Some(*s),
            UiAction::CodexTab(b) => filter.0 == *b,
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
        UiAction::Continue => commands.insert_resource(NewGame(None)),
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

fn power_keys(controls: Controls, mut targeting: ResMut<Targeting>) {
    // Esc (cancel aiming) is handled with the settings screen's Esc in settings.rs.
    for p in [
        Power::EarthShake,
        Power::StirCurrents,
        Power::SeedWaters,
        Power::RaiseSeabed,
    ] {
        if controls.just_pressed(Action::power(p.index())) {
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
            Err(e) => feed.push(format!("Triton: Can't do that, lord. {e}."), None),
        },
        None => selection.col = Some(col),
    }
}

/// What a power does, shown while aiming it or hovering its button.
fn power_help(p: Power) -> &'static str {
    match p {
        Power::EarthShake => {
            "Earth-shake: raise the seafloor and crack open a hydrothermal vent, or seal one by \
             aiming at it. Vents feed chemosynthetic life for decades, then fade. Real vents \
             cluster along mid-ocean ridges, so try near the ridge. Shake a pale mound on the \
             western slope instead to wake a cold seep: slow methane that never runs out."
        }
        Power::StirCurrents => {
            "Stir the currents: boost upwelling in a 5x5 patch for two seasons. Cold, rich deep \
             water rises to the light, and plankton follow. On the shallow coast it feeds the kelp."
        }
        Power::SeedWaters => {
            "Seed the waters: sprinkle iron and silica, like volcanic ash or desert dust, on a 3x3 \
             patch. Diatoms need both, and iron is the missing ingredient in much of the real ocean."
        }
        Power::RaiseSeabed => {
            "Raise the seabed: lift the seafloor to half its depth (neighbors by a quarter). \
             Expensive, but it makes new shallows where kelp, coral and otters can move in. \
             Shallow banks are some of the richest fishing grounds on Earth."
        }
    }
}

fn power_name(p: Power) -> &'static str {
    match p {
        Power::EarthShake => "Earth-shake",
        Power::StirCurrents => "Stir the currents",
        Power::SeedWaters => "Seed the waters",
        Power::RaiseSeabed => "Raise the seabed",
    }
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
        "PAUSED".to_string()
    } else {
        format!("{}x", speed.multiplier)
    };
    let band = ["surface", "twilight", "midnight", "abyss"][slice.0.min(3)];
    let aim = match targeting.0 {
        Some(p) => format!(
            "   |   Aiming {}: click a column (Esc cancels)",
            power_name(p)
        ),
        None => String::new(),
    };
    for mut t in &mut q {
        **t = format!(
            "Glory {:.0}   |   {:?}, year {}   |   {}   |   Overlay: {}   |   View from: {}   |   Established {}/{}{}",
            s.glory,
            s.season(),
            s.year(),
            speed_txt,
            overlay.label(),
            band,
            s.established_count(),
            s.data.species.len(),
            aim
        );
    }
}

fn update_powers(
    sim: Res<SimRes>,
    settings: Res<Settings>,
    buttons: Query<(&UiAction, &Children)>,
    mut labels: Query<&mut Text, With<ButtonLabel>>,
) {
    let s = &sim.0;
    for (action, children) in &buttons {
        let UiAction::Power(p) = action else { continue };
        let cd = s.cooldowns[p.index()];
        let key = settings.bindings.label(Action::power(p.index()));
        let txt = if cd > 0 {
            format!(
                "{key} {} ({:.0})\nready in {cd} weeks",
                power_name(*p),
                s.power_cost(*p)
            )
        } else {
            format!("{key} {} ({:.0} Glory)", power_name(*p), s.power_cost(*p))
        };
        if let Some(&child) = children.first()
            && let Ok(mut t) = labels.get_mut(child)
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
        "All challenges done. Olympus is out of ideas, and frankly a bit jealous.".to_string()
    } else {
        active
            .iter()
            .map(|&g| {
                let d = &s.data.goals[g];
                format!("* {} (+{:.0}): {}", d.title, d.reward, d.text)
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

fn state_label(state: SpeciesState) -> &'static str {
    match state {
        SpeciesState::Locked => "locked",
        SpeciesState::Eligible => "could arrive",
        SpeciesState::Establishing { .. } => "settling in",
        SpeciesState::Established => "established",
        SpeciesState::Cooldown { .. } => "left, may return",
    }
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
        let txt = format!("{mark} T{} {}", def.tier, def.name);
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
        out.push_str(power_help(p));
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
                    .map(|j| s.data.species[j].name.clone())
                    .unwrap_or_else(|| d.food.clone())
            })
            .collect();
        let eaten_by: Vec<&str> = s
            .data
            .species
            .iter()
            .filter(|o| o.diet.iter().any(|d| d.food == def.id))
            .map(|o| o.name.as_str())
            .collect();
        let food = match def.role {
            Role::Producer => format!(
                "{:?} plus nutrients",
                def.energy.unwrap_or(sim::Energy::Light)
            ),
            Role::SymbiontHost => "sulfide, through bacteria living inside it".into(),
            Role::Consumer => diet.join(", "),
        };
        let progress = match r.state {
            SpeciesState::Eligible => {
                let (supply, _) = s.food_supply_at(sp);
                let tier = (def.tier as usize).min(4);
                let needed = s.data.world.attraction_multiple
                    * s.data.world.tier_attraction_multiple[tier]
                    * s.founder_needs(sp);
                format!(
                    "Scouts: {} of {} good seasons. Best patch has {:.0}% of the food they want.\n",
                    r.attraction_count,
                    s.attraction_needed(sp),
                    if supply.is_finite() {
                        (supply / needed.max(1e-9) * 100.0).min(999.0)
                    } else {
                        100.0
                    }
                )
            }
            SpeciesState::Establishing { seasons_ok } => format!(
                "Settling in: {} of {} seasons above {:.0}.\n",
                seasons_ok, def.establish_seasons, def.mvp
            ),
            _ => String::new(),
        };
        out.push_str(&format!(
            "{} (tier {}, {}): {}\nBiomass {:.1} (needs {:.0} to stay)\n{}Eats: {}\nEaten by: {}\nLives in: {:?}, {:.0} to {:.0} C{}\nActually true: {}\n",
            def.name,
            def.tier,
            def.branch.label(),
            state_label(r.state),
            s.world.total(sp),
            def.mvp,
            progress,
            food,
            if eaten_by.is_empty() { "nobody yet".into() } else { eaten_by.join(", ") },
            def.bands,
            def.temp_range.0,
            def.temp_range.1,
            match def.needs_vent_within {
                Some(0) => ", on a vent".to_string(),
                Some(r) => format!(", within {r} zones of a vent"),
                None => String::new(),
            },
            def.fact
        ));
        history = r.history.clone();
    }
    let col = pointer.hovered_col.or(selection.col);
    if let Some(col) = col {
        let w = &s.world;
        let depth = w.columns[col].depth;
        out.push_str(&format!(
            "\nZone {:?}, depth {:.0} m{}\n",
            w.col_xy(col),
            depth,
            if w.vents.iter().any(|v| v.col == col && v.active) {
                ", ACTIVE VENT"
            } else {
                ""
            }
        ));
        for slot in 0..SLOTS {
            let cell = World::cell_index(col, slot);
            let env = &w.cells[cell];
            if !env.exists {
                continue;
            }
            let mut pops: Vec<(f64, &str)> = (0..w.n_species)
                .map(|sp| (w.pop(cell, sp), s.data.species[sp].name.as_str()))
                .filter(|p| p.0 > 0.05)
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
            out.push_str(&format!(
                "{:?}: {:.0} C, N {:.1}, Fe {:.2}, Si {:.1}, H2S {:.1}{methane}. {}\n",
                Band::from_index(slot),
                env.temperature,
                env.nitrate,
                env.iron,
                env.silica,
                env.sulfide,
                if life.is_empty() {
                    "empty".into()
                } else {
                    life.join(", ")
                }
            ));
        }
        if controls.just_pressed(Action::CenterZone) {
            let c = col_center(w, col);
            cam.target = Some(Vec3::new(c.x, depth_to_y(depth) * 0.5, c.z));
        }
    }
    if out.is_empty() {
        out = "Hover a zone to inspect it, or pick a species below.\n\nCodex marks: # settled, + settling in, ? could arrive, x left (may return), . locked.".into();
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
