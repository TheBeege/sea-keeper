//! The Olympus Gazette: Olympus's yearly newspaper about Poseidon's sea, written by gods who
//! would rather the sea failed. A new issue comes out at the start of every year; a small
//! "Extra!" notice offers it, and every past issue can be read again from the in-game menu
//! and the stats screen.
//!
//! The sim picks and ranks the stories (`sim::gazette`); this file writes them, with a
//! couple of wordings for the stories that come up often so years don't read the same.

use super::theme::*;
use super::{HudRoot, hud};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::settings::Settings;
use crate::sim_plugin::{SimRes, Speed};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use sim::Sim;
use sim::gazette::{Issue, Story};

/// Newsprint.
const PAPER: Color = Color::srgb(0.937, 0.910, 0.839);
const PAPER_INK: Color = Color::srgb(0.118, 0.098, 0.078);
const PAPER_SOFT: Color = Color::srgb(0.345, 0.298, 0.239);
const PAPER_RULE: Color = Color::srgba(0.118, 0.098, 0.078, 0.55);
const PAPER_BOX: Color = Color::srgba(0.118, 0.098, 0.078, 0.06);
/// The red of "EXTRA!" and the masthead's rule.
const PAPER_RED: Color = Color::srgb(0.62, 0.14, 0.11);

/// Real seconds the "new issue" notice stays up.
const NOTICE_SECS: f32 = 40.0;

pub struct GazettePlugin;

impl Plugin for GazettePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GazetteUi>()
            .add_observer(on_activate)
            .add_systems(
                Update,
                (
                    watch_new_issues,
                    pause_while_open,
                    update_notice,
                    update_paper,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), reset);
    }
}

