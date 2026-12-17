//! The game's interface: main menu, HUD, Triton's tutorial and log, the zone and species
//! drawer, and the codex.
//!
//! Layout (see the design mockups): a top bar of status chips and controls; on the left the
//! next challenge and Triton's log; the power bar along the bottom with Triton's guide above
//! it; the drawer on the right. Each part lives in its own module and rebuilds its contents
//! when the state it shows changes.

pub mod theme;

pub mod achievements;
mod codex;
mod credits;
mod drawer;
mod game_menu;
pub mod gazette;
mod guide;
pub mod hide;
pub mod hscroll;
pub(crate) mod hud;
pub mod layout;
pub mod layout_check;
mod log;
mod menu;
mod moment;
pub mod stats;
mod triumph;

use crate::AppState;
use crate::camera::OrbitCam;
use crate::i18n::font;
use crate::settings::{Action, Controls, Settings};
use crate::sim_plugin::{Feed, LogKind, MapSize, SimRes, SimWorker, Speed};
use crate::view::{DepthSlice, Overlay, Pointer, Selection, col_center, depth_to_y};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use sim::{Branch, Command, Power, SLOTS, Start};
use theme::{BlocksWorld, ButtonLook};

pub use game_menu::GameMenu;
pub use hud::{BOTTOM as HUD_BOTTOM, kind_color};
pub use menu::{MenuState, Page};

// Older flat button colours, still used by the settings screen's own buttons.
pub(crate) const BTN: Color = Color::srgba(0.55, 0.78, 1.0, 0.08);
pub(crate) const BTN_HOVER: Color = Color::srgba(0.31, 0.82, 0.773, 0.2);
pub(crate) const BTN_PRESS: Color = Color::srgba(0.31, 0.82, 0.773, 0.4);
pub(crate) const BTN_ACTIVE: Color = Color::srgba(0.949, 0.757, 0.306, 0.3);
pub(crate) const INK: Color = theme::INK;
pub(crate) const QUIET: Color = theme::QUIET;

/// The power being aimed, if any.
#[derive(Resource, Default)]
pub struct Targeting(pub Option<Power>);

/// On a touch screen a tap on the sea places the aimed power here instead of casting it; the
/// confirm button beside it casts it. Only counts while that power is still being aimed.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub at: Option<(Power, usize)>,
    /// The confirm button was pressed: cast it this frame.
    pub confirm: bool,
}

impl Placed {
    /// The zone the aimed power is placed on, if it is placed.
    pub fn col(&self, targeting: &Targeting) -> Option<usize> {
        self.at
            .filter(|(p, _)| targeting.0 == Some(*p))
            .map(|(_, c)| c)
    }
}

/// Is the cursor over the interface (so the 3D world should ignore it)?
#[derive(Resource, Default)]
pub struct UiHover(pub bool);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DrawerTab {
    #[default]
    Zone,
    Species,
}

/// What the interface is showing.
#[derive(Resource)]
pub struct UiState {
    pub drawer_open: bool,
    /// The left column (next challenge and Triton's log) is unfolded.
    pub log_open: bool,
    pub drawer_tab: DrawerTab,
    /// Which depth layers are unfolded in the zone view (sunlit .. seafloor).
    pub open_layers: [bool; SLOTS],
    pub log_filter: Option<LogKind>,
    /// On a short screen, the challenge card shows its description (it starts as one line).
    pub challenge_open: bool,
    pub codex_open: bool,
    pub codex_branch: Branch,
    /// The codex shows the Book of Pranks instead of a branch.
    pub codex_pranks: bool,
    pub layers_menu: bool,
    /// The branch this game started in.
    pub home: Branch,
}

impl Default for UiState {
    fn default() -> Self {
        let mut open_layers = [false; SLOTS];
        open_layers[0] = true;
        open_layers[SLOTS - 1] = true;
        UiState {
            drawer_open: true,
            log_open: true,
            drawer_tab: DrawerTab::Zone,
            open_layers,
            log_filter: None,
            challenge_open: false,
            codex_open: false,
            codex_branch: Branch::Vents,
            codex_pranks: false,
            layers_menu: false,
            home: Branch::Vents,
        }
    }
}

