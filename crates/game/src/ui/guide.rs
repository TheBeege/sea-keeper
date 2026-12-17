//! Triton's help for new players, in two forms:
//!
//! - Tips: a short, skippable card above the power bar in a player's first sea, which moves on by
//!   itself when the player does what it asks.
//! - The lesson: a guided practice sea (the title screen's "Learn with Triton") that walks
//!   through the camera, the food chain, powers, time, and how newcomers arrive and settle. Each
//!   step waits for the player to do the thing (or press Next), the button it talks about
//!   glows, and the whole lesson can be left at any step.

use super::hud::{BOTTOM, PowerFx};
use super::menu::{MenuState, Page};
use super::theme::*;
use super::{HudRoot, UiAction, UiState};
use crate::AppState;
use crate::camera::OrbitCam;
use crate::gamepad::PadState;
use crate::i18n::{CurrentLang, t, tf};
use crate::moments::ActiveMoment;
use crate::settings::Settings;
use crate::sim_plugin::{SimRes, Speed, TutorialSea};
use crate::targs;
use crate::telemetry::analytics::Analytics;
use crate::view::Selection;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::{Map, json};
use sim::{Branch, Power, Sim, SpeciesState};

/// Steps of the tips shown in a first sea.
pub const STEPS: usize = 5;

/// The lesson's steps, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lesson {
    Welcome,
    /// Move the camera.
    Look,
    /// Open the codex: the food chain, tier by tier.
    FoodChain,
    /// Pick a species to read what it eats.
    Species,
    /// Use Seed the waters.
    Seed,
    /// Let time run at 3x or more.
    Speed,
    /// Wait for the first newcomer.
    Newcomers,
    /// Wait for it to settle.
    Settle,
    /// Glory, challenges and new powers.
    Glory,
    Done,
}

pub const LESSON: [Lesson; 10] = [
    Lesson::Welcome,
    Lesson::Look,
    Lesson::FoodChain,
    Lesson::Species,
    Lesson::Seed,
    Lesson::Speed,
    Lesson::Newcomers,
    Lesson::Settle,
    Lesson::Glory,
    Lesson::Done,
];