/// The paper's state.
#[derive(Resource, Default)]
pub struct GazetteUi {
    pub open: bool,
    /// The issue being read (None: the newest).
    pub year: Option<u32>,
    /// The newest issue we know of, so a new one can be announced once.
    known: Option<u32>,
    /// An issue waiting to be noticed, and how long its notice has been up.
    pub notice: Option<(u32, f32)>,
    /// We paused the sea on opening, so carry on when it closes.
    paused_sim: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum GazetteAction {
    /// Open an issue (None: the newest).
    Open(Option<u32>),
    Close,
    /// Put the notice away without reading.
    Dismiss,
    Older,
    Newer,
}

#[derive(Component)]
struct PaperRoot;

#[derive(Component)]
struct NoticeRoot;

fn reset(mut ui: ResMut<GazetteUi>, mut speed: ResMut<Speed>) {
    if ui.paused_sim && speed.multiplier == 0.0 {
        speed.toggle_pause();
    }
    *ui = GazetteUi::default();
}

fn on_activate(
    ev: On<Activate>,
    actions: Query<&GazetteAction>,
    mut ui: ResMut<GazetteUi>,
    mut stats: ResMut<super::stats::StatsUi>,
    mut menu: ResMut<super::GameMenu>,
    sim: Option<Res<SimRes>>,
) {
    let Ok(&action) = actions.get(ev.entity) else {
        return;
    };
    let latest = sim.as_ref().and_then(|s| s.0.latest_issue_year());
    match action {
        GazetteAction::Open(year) => {
            ui.open = true;
            ui.year = year;
            ui.notice = None;
            stats.open = false;
            menu.open = false;
        }
        GazetteAction::Close => ui.open = false,
        GazetteAction::Dismiss => ui.notice = None,
        GazetteAction::Older => {
            if let Some(y) = ui.year.or(latest)
                && let Some(sim) = &sim
                && y > 1
                && sim.0.gazette(y - 1).is_some()
            {
                ui.year = Some(y - 1);
            }
        }
        GazetteAction::Newer => {
            if let (Some(y), Some(latest)) = (ui.year, latest)
                && y < latest
            {
                ui.year = Some(y + 1);
            }
        }
    }
}

/// Announce each new issue once, as the year turns.
fn watch_new_issues(
    mut ui: ResMut<GazetteUi>,
    sim: Option<Res<SimRes>>,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
) {
    let Some(sim) = sim else {
        return;
    };
    let latest = sim.0.latest_issue_year();
    match (ui.known, latest) {
        // A game just started or loaded: what's already out isn't news.
        (None, _) => ui.known = Some(latest.unwrap_or(0)),
        (Some(k), Some(l)) if l > k => {
            ui.known = Some(l);
            if settings.moments.gazette && !ui.open {
                ui.notice = Some((l, 0.0));
            }
        }
        // Loaded an earlier save of this world: start counting from there.
        (Some(k), l) if l.unwrap_or(0) < k => ui.known = Some(l.unwrap_or(0)),
        _ => {}
    }
    if let Some((_, secs)) = &mut ui.notice {
        // Capped, so a long frame (loading, a hitch) doesn't eat the notice.
        *secs += time.delta_secs().min(0.1);
        if *secs > NOTICE_SECS {
            ui.notice = None;
        }
    }
}

/// The sea waits while you read.
fn pause_while_open(mut ui: ResMut<GazetteUi>, mut speed: ResMut<Speed>, mut was: Local<bool>) {
    if ui.open == *was {
        return;
    }
    *was = ui.open;
    if ui.open {
        if speed.multiplier > 0.0 {
            speed.toggle_pause();
            ui.paused_sim = true;
        }
    } else {
        if ui.paused_sim && speed.multiplier == 0.0 {
            speed.toggle_pause();
        }
        ui.paused_sim = false;
    }
}

/// The "Extra!" card offering the new issue.
fn update_notice(
    mut commands: Commands,
    ui: Res<GazetteUi>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    root: Query<Entity, With<NoticeRoot>>,
    mut shown: Local<Option<u32>>,
) {
    let want = ui.notice.map(|n| n.0).filter(|_| !ui.open);
    if want == *shown && !lang.is_changed() {
        return;
    }
    *shown = want;
    for e in &root {
        commands.entity(e).despawn();
    }
    let Some(year) = want else {
        return;
    };
    commands
        .spawn((
            HudRoot,
            NoticeRoot,
            GlobalZIndex(34),
            Node {
                position_type: PositionType::Absolute,
                top: px(hud::TOP + 12.0),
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
                    width: px(320),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(12)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(PAPER),
                BorderColor::all(PAPER_INK),
            ))
            .with_children(|c| {
                c.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|r| {
                    r.spawn(icons.node(Icon::News, 20.0, PAPER_RED));
                    r.spawn(heading(i18n::upper(&t("gz-extra")), 15.0, PAPER_RED));
                });
                c.spawn(text(
                    tf("gz-notice", &targs! { "year" => year as i64 }),
                    13.0,
                    PAPER_INK,
                ));
                c.spawn(Node {
                    column_gap: px(8),
                    margin: UiRect::top(px(4)),
                    ..default()
                })
                .with_children(|b| {
                    b.spawn(button_base(
                        GazetteAction::Open(Some(year)),
                        paper_button(true),
                        row_node(32.0),
                    ))
                    .with_children(|b| {
                        b.spawn(heading(t("gz-read"), 13.0, PAPER));
                    });
                    b.spawn(button_base(
                        GazetteAction::Dismiss,
                        paper_button(false),
                        row_node(32.0),
                    ))
                    .with_children(|b| {
                        b.spawn(text(t("gz-later"), 13.0, PAPER_INK));
                    });
                });
            });
        });
}