/// Everything a button in the game's interface can do.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum UiAction {
    /// Map size (zones per side) for the next new game.
    MapSize(usize),
    Speed(f32),
    /// Step to the next speed (the top bar's single speed button on a narrow screen).
    SpeedCycle,
    Pause,
    Power(Power),
    LayersMenu,
    SetOverlay(Overlay),
    Cutaway,
    OpenCodex,
    CloseCodex,
    CodexBranch(Branch),
    /// The Book of Pranks tab in the codex.
    CodexPranks,
    /// Pick a species: shows it in the drawer and the codex.
    Species(usize),
    ShowOnMap(usize),
    /// Show the Good home layer for a species.
    ShowFit(usize),
    DrawerToggle,
    /// Fold or unfold the left column.
    LogToggle,
    /// Hide the whole HUD until the next non-camera input.
    HideHud,
    DrawerTab(DrawerTab),
    ToggleLayer(usize),
    LogFilter(Option<LogKind>),
    /// Step to the next log filter (the one-chip filter on a short screen).
    LogFilterCycle,
    /// Show or hide the challenge's description (on a short screen).
    ChallengeToggle,
    /// Fly to a column (and pick it).
    ShowMe(usize),
    GuideNext,
    GuideSkip,
    /// Dismiss the endgame screen.
    CloseTriumph,
    OpenAchievements,
    CloseAchievements,
    /// Use the power placed on the sea (touch).
    CastPlaced,
    /// Stop aiming the placed power (touch).
    CancelPlaced,
    /// Resume after a key moment.
    CarryOn,
    /// Open the key moment settings.
    MomentSettings,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Targeting>()
            .init_resource::<Placed>()
            .init_resource::<UiHover>()
            .init_resource::<UiState>()
            .init_resource::<theme::Icons>()
            // After touch and the controller have moved the cursor for this frame: a finger
            // lands and presses in the same frame, so a hover read from the old cursor spot
            // would let the press through to the sea under a button.
            .add_systems(
                PreUpdate,
                ui_hover.after(bevy::picking::PickingSystems::ProcessInput),
            )
            .add_systems(Update, (button_colors, clear_species_overlay))
            .add_systems(
                Update,
                (power_keys, world_click, drag_placed)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), |mut p: ResMut<Placed>| {
                *p = Placed::default();
            })
            .add_observer(on_activate)
            .add_plugins((
                layout::LayoutPlugin,
                menu::MenuPlugin,
                hud::HudPlugin,
                log::LogPlugin,
                guide::GuidePlugin,
                drawer::DrawerPlugin,
                codex::CodexPlugin,
                triumph::TriumphPlugin,
                game_menu::GameMenuPlugin,
                achievements::AchievementsUiPlugin,
                hide::HidePlugin,
                hscroll::HScrollPlugin,
                moment::MomentCardPlugin,
                stats::StatsPlugin,
                gazette::GazettePlugin,
            ));
    }
}

/// Root of everything spawned for a game, removed on leaving it.
#[derive(Component)]
pub struct HudRoot;

/// Old-style flat button, kept for the settings screen.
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
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(BTN),
        children![(
            Text::new(label),
            font(size),
            TextLayout::justify(Justify::Center),
            TextColor(INK)
        )],
    )
}

pub(crate) fn despawn_all<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

/// The interface nodes that keep clicks off the 3D world.
pub type WorldBlockers<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static InheritedVisibility,
    ),
    With<BlocksWorld>,
>;

/// Is this point (physical pixels) on a node marked `BlocksWorld`?
pub fn blocks_world_at(nodes: &WorldBlockers, p: Vec2) -> bool {
    nodes
        .iter()
        .any(|(n, t, v)| v.get() && n.size().min_element() > 0.0 && n.contains_point(*t, p))
}

/// Track whether the cursor is over any node marked `BlocksWorld`.
fn ui_hover(windows: Query<&Window>, nodes: WorldBlockers, mut hover: ResMut<UiHover>) {
    let over = windows
        .iter()
        .next()
        .and_then(|w| w.physical_cursor_position())
        .is_some_and(|p| blocks_world_at(&nodes, p));
    if hover.0 != over {
        hover.0 = over;
    }
}