impl Lesson {
    /// A short id, for play statistics.
    pub fn id(self) -> &'static str {
        match self {
            Lesson::Welcome => "welcome",
            Lesson::Look => "look",
            Lesson::FoodChain => "food_chain",
            Lesson::Species => "species",
            Lesson::Seed => "seed",
            Lesson::Speed => "speed",
            Lesson::Newcomers => "newcomers",
            Lesson::Settle => "settle",
            Lesson::Glory => "glory",
            Lesson::Done => "done",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Lesson::Welcome => "lesson-welcome-title",
            Lesson::Look => "lesson-look-title",
            Lesson::FoodChain => "lesson-chain-title",
            Lesson::Species => "lesson-species-title",
            Lesson::Seed => "lesson-seed-title",
            Lesson::Speed => "lesson-speed-title",
            Lesson::Newcomers => "lesson-newcomers-title",
            Lesson::Settle => "lesson-settle-title",
            Lesson::Glory => "lesson-glory-title",
            Lesson::Done => "lesson-done-title",
        }
    }

    /// The text, which may differ when the player is using a controller.
    pub fn body(self, pad: bool) -> &'static str {
        match self {
            Lesson::Welcome => "lesson-welcome",
            Lesson::Look if pad => "lesson-look-pad",
            Lesson::Look => "lesson-look",
            Lesson::FoodChain => "lesson-chain",
            Lesson::Species => "lesson-species",
            Lesson::Seed if pad => "lesson-seed-pad",
            Lesson::Seed => "lesson-seed",
            Lesson::Speed => "lesson-speed",
            Lesson::Newcomers => "lesson-newcomers",
            Lesson::Settle => "lesson-settle",
            Lesson::Glory => "lesson-glory",
            Lesson::Done => "lesson-done",
        }
    }

    /// The button this step is about, which glows while it shows.
    fn points_at(self, action: &UiAction) -> bool {
        match self {
            Lesson::FoodChain => matches!(action, UiAction::OpenCodex),
            Lesson::Seed => matches!(action, UiAction::Power(Power::SeedWaters)),
            Lesson::Speed => {
                matches!(action, UiAction::Speed(m) if *m >= 3.0) || *action == UiAction::SpeedCycle
            }
            Lesson::Settle => matches!(action, UiAction::Power(Power::StirCurrents)),
            _ => false,
        }
    }

    /// Does the player have to do something here (rather than read and press Next)?
    pub fn waits(self) -> bool {
        !matches!(self, Lesson::Welcome | Lesson::Glory | Lesson::Done)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GuideMode {
    #[default]
    Tips,
    Lesson,
}

/// What the world looked like when the lesson (or its current step) began, to tell when the
/// player has done what a step asks.
#[derive(Clone, Copy, Debug, Default)]
struct Marks {
    /// The step these marks were taken for.
    step: Option<usize>,
    /// Camera focus, yaw, pitch and distance.
    cam: (Vec3, f32, f32, f32),
    power_uses: u32,
    /// Species there at the start of the lesson (the starting producers).
    base_present: usize,
    base_settled: usize,
    /// A newcomer has arrived / settled since the lesson began.
    arrived: bool,
    settled: bool,
}

#[derive(Resource, Default)]
pub struct Guide {
    pub step: usize,
    pub active: bool,
    pub mode: GuideMode,
    marks: Marks,
    /// The lesson step last reported to play statistics.
    reported: Option<usize>,
}

impl Guide {
    /// Start (or switch off) the tips for a new sea.
    pub fn start(&mut self, active: bool) {
        *self = Guide {
            active,
            ..default()
        };
    }

    /// Start the lesson in the practice sea.
    pub fn start_lesson(&mut self) {
        *self = Guide {
            active: true,
            mode: GuideMode::Lesson,
            ..default()
        };
    }

    pub fn total(&self) -> usize {
        match self.mode {
            GuideMode::Tips => STEPS,
            GuideMode::Lesson => LESSON.len(),
        }
    }

    pub fn lesson(&self) -> Option<Lesson> {
        (self.mode == GuideMode::Lesson)
            .then(|| LESSON.get(self.step).copied())
            .flatten()
    }

    pub fn next(&mut self, settings: &mut Settings) {
        self.step += 1;
        if self.step >= self.total() {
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

/// Buttons on the lesson's last card.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LessonAction {
    /// Leave the practice sea for the New game page.
    NewSea,
}

pub struct GuidePlugin;

impl Plugin for GuidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Guide>()
            .add_systems(OnEnter(AppState::Playing), begin_lesson)
            .add_systems(OnExit(AppState::Playing), leave_lesson)
            .add_systems(
                Update,
                (advance, report, show, glow)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_observer(on_lesson_action);
    }
}

#[derive(Component)]
struct GuideCard;

/// A button glowing because the lesson talks about it.
#[derive(Component)]
struct LessonGlow;

/// Species that are in the sea: settled, or founders trying to settle.
fn present(sim: &Sim) -> usize {
    sim.rules
        .iter()
        .filter(|r| {
            matches!(
                r.state,
                SpeciesState::Establishing { .. } | SpeciesState::Established
            )
        })
        .count()
}

fn settled(sim: &Sim) -> usize {
    sim.rules
        .iter()
        .filter(|r| r.state == SpeciesState::Established)
        .count()
}

/// Entering the practice sea starts the lesson.
fn begin_lesson(
    tutorial: Res<TutorialSea>,
    mut guide: ResMut<Guide>,
    mut ui: ResMut<UiState>,
    mut speed: ResMut<Speed>,
    sim: Res<SimRes>,
) {
    if !tutorial.0 {
        return;
    }
    guide.start_lesson();
    // Time waits for the lesson's "let time run" step, so nothing happens off screen while
    // the player reads the first cards.
    speed.multiplier = 0.0;
    let home = super::home_branch(sim.0.start);
    ui.home = home;
    ui.codex_branch = home;
    guide.marks.base_present = present(&sim.0);
    guide.marks.base_settled = settled(&sim.0);
    // `SEA_KEEPER_LESSON=n` opens the lesson at step n, for screenshots.
    if let Some(n) = crate::appenv::var("LESSON")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        guide.step = n.min(LESSON.len() - 1);
    }
}

/// Leaving the practice sea partway counts as leaving the lesson.
fn leave_lesson(
    mut guide: ResMut<Guide>,
    mut settings: ResMut<Settings>,
    mut analytics: Option<ResMut<Analytics>>,
) {
    if guide.mode != GuideMode::Lesson || !guide.active {
        return;
    }
    if let Some(a) = analytics.as_deref_mut() {
        a.track("lesson_left", lesson_props(guide.step, false));
    }
    guide.finish(&mut settings);
    guide.mode = GuideMode::Tips;
}

fn lesson_props(step: usize, finished: bool) -> Map<String, serde_json::Value> {
    let mut p = Map::new();
    let id = LESSON.get(step).map(|l| l.id()).unwrap_or("done");
    p.insert("step".into(), json!(id));
    p.insert("finished".into(), json!(finished));
    p
}

/// Tell play statistics how far players get through the lesson.
fn report(mut guide: ResMut<Guide>, mut analytics: Option<ResMut<Analytics>>) {
    if guide.mode != GuideMode::Lesson {
        return;
    }
    let Some(a) = analytics.as_deref_mut() else {
        return;
    };
    if guide.active && guide.reported != Some(guide.step) {
        guide.reported = Some(guide.step);
        let mut p = Map::new();
        p.insert("step".into(), json!(LESSON[guide.step].id()));
        p.insert("n".into(), json!(guide.step + 1));
        a.track("lesson_step", p);
    } else if !guide.active && guide.reported.is_some() {
        let finished = guide.step >= LESSON.len();
        guide.reported = None;
        a.track("lesson_left", lesson_props(guide.step, finished));
    }
}

/// Move on when the player has done what the step asks.
#[allow(clippy::too_many_arguments)]
fn advance(
    mut guide: ResMut<Guide>,
    mut settings: ResMut<Settings>,
    fx: Res<PowerFx>,
    speed: Res<Speed>,
    selection: Res<Selection>,
    ui: Res<UiState>,
    cam: Res<OrbitCam>,
    sim: Res<SimRes>,
) {
    if !guide.active {
        return;
    }
    match guide.mode {
        GuideMode::Tips => advance_tips(&mut guide, &mut settings, &fx, &speed, &selection, &ui),
        GuideMode::Lesson => {
            // Newcomers can come at any time once time runs: remember that they did.
            let marks = &mut guide.marks;
            marks.arrived |= present(&sim.0) > marks.base_present;
            marks.settled |= settled(&sim.0) > marks.base_settled;
            if guide.marks.step != Some(guide.step) {
                guide.marks.step = Some(guide.step);
                guide.marks.cam = (cam.focus, cam.yaw, cam.pitch, cam.distance);
                guide.marks.power_uses = fx.uses;
                return;
            }
            let m = guide.marks;
            let met = match LESSON[guide.step] {
                Lesson::Look => {
                    let (focus, yaw, pitch, dist) = m.cam;
                    // The camera may still be gliding home: count real moves only.
                    cam.target.is_none()
                        && ((cam.yaw - yaw).abs() > 0.35
                            || (cam.pitch - pitch).abs() > 0.2
                            || (cam.distance / dist.max(1.0) - 1.0).abs() > 0.25
                            || cam.focus.distance(focus) > dist.max(1.0) * 0.3)
                }
                Lesson::FoodChain => ui.codex_open,
                // Picked one and closed the codex again, having read it.
                Lesson::Species => selection.species.is_some() && !ui.codex_open,
                Lesson::Seed => fx.uses > m.power_uses,
                Lesson::Speed => speed.multiplier >= 3.0,
                Lesson::Newcomers => m.arrived,
                Lesson::Settle => m.settled,
                Lesson::Welcome | Lesson::Glory | Lesson::Done => false,
            };
            if met {
                guide.next(&mut settings);
            }
        }
    }
}

fn advance_tips(
    guide: &mut Guide,
    settings: &mut Settings,
    fx: &PowerFx,
    speed: &Speed,
    selection: &Selection,
    ui: &UiState,
) {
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
        guide.next(settings);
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

/// The lesson's "Start my own sea": back to the title, on the New game page.
fn on_lesson_action(
    ev: On<Activate>,
    actions: Query<&LessonAction>,
    mut guide: ResMut<Guide>,
    mut settings: ResMut<Settings>,
    mut menu: ResMut<MenuState>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Ok(LessonAction::NewSea) = actions.get(ev.entity).copied() else {
        return;
    };
    guide.next(&mut settings);
    menu.return_to = Some(Page::NewGame);
    next.set(AppState::Menu);
}

#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    guide: Res<Guide>,
    ui: Res<UiState>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    pad: Res<PadState>,
    moment: Res<ActiveMoment>,
    settings: Res<Settings>,
    card: Query<Entity, With<GuideCard>>,
    hud: Query<(), With<HudRoot>>,
    mut last: Local<Option<(bool, usize, bool, bool)>>,
) {
    // A key moment has its own card where this one sits: wait for it to pass.
    let showing = guide.active && moment.0.is_none();
    let key = (showing, guide.step, pad.active, ui.codex_open);
    let have_card = !card.is_empty();
    // The HUD is rebuilt on language changes; rebuild with it.
    if *last == Some(key) && !lang.is_changed() && (have_card || !showing) {
        return;
    }
    if hud.is_empty() {
        return;
    }
    *last = Some(key);
    for e in &card {
        commands.entity(e).despawn();
    }
    if !showing {
        return;
    }
    let step = guide.step;
    let total = guide.total();
    let lesson = guide.lesson();
    let (title, body) = match lesson {
        Some(l) => (l.title(), l.body(pad.active)),
        None => match step {
            0 => ("guide-welcome-title", place_key(ui.home)),
            1 => ("guide-power-title", "guide-power"),
            2 => ("guide-speed-title", "guide-speed"),
            3 => ("guide-scout-title", "guide-scout"),
            _ => ("guide-done-title", "guide-done"),
        },
    };
    let step_label = match lesson {
        Some(_) => "lesson-step",
        None => "guide-step",
    };
    // Over the codex (which covers the screen), so its steps can be read with it open. The
    // codex fills the middle, so the card moves to the bottom right corner there.
    let over_codex = lesson.is_some() && ui.codex_open;
    let mut row = Node {
        position_type: PositionType::Absolute,
        bottom: px(BOTTOM + 10.0),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    if over_codex {
        row.bottom = px(12);
        row.justify_content = JustifyContent::FlexEnd;
        row.padding = UiRect::right(px(12));
    }
    let mut root = commands.spawn((HudRoot, GuideCard, row, Pickable::IGNORE));
    if lesson.is_some() {
        root.insert(GlobalZIndex(55));
    }
    root.with_children(|row| {
        row.spawn((
            BlocksWorld,
            Node {
                width: px(if over_codex { 380.0 } else { 520.0 }),
                max_width: percent(96),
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
                        step_label,
                        &targs! { "n" => (step + 1) as i64, "total" => total as i64 },
                    ),
                    TEAL_SOFT,
                ));
                v.spawn(heading(t(title), 16.0, INK));
                v.spawn(text(tf(body, &key_args(&settings)), 13.0, BODY));
                if lesson.is_some_and(Lesson::waits) {
                    v.spawn(text(t("lesson-waiting"), 12.0, QUIET));
                }
                v.spawn(Node {
                    column_gap: px(8),
                    row_gap: px(6),
                    flex_wrap: FlexWrap::Wrap,
                    margin: UiRect::top(px(6)),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|b| buttons(b, lesson, step, total));
            });
        });
    });
}