fn paper_button(primary: bool) -> ButtonLook {
    if primary {
        ButtonLook {
            normal: PAPER_INK,
            hover: Color::srgb(0.25, 0.21, 0.17),
            active: Color::srgb(0.05, 0.04, 0.03),
            border: PAPER_INK,
            border_active: PAPER_INK,
        }
    } else {
        ButtonLook {
            normal: Color::NONE,
            hover: Color::srgba(0.118, 0.098, 0.078, 0.1),
            active: Color::srgba(0.118, 0.098, 0.078, 0.16),
            border: PAPER_RULE,
            border_active: PAPER_INK,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_paper(
    mut commands: Commands,
    mut ui: ResMut<GazetteUi>,
    photo: Option<Res<crate::photo::PhotoMode>>,
    sim: Option<Res<SimRes>>,
    lang: Res<CurrentLang>,
    icons: Res<Icons>,
    root: Query<Entity, With<PaperRoot>>,
    mut last: Local<Option<(Option<u32>, Option<u32>)>>,
) {
    if ui.open && photo.is_some_and(|p| p.on) {
        ui.open = false;
    }
    let Some(sim) = sim.filter(|_| ui.open) else {
        for e in &root {
            commands.entity(e).despawn();
        }
        *last = None;
        return;
    };
    let s = &sim.0;
    let latest = s.latest_issue_year();
    let now = (ui.year, latest);
    if *last == Some(now) && !lang.is_changed() && !root.is_empty() {
        return;
    }
    *last = Some(now);
    for e in &root {
        commands.entity(e).despawn();
    }
    let issue = ui.year.or(latest).and_then(|y| s.gazette(y));
    commands
        .spawn((
            PaperRoot,
            BlocksWorld,
            GlobalZIndex(96),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(24)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.02, 0.05, 0.78)),
        ))
        .with_children(|bg| {
            bg.spawn(Node {
                width: percent(100),
                max_width: px(1080),
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            })
            .with_children(|col| {
                nav(col, s, issue.as_ref(), latest, &icons);
                col.spawn((
                    ScrollArea,
                    Node {
                        flex_shrink: 1.0,
                        min_height: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(12),
                        padding: UiRect::axes(px(32), px(24)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    BackgroundColor(PAPER),
                    BorderColor::all(PAPER_RULE),
                ))
                .with_children(|p| match &issue {
                    Some(issue) => paper(p, s, issue, &icons),
                    None => {
                        masthead(p, None);
                        p.spawn(text(t("gz-empty"), 15.0, PAPER_SOFT));
                    }
                });
            });
        });
}

/// Older / newer / close, above the paper.
fn nav(
    p: &mut ChildSpawnerCommands,
    s: &Sim,
    issue: Option<&Issue>,
    latest: Option<u32>,
    icons: &Icons,
) {
    let year = issue.map(|i| i.year);
    let older = year.is_some_and(|y| y > 1 && s.gazette(y - 1).is_some());
    let newer = matches!((year, latest), (Some(y), Some(l)) if y < l);
    p.spawn(Node {
        column_gap: px(8),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|r| {
        let step = |r: &mut ChildSpawnerCommands, a: GazetteAction, on: bool, icon, key| {
            let look = ButtonLook {
                normal: PANEL_SOLID,
                ..ButtonLook::OUTLINE
            };
            let mut e = r.spawn(button_base(a, look, row_node(34.0)));
            if !on {
                e.insert(Pickable::IGNORE);
            }
            let c = if on { INK } else { alpha(QUIET, 0.5) };
            e.with_children(|b| {
                if icon == Icon::ChevronLeft {
                    b.spawn(icons.node(icon, 14.0, c));
                    b.spawn(text(t(key), 13.0, c));
                } else {
                    b.spawn(text(t(key), 13.0, c));
                    b.spawn(icons.node(icon, 14.0, c));
                }
            });
        };
        step(
            r,
            GazetteAction::Older,
            older,
            Icon::ChevronLeft,
            "gz-older",
        );
        step(
            r,
            GazetteAction::Newer,
            newer,
            Icon::ChevronRight,
            "gz-newer",
        );
        r.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        r.spawn(button_base(
            GazetteAction::Close,
            ButtonLook {
                normal: PANEL_SOLID,
                ..ButtonLook::OUTLINE
            },
            row_node(34.0),
        ))
        .with_children(|b| {
            b.spawn(icons.node(Icon::Close, 14.0, INK));
            b.spawn(text(t("codex-close"), 13.0, INK));
        });
    });
}

fn rule(p: &mut ChildSpawnerCommands, thick: f32, color: Color) {
    p.spawn((
        Node {
            height: px(thick),
            width: percent(100),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(color),
    ));
}

fn masthead(p: &mut ChildSpawnerCommands, year: Option<u32>) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|m| {
        m.spawn(Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|r| {
            let edition = year
                .map(|y| tf("gz-edition", &targs! { "year" => y as i64 }))
                .unwrap_or_default();
            r.spawn(text(i18n::upper(&edition), 11.0, PAPER_SOFT));
            r.spawn(text(i18n::upper(&t("gz-price")), 11.0, PAPER_SOFT));
        });
        m.spawn(heading(i18n::upper(&t("gz-masthead")), 44.0, PAPER_INK));
        m.spawn(text(t("gz-motto"), 13.0, PAPER_SOFT));
    });
    rule(p, 3.0, PAPER_INK);
}

fn paper(p: &mut ChildSpawnerCommands, s: &Sim, issue: &Issue, icons: &Icons) {
    masthead(p, Some(issue.year));
    p.spawn(Node {
        column_gap: px(24),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        // The news.
        row.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            ..default()
        })
        .with_children(|news| {
            let mut stories = issue.stories.iter().enumerate();
            if let Some((i, &lead)) = stories.next() {
                let (head, body) = story_text(s, issue, i, lead);
                news.spawn(heading(i18n::upper(&head), 30.0, PAPER_INK));
                news.spawn(text(byline(issue.year), 12.0, PAPER_SOFT));
                news.spawn(text(body, 16.0, PAPER_INK));
            }
            let rest: Vec<(usize, Story)> = stories.map(|(i, &st)| (i, st)).collect();
            if !rest.is_empty() {
                rule(news, 1.0, PAPER_RULE);
            }
            news.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(20),
                row_gap: px(14),
                ..default()
            })
            .with_children(|grid| {
                for (i, st) in rest {
                    let (head, body) = story_text(s, issue, i, st);
                    grid.spawn(Node {
                        width: percent(47),
                        flex_grow: 1.0,
                        min_width: px(220),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        ..default()
                    })
                    .with_children(|c| {
                        c.spawn(heading(head, 17.0, PAPER_INK));
                        c.spawn(text(body, 13.0, PAPER_INK));
                    });
                }
            });
        });
        row.spawn((
            Node {
                width: px(1),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(PAPER_RULE),
        ));
        // The sidebar.
        row.spawn(Node {
            width: px(280),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(14),
            ..default()
        })
        .with_children(|side| sidebar(side, s, issue, icons));
    });
    rule(p, 1.0, PAPER_RULE);
    classifieds(p, issue);
}