/// Is the active choice for this button the one it stands for?
#[allow(clippy::too_many_arguments)]
fn is_active(
    action: &UiAction,
    speed: &Speed,
    targeting: &Targeting,
    ui: &UiState,
    overlay: Overlay,
    slice: usize,
    selection: &Selection,
    map_size: usize,
) -> bool {
    match action {
        UiAction::MapSize(n) => map_size == *n,
        UiAction::Speed(m) => speed.multiplier == *m,
        UiAction::Pause => speed.multiplier == 0.0,
        UiAction::Power(p) => targeting.0 == Some(*p),
        UiAction::LayersMenu => ui.layers_menu || overlay != Overlay::None,
        UiAction::SetOverlay(o) => overlay == *o,
        UiAction::Cutaway => slice > 0,
        UiAction::CodexBranch(b) => !ui.codex_pranks && ui.codex_branch == *b,
        UiAction::CodexPranks => ui.codex_pranks,
        UiAction::Species(s) => selection.species == Some(*s),
        UiAction::DrawerTab(t) => ui.drawer_tab == *t,
        UiAction::LogFilter(f) => ui.log_filter == *f,
        _ => false,
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn button_colors(
    speed: Res<Speed>,
    targeting: Res<Targeting>,
    ui: Res<UiState>,
    overlay: Res<Overlay>,
    slice: Res<DepthSlice>,
    selection: Res<Selection>,
    map_size: Res<MapSize>,
    mut q: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ButtonLook,
            Option<&UiAction>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, look, action, mut bg, mut border) in &mut q {
        let active = action.is_some_and(|a| {
            is_active(
                a, &speed, &targeting, &ui, *overlay, slice.0, &selection, map_size.0,
            )
        });
        let c = if pressed {
            look.hover.with_alpha((look.hover.alpha() * 1.8).min(1.0))
        } else if hovered.get() && !(active && look.active.alpha() > 0.9) {
            look.hover
        } else if active {
            look.active
        } else {
            look.normal
        };
        if bg.0 != c {
            bg.0 = c;
        }
        let b = BorderColor::all(if active {
            look.border_active
        } else {
            look.border
        });
        if *border != b {
            *border = b;
        }
    }
}

/// Turning off the selected species also turns off its map overlay.
fn clear_species_overlay(selection: Res<Selection>, mut overlay: ResMut<Overlay>) {
    if selection.species.is_none() && overlay.needs_species() {
        *overlay = Overlay::None;
    }
}

pub fn home_branch(start: Start) -> Branch {
    match start {
        Start::Vents => Branch::Vents,
        Start::OpenOcean => Branch::OpenOcean,
        Start::Kelp => Branch::Kelp,
        Start::Seeps => Branch::Seeps,
        Start::Reef => Branch::Reef,
        Start::WhaleFall => Branch::WhaleFall,
        Start::Polar => Branch::Polar,
    }
}

/// Fly the camera to a column.
pub fn fly_to(cam: &mut OrbitCam, sim: &sim::Sim, col: usize) {
    let w = &sim.world;
    let c = col_center(w, col);
    cam.target = Some(Vec3::new(
        c.x,
        depth_to_y(w.columns[col].depth.min(1500.0)) * 0.5,
        c.z,
    ));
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
    mut ui: ResMut<UiState>,
    mut guide: ResMut<guide::Guide>,
    mut settings: ResMut<Settings>,
    mut cam: ResMut<OrbitCam>,
    sim: Option<Res<SimRes>>,
    mut party: ResMut<crate::profile::Celebration>,
    mut ach_open: ResMut<achievements::AchievementsOpen>,
    (mut placed, drag): (ResMut<Placed>, Res<hscroll::HScrollDrag>),
) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    // The press began a drag of a sideways-scrolling row (the codex tabs), not a click.
    if drag.moved {
        return;
    }
    match *action {
        UiAction::MapSize(n) => commands.insert_resource(MapSize(n)),
        UiAction::Speed(m) => speed.set(m),
        UiAction::SpeedCycle => {
            let now = if speed.multiplier > 0.0 {
                speed.multiplier
            } else {
                speed.last
            };
            let i = hud::SPEEDS.iter().position(|&m| m == now).unwrap_or(0);
            speed.set(hud::SPEEDS[(i + 1) % hud::SPEEDS.len()]);
        }
        UiAction::Pause => speed.toggle_pause(),
        UiAction::Power(p) => {
            targeting.0 = if targeting.0 == Some(p) {
                None
            } else {
                Some(p)
            };
        }
        UiAction::CastPlaced => placed.confirm = true,
        UiAction::CancelPlaced => {
            targeting.0 = None;
            *placed = Placed::default();
        }
        UiAction::LayersMenu => ui.layers_menu = !ui.layers_menu,
        UiAction::SetOverlay(o) => {
            *overlay = o;
            ui.layers_menu = false;
        }
        UiAction::Cutaway => slice.0 = (slice.0 + 1) % 4,
        UiAction::OpenCodex => {
            ui.codex_open = true;
            ui.layers_menu = false;
        }
        UiAction::CloseCodex => ui.codex_open = false,
        UiAction::CloseTriumph => party.0 = None,
        UiAction::OpenAchievements => ach_open.0 = true,
        UiAction::CloseAchievements => ach_open.0 = false,
        // Handled by the moment card.
        UiAction::CarryOn | UiAction::MomentSettings => {}
        UiAction::CodexBranch(b) => {
            ui.codex_branch = b;
            ui.codex_pranks = false;
        }
        UiAction::CodexPranks => ui.codex_pranks = true,
        UiAction::Species(s) => {
            selection.species = Some(s);
            ui.drawer_open = true;
            ui.drawer_tab = DrawerTab::Species;
            if let Some(sim) = &sim {
                ui.codex_branch = sim.0.data.species[s].branch;
                ui.codex_pranks = false;
            }
        }
        UiAction::ShowOnMap(s) => {
            selection.species = Some(s);
            *overlay = Overlay::Species;
            ui.codex_open = false;
        }
        UiAction::ShowFit(s) => {
            selection.species = Some(s);
            *overlay = Overlay::Fit;
            ui.codex_open = false;
        }
        UiAction::DrawerToggle => ui.drawer_open = !ui.drawer_open,
        UiAction::LogToggle => ui.log_open = !ui.log_open,
        // Handled in hide.rs.
        UiAction::HideHud => {}
        UiAction::DrawerTab(t) => ui.drawer_tab = t,
        UiAction::ToggleLayer(i) => {
            if let Some(open) = ui.open_layers.get_mut(i) {
                *open = !*open;
            }
        }
        UiAction::LogFilter(f) => ui.log_filter = f,
        UiAction::LogFilterCycle => {
            let i = log::FILTERS
                .iter()
                .position(|f| *f == ui.log_filter)
                .unwrap_or(0);
            ui.log_filter = log::FILTERS[(i + 1) % log::FILTERS.len()];
        }
        UiAction::ChallengeToggle => ui.challenge_open = !ui.challenge_open,
        UiAction::ShowMe(col) => {
            if let Some(sim) = &sim {
                fly_to(&mut cam, &sim.0, col);
            }
            selection.col = Some(col);
            ui.drawer_open = true;
            ui.drawer_tab = DrawerTab::Zone;
        }
        UiAction::GuideNext => guide.next(&mut settings),
        UiAction::GuideSkip => guide.finish(&mut settings),
    }
}