/// The player's own keys and buttons, for steps that name them.
fn key_args(settings: &Settings) -> fluent_bundle::FluentArgs<'static> {
    use crate::settings::Action;
    let keys = |actions: &[Action]| {
        actions
            .iter()
            .map(|a| settings.bindings.label(*a))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let pad = &settings.controller.bindings;
    targs! {
        "pan" => keys(&[Action::PanForward, Action::PanLeft, Action::PanBack, Action::PanRight]),
        "turn" => keys(&[Action::TurnLeft, Action::TurnRight]),
        "prev" => pad.label(Action::PrevPower),
        "next" => pad.label(Action::NextPower),
    }
}

fn buttons(b: &mut ChildSpawnerCommands, lesson: Option<Lesson>, step: usize, total: usize) {
    let last = step + 1 >= total;
    if lesson == Some(Lesson::Done) {
        b.spawn(button_base(
            LessonAction::NewSea,
            ButtonLook::PRIMARY,
            row_node(32.0),
        ))
        .with_children(|x| {
            x.spawn(heading(t("lesson-new-sea"), 13.0, ON_ACCENT));
        });
        b.spawn(button_base(
            UiAction::GuideNext,
            ButtonLook::OUTLINE,
            row_node(32.0),
        ))
        .with_children(|x| {
            x.spawn(text(t("lesson-stay"), 13.0, INK));
        });
        return;
    }
    let next = match (lesson, last) {
        (_, true) => t("guide-finish"),
        // A step that waits for the player can still be passed over.
        (Some(l), _) if l.waits() => t("lesson-skip-step"),
        _ => t("guide-next"),
    };
    let waits = lesson.is_some_and(Lesson::waits);
    b.spawn(button_base(
        UiAction::GuideNext,
        if waits {
            ButtonLook::OUTLINE
        } else {
            ButtonLook::PRIMARY
        },
        row_node(32.0),
    ))
    .with_children(|x| {
        x.spawn(heading(next, 13.0, if waits { INK } else { ON_ACCENT }));
    });
    if !last {
        b.spawn(button_base(
            UiAction::GuideSkip,
            ButtonLook::GHOST,
            row_node(32.0),
        ))
        .with_children(|x| {
            let id = if lesson.is_some() {
                "lesson-leave"
            } else {
                "guide-skip"
            };
            x.spawn(text(t(id), 13.0, QUIET));
        });
    }
}

/// Make the button the current lesson step talks about glow, gently pulsing.
fn glow(
    mut commands: Commands,
    guide: Res<Guide>,
    moment: Res<ActiveMoment>,
    time: Res<Time>,
    buttons: Query<(Entity, &UiAction, Has<LessonGlow>)>,
    mut outlines: Query<&mut Outline, With<LessonGlow>>,
) {
    let lesson = guide
        .lesson()
        .filter(|_| guide.active && moment.0.is_none());
    let pulse = if crate::access::reduce_motion() {
        1.0
    } else {
        0.65 + 0.35 * (time.elapsed_secs() * 3.0).sin()
    };
    for (e, action, glowing) in &buttons {
        let want = lesson.is_some_and(|l| l.points_at(action));
        match (want, glowing) {
            (true, false) => {
                commands
                    .entity(e)
                    .insert((LessonGlow, Outline::new(px(3), px(0), alpha(TEAL, pulse))));
            }
            (false, true) => {
                commands.entity(e).remove::<(LessonGlow, Outline)>();
            }
            _ => {}
        }
    }
    for mut o in &mut outlines {
        o.color = alpha(TEAL, pulse);
    }
}