fn byline(year: u32) -> String {
    t(["gz-byline-1", "gz-byline-2", "gz-byline-3"][year as usize % 3])
}

fn section(p: &mut ChildSpawnerCommands, title: &str, icon: Option<(Icon, &Icons)>) {
    p.spawn(Node {
        column_gap: px(6),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|r| {
        if let Some((icon, icons)) = icon {
            r.spawn(icons.node(icon, 14.0, PAPER_RED));
        }
        r.spawn(heading(i18n::upper(&t(title)), 13.0, PAPER_RED));
    });
}

fn sidebar(side: &mut ChildSpawnerCommands, s: &Sim, issue: &Issue, icons: &Icons) {
    // Who got pranked, who hit back.
    side.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|b| {
        section(b, "gz-grudges", Some((Icon::Bolt, icons)));
        if issue.grudges.is_empty() {
            b.spawn(text(t("gz-grudges-none"), 13.0, PAPER_INK));
        }
        for g in &issue.grudges {
            let mut parts = Vec::new();
            if g.pranked > 0 {
                parts.push(tf(
                    "gz-grudge-pranked",
                    &targs! { "count" => g.pranked as i64 },
                ));
            }
            if g.meddled > 0 {
                parts.push(tf(
                    "gz-grudge-meddled",
                    &targs! { "count" => g.meddled as i64 },
                ));
            }
            if g.offerings > 0 {
                parts.push(tf(
                    "gz-grudge-paid",
                    &targs! { "count" => g.offerings as i64 },
                ));
            }
            b.spawn(Node {
                column_gap: px(6),
                ..default()
            })
            .with_children(|r| {
                r.spawn(heading(i18n::god_name(s, g.god), 13.0, PAPER_INK));
                r.spawn(text(i18n::list(&parts), 13.0, PAPER_SOFT));
            });
        }
    });
    // The year's best prank, in the prankster's own words.
    if let Some(p) = issue.quote
        && let Some(def) = s.data.gods.pranks.get(p)
    {
        side.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                border: UiRect::vertical(px(2)),
                ..default()
            },
            BackgroundColor(PAPER_BOX),
            BorderColor::all(PAPER_INK),
        ))
        .with_children(|q| {
            section(q, "gz-quote", None);
            q.spawn(heading(
                tf(
                    "gz-quote-line",
                    &targs! { "line" => i18n::prank_line(s, p) },
                ),
                17.0,
                PAPER_INK,
            ));
            let species = s
                .species_index(&def.species)
                .map(|i| i18n::species_name(&s.data.species[i]))
                .unwrap_or_default();
            let god = s.god_index(&def.god).map(|g| i18n::god_name(s, g));
            q.spawn(text(
                tf(
                    "gz-quote-by",
                    &targs! { "species" => species, "god" => god.unwrap_or_default() },
                ),
                12.0,
                PAPER_SOFT,
            ));
        });
    }
    // Comings and goings.
    side.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|b| {
        section(b, "gz-census", Some((Icon::Fish, icons)));
        let names = |v: &[usize]| {
            let n: Vec<String> = v
                .iter()
                .filter_map(|&i| s.data.species.get(i))
                .map(i18n::species_name)
                .collect();
            i18n::list(&n)
        };
        if issue.moved_in.is_empty() && issue.died_out.is_empty() {
            b.spawn(text(t("gz-census-none"), 13.0, PAPER_INK));
        }
        if !issue.moved_in.is_empty() {
            b.spawn(text(
                tf("gz-moved-in", &targs! { "list" => names(&issue.moved_in) }),
                13.0,
                PAPER_INK,
            ));
        }
        if !issue.died_out.is_empty() {
            b.spawn(text(
                tf("gz-died-out", &targs! { "list" => names(&issue.died_out) }),
                13.0,
                PAPER_INK,
            ));
        }
    });
    // Weather and markets.
    side.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|b| {
        section(b, "gz-weather", Some((Icon::Summer, icons)));
        let w = if issue.heat_waves > 0 {
            tf(
                "gz-weather-heat",
                &targs! { "count" => issue.heat_waves as i64 },
            )
        } else {
            t("gz-weather-mild")
        };
        b.spawn(text(w, 13.0, PAPER_INK));
    });
    side.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|b| {
        section(b, "gz-markets", Some((Icon::Glory, icons)));
        b.spawn(text(
            tf(
                "gz-markets-line",
                &targs! { "glory" => issue.glory.round() as i64 },
            ),
            13.0,
            PAPER_INK,
        ));
    });
}