fn power_keys(
    controls: Controls,
    sim: Res<SimRes>,
    mut targeting: ResMut<Targeting>,
    mut ui: ResMut<UiState>,
    hidden: Res<hide::HudHidden>,
) {
    if hidden.blocks_input() {
        return;
    }
    // Esc (cancel aiming) is handled with the settings screen's Esc in settings.rs.
    if controls.just_pressed(Action::ToggleDrawer) {
        ui.drawer_open = !ui.drawer_open;
    }
    if controls.just_pressed(Action::Codex) {
        ui.codex_open = !ui.codex_open;
    }
    // Step through the unlocked powers (bumpers on a controller).
    let step = match (
        controls.just_pressed(Action::PrevPower),
        controls.just_pressed(Action::NextPower),
    ) {
        (true, false) => -1,
        (false, true) => 1,
        _ => 0,
    };
    if step != 0 {
        let unlocked: Vec<Power> = Power::ALL
            .into_iter()
            .filter(|p| sim.0.is_unlocked(*p))
            .collect();
        if !unlocked.is_empty() {
            let n = unlocked.len() as i32;
            let next = match targeting
                .0
                .and_then(|t| unlocked.iter().position(|p| *p == t))
            {
                Some(i) => (i as i32 + step).rem_euclid(n),
                None if step > 0 => 0,
                None => n - 1,
            };
            targeting.0 = Some(unlocked[next as usize]);
        }
    }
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

/// Click the sea: use the aimed power right away, or pick the zone. On a touch screen a tap
/// places the aimed power instead, and the confirm button uses it.
#[allow(clippy::too_many_arguments)]
fn world_click(
    controls: Controls,
    pointer: Res<Pointer>,
    hover: Res<UiHover>,
    mut targeting: ResMut<Targeting>,
    mut selection: ResMut<Selection>,
    mut sim: ResMut<SimRes>,
    mut feed: ResMut<Feed>,
    mut ui: ResMut<UiState>,
    mut fx: ResMut<hud::PowerFx>,
    mut worker: ResMut<SimWorker>,
    hidden: Res<hide::HudHidden>,
    mut placed: ResMut<Placed>,
    (mut flash, mut overlay, time): (
        ResMut<crate::power_area::LayerFlash>,
        ResMut<crate::view::Overlay>,
        Res<Time>,
    ),
) {
    if targeting.0.is_none() && placed.at.is_some() {
        *placed = Placed::default();
    }
    let mut cast = |power: Power, col: usize, sim: &mut SimRes, feed: &mut Feed| -> bool {
        match sim.0.apply_now(Command { power, col }) {
            Ok(()) => {
                // The change was made here, not on the sim thread: send this state with the
                // next batch and drop any batch still running on the old one.
                worker.reset();
                fx.fire(power, col, sim.0.power_def(power).cost);
                flash.start(power, &mut overlay, time.elapsed_secs());
                true
            }
            Err(e) => {
                feed.warn(
                    crate::i18n::t("cant-do-title"),
                    crate::i18n::command_error(&e),
                );
                false
            }
        }
    };
    if std::mem::take(&mut placed.confirm) {
        if let (Some(power), Some(col)) = (targeting.0, placed.col(&targeting))
            && cast(power, col, &mut sim, &mut feed)
        {
            targeting.0 = None;
            *placed = Placed::default();
        }
        return;
    }
    if !controls.mouse_just_pressed(MouseButton::Left) || hover.0 || hidden.blocks_input() {
        return;
    }
    let Some(col) = pointer.hovered_col else {
        return;
    };
    match targeting.0 {
        // Touch: place it (or move it here) and wait for the confirm button.
        Some(power) if crate::touch::enabled() => placed.at = Some((power, col)),
        Some(power) => {
            if cast(power, col, &mut sim, &mut feed)
                && !controls.key_pressed(KeyCode::ShiftLeft)
                && !controls.key_pressed(KeyCode::ShiftRight)
            {
                targeting.0 = None;
            }
        }
        None => {
            selection.col = Some(col);
            ui.drawer_open = true;
            ui.drawer_tab = DrawerTab::Zone;
        }
    }
}

/// A finger dragging the placed power moves it to the zone under the finger.
fn drag_placed(
    aim: Res<crate::touch::TouchAim>,
    pointer: Res<Pointer>,
    targeting: Res<Targeting>,
    mut placed: ResMut<Placed>,
) {
    if !aim.dragging || placed.col(&targeting).is_none() {
        return;
    }
    if let (Some(power), Some(col)) = (targeting.0, pointer.hovered_col)
        && placed.at != Some((power, col))
    {
        placed.at = Some((power, col));
    }
}