/// Classified ads, two a year.
pub const CLASSIFIEDS: usize = 9;

fn classifieds(p: &mut ChildSpawnerCommands, issue: &Issue) {
    section(p, "gz-classifieds", None);
    p.spawn(Node {
        column_gap: px(16),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|r| {
        let a = (issue.year as usize * 2) % CLASSIFIEDS;
        let b = (a + 4) % CLASSIFIEDS;
        for n in [a, b] {
            r.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    padding: UiRect::all(px(8)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(PAPER_RULE),
            ))
            .with_children(|c| {
                c.spawn(text(t(&format!("gz-ad-{}", n + 1)), 12.0, PAPER_INK));
            });
        }
    });
}

/// A story's message id stem and how many wordings it has.
pub fn story_key(st: Story) -> (&'static str, usize) {
    match st {
        Story::Endgame(_) => ("endgame", 1),
        Story::NewTier(_) => ("tier", 2),
        Story::Began(_) => ("began", 1),
        Story::Settled(_) => ("settled", 3),
        Story::DiedOut(_) => ("died", 2),
        Story::Collapsed(_) => ("collapsed", 2),
        Story::Returned(_) => ("returned", 1),
        Story::WhaleFall => ("whalefall", 1),
        Story::Pranked { .. } => ("pranked", 3),
        Story::Meddled { .. } => ("meddled", 2),
        Story::Offerings { .. } => ("offerings", 1),
        Story::Snubbed { .. } => ("snubbed", 1),
        Story::Challenge(_) => ("challenge", 1),
        Story::PowerUnlocked(_) => ("power", 1),
        Story::HeatWaves(_) => ("heat", 1),
        Story::VentsDied(_) => ("vents", 1),
        Story::Boom { .. } => ("boom", 2),
        Story::Quiet => ("quiet", 2),
    }
}

/// The message ids for one wording of a story: (headline, body).
pub fn story_ids(st: Story, variant: usize) -> (String, String) {
    let (stem, n) = story_key(st);
    let v = variant % n + 1;
    (format!("gz-{stem}-{v}-head"), format!("gz-{stem}-{v}-body"))
}

/// A story's headline and body.
fn story_text(s: &Sim, issue: &Issue, index: usize, st: Story) -> (String, String) {
    let species = |x: usize| {
        s.data
            .species
            .get(x)
            .map(i18n::species_name)
            .unwrap_or_default()
    };
    let mut args = targs! { "year" => issue.year as i64 };
    match st {
        Story::Endgame(e) => {
            let title = s
                .data
                .endgames
                .endgames
                .get(e)
                .map(i18n::endgame_title)
                .unwrap_or_default();
            args.set("title", title);
        }
        Story::NewTier(tier) => args.set("tier", tier as i64),
        Story::Began(start) => args.set("start", i18n::start_label(start)),
        Story::Settled(x) | Story::DiedOut(x) | Story::Collapsed(x) | Story::Returned(x) => {
            args.set("species", species(x))
        }
        Story::Boom { species: x, pct } => {
            args.set("species", species(x));
            args.set("pct", pct as i64);
        }
        Story::Pranked { god, count } | Story::Meddled { god, count } => {
            args.set("god", i18n::god_name(s, god));
            args.set("count", count as i64);
        }
        Story::Offerings { count, glory } => {
            args.set("count", count as i64);
            args.set("glory", glory.round() as i64);
        }
        Story::Snubbed { count } | Story::HeatWaves(count) | Story::VentsDied(count) => {
            args.set("count", count as i64)
        }
        Story::Challenge(g) => {
            let title = s
                .data
                .goals
                .get(g)
                .map(i18n::goal_title)
                .unwrap_or_default();
            args.set("title", title);
        }
        Story::PowerUnlocked(p) => args.set("power", i18n::power_name(p)),
        Story::WhaleFall | Story::Quiet => {}
    }
    let (head, body) = story_ids(st, issue.year as usize + index);
    (tf(&head, &args), tf(&body, &args))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every wording of every story, and every classified, has English words.
    #[test]
    fn every_story_has_words() {
        let ids = crate::i18n::tests::message_ids(crate::i18n::Lang::En);
        let all = [
            Story::Endgame(0),
            Story::NewTier(1),
            Story::Began(sim::Start::Reef),
            Story::Settled(0),
            Story::DiedOut(0),
            Story::Collapsed(0),
            Story::Returned(0),
            Story::WhaleFall,
            Story::Pranked { god: 0, count: 1 },
            Story::Meddled { god: 0, count: 1 },
            Story::Offerings {
                count: 1,
                glory: 25.0,
            },
            Story::Snubbed { count: 2 },
            Story::Challenge(0),
            Story::PowerUnlocked(sim::Power::EarthShake),
            Story::HeatWaves(1),
            Story::VentsDied(1),
            Story::Boom {
                species: 0,
                pct: 150,
            },
            Story::Quiet,
        ];
        for st in all {
            for v in 0..story_key(st).1 {
                let (h, b) = story_ids(st, v);
                assert!(ids.contains(&h), "missing {h}");
                assert!(ids.contains(&b), "missing {b}");
            }
        }
        for n in 1..=CLASSIFIEDS {
            assert!(ids.contains(&format!("gz-ad-{n}")), "missing gz-ad-{n}");
        }
        for id in ["gz-byline-1", "gz-byline-2", "gz-byline-3"] {
            assert!(ids.contains(id), "missing {id}");
        }
    }
}
