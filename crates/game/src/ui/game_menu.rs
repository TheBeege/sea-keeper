//! The in-game menu (Esc, or the menu button in the top bar): resume, save, load one of this
//! world's saves, settings, and save and quit to the title screen. The sea pauses while it is
//! open.

use super::HudRoot;
use super::menu::{kind_look, save_when, small_button, time_ago};
use super::theme::*;
use crate::AppState;
use crate::i18n::{CurrentLang, t, tf};
use crate::saves::{SaveEntry, SaveKind, Store};
use crate::settings::SettingsAction;
use crate::sim_plugin::{
    ActiveWorld, AutosaveClock, DataRes, Feed, SimRes, SimWorker, Speed, save_now,
};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

pub struct GameMenuPlugin;

impl Plugin for GameMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameMenu>()
            .add_systems(
                Update,
                (open_close, rebuild)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), close_on_exit)
            .add_observer(on_game_menu_activate)
            .add_observer(close_after);
    }
}

/// Is the in-game menu open, and what it shows.
#[derive(Resource, Default)]
pub struct GameMenu {
    pub open: bool,
    /// We paused the sim on opening, so unpause on closing.
    paused_sim: bool,
    /// This world's saves, newest first, read on opening and after saving.
    saves: Vec<SaveEntry>,
    /// The last save's result: (message, went wrong).
    status: Option<(String, bool)>,
    /// Saving on quit failed; the next click on Quit leaves anyway.
    quit_anyway: bool,
    /// The sea code was just copied.
    copied: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum GameMenuAction {
    Open,
    Resume,
    Save,
    Load(usize),
    Quit,
    /// Copy this sea's code, to share it.
    CopyCode,
}

#[derive(Component)]
struct GameMenuRoot;

/// How many of the world's saves the menu lists.
const SAVES_SHOWN: usize = 6;

fn read_saves(active: &ActiveWorld) -> Vec<SaveEntry> {
    active
        .0
        .as_ref()
        .and_then(|(id, _)| Store::open().world(id))
        .map(|w| w.saves)
        .unwrap_or_default()
}

/// Pause on opening and resume on closing, like the settings screen.
fn open_close(
    mut menu: ResMut<GameMenu>,
    mut speed: ResMut<Speed>,
    active: Res<ActiveWorld>,
    mut was_open: Local<bool>,
) {
    if menu.open == *was_open {
        return;
    }
    *was_open = menu.open;
    if menu.open {
        menu.saves = read_saves(&active);
        menu.status = None;
        menu.quit_anyway = false;
        if speed.multiplier > 0.0 {
            speed.toggle_pause();
            menu.paused_sim = true;
        }
    } else {
        if menu.paused_sim && speed.multiplier == 0.0 {
            speed.toggle_pause();
        }
        menu.paused_sim = false;
    }
}

fn close_on_exit(
    mut commands: Commands,
    mut menu: ResMut<GameMenu>,
    roots: Query<Entity, With<GameMenuRoot>>,
) {
    *menu = GameMenu::default();
    for e in &roots {
        commands.entity(e).despawn();
    }
}

/// A menu button that does its job elsewhere (photo mode, hiding the HUD) and closes the menu.
#[derive(Component)]
struct ClosesMenu;

fn close_after(ev: On<Activate>, q: Query<(), With<ClosesMenu>>, mut menu: ResMut<GameMenu>) {
    if q.contains(ev.entity) {
        menu.open = false;
    }
}

#[allow(clippy::too_many_arguments)]
fn on_game_menu_activate(
    ev: On<Activate>,
    actions: Query<&GameMenuAction>,
    mut menu: ResMut<GameMenu>,
    active: Res<ActiveWorld>,
    mut sim: Option<ResMut<SimRes>>,
    data: Res<DataRes>,
    mut worker: ResMut<SimWorker>,
    mut feed: ResMut<Feed>,
    mut clock: ResMut<AutosaveClock>,
    mut next: ResMut<NextState<AppState>>,
    mut clipboard: ResMut<bevy::clipboard::Clipboard>,
) {
    let Ok(action) = actions.get(ev.entity).copied() else {
        return;
    };
    menu.copied = false;
    match action {
        GameMenuAction::CopyCode => {
            if let Some(code) = sim.as_ref().and_then(|s| crate::challenge::code_of(&s.0)) {
                match clipboard.set_text(code) {
                    Ok(()) => menu.copied = true,
                    Err(e) => warn!("could not copy the sea code: {e:?}"),
                }
            }
        }
        GameMenuAction::Open => menu.open = !menu.open,
        GameMenuAction::Resume => menu.open = false,
        GameMenuAction::Save => {
            let Some(sim) = &sim else { return };
            menu.status = Some(match save_now(&active, SaveKind::Manual, &sim.0) {
                Ok(()) => (t("save-done"), false),
                Err(e) => (tf("save-failed", &targs! { "error" => e }), true),
            });
            menu.saves = read_saves(&active);
        }
        GameMenuAction::Load(i) => {
            let (Some(sim), Some((world, _)), Some(save)) =
                (sim.as_mut(), &active.0, menu.saves.get(i))
            else {
                return;
            };
            match Store::open().load(world, &save.id, data.0.clone()) {
                Ok(loaded) => {
                    sim.0 = loaded;
                    worker.reset();
                    clock.0 = 0.0;
                    feed.push(t("load-done"), None);
                    menu.open = false;
                }
                Err(e) => {
                    menu.status = Some((tf("load-failed", &targs! { "error" => e }), true));
                }
            }
        }
        GameMenuAction::Quit => {
            if !menu.quit_anyway
                && active.0.is_some()
                && let Some(sim) = &sim
                && let Err(e) = save_now(&active, SaveKind::Auto, &sim.0)
            {
                menu.status = Some((tf("save-failed", &targs! { "error" => e }), true));
                menu.quit_anyway = true;
                return;
            }
            next.set(AppState::Menu);
        }
    }
}

fn rebuild(
    mut commands: Commands,
    menu: Res<GameMenu>,
    lang: Res<CurrentLang>,
    roots: Query<Entity, With<GameMenuRoot>>,
    icons: Res<Icons>,
    active: Res<ActiveWorld>,
    sim: Option<Res<SimRes>>,
) {
    if !menu.is_changed() && !lang.is_changed() {
        return;
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
    if !menu.open {
        return;
    }
    let name = active
        .0
        .as_ref()
        .map(|(_, m)| m.name.clone())
        .unwrap_or_else(|| t("game-menu-unsaved"));
    commands
        .spawn((
            GameMenuRoot,
            HudRoot,
            BlocksWorld,
            GlobalZIndex(90),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(alpha(Color::BLACK, 0.55)),
        ))
        .with_children(|o| {
            o.spawn((
                // Scrolls when the screen is too short for it (a phone on its side).
                bevy::ui_widgets::ScrollArea,
                Node {
                    width: px(520),
                    max_height: percent(100),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    padding: UiRect::all(px(24)),
                    ..panel_node(18.0)
                },
                BackgroundColor(PANEL_SOLID),
                BorderColor::all(LINE_STRONG),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Trident, 20.0, TEAL));
                    h.spawn(heading(name, 24.0, INK));
                });
                if let Some(sim) = &sim {
                    p.spawn(text(
                        tf(
                            "top-season",
                            &targs! {
                                "season" => crate::i18n::season(sim.0.season()),
                                "year" => sim.0.year() as i64,
                            },
                        ),
                        14.0,
                        QUIET,
                    ));
                    sea_code_row(p, &icons, &sim.0, &active, menu.copied);
                }
                let wide = || Node {
                    width: percent(100),
                    ..row_node(46.0)
                };
                p.spawn(button_base(
                    GameMenuAction::Resume,
                    ButtonLook::PRIMARY,
                    wide(),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Play, 16.0, ON_ACCENT));
                    b.spawn(heading(t("game-menu-resume"), 16.0, ON_ACCENT));
                });
                let outline = ButtonLook {
                    normal: PANEL,
                    ..ButtonLook::OUTLINE
                };
                if active.0.is_some() {
                    p.spawn(button_base(GameMenuAction::Save, outline, wide()))
                        .with_children(|b| {
                            b.spawn(icons.node(Icon::Save, 18.0, INK));
                            b.spawn(text(t("game-menu-save"), 15.0, INK));
                        });
                }
                if let Some((msg, bad)) = &menu.status {
                    p.spawn(text(msg.clone(), 13.0, if *bad { RED } else { GREEN }));
                }
                p.spawn(button_base(
                    super::stats::StatsAction::Open,
                    outline,
                    wide(),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Chart, 18.0, INK));
                    b.spawn(text(t("stats-open"), 15.0, INK));
                });
                // Photo mode and hiding the HUD are also top bar buttons, but a narrow screen
                // folds those away (see `hud::fit_top_bar`).
                p.spawn((
                    ClosesMenu,
                    button_base(crate::photo::PhotoAction::Enter, outline, wide()),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Camera, 18.0, INK));
                    b.spawn(text(t("action-photo-mode"), 15.0, INK));
                });
                p.spawn((
                    ClosesMenu,
                    button_base(super::UiAction::HideHud, outline, wide()),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::EyeOff, 18.0, INK));
                    b.spawn(text(t("action-hide-hud"), 15.0, INK));
                });
                p.spawn(button_base(
                    super::gazette::GazetteAction::Open(None),
                    outline,
                    wide(),
                ))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::News, 18.0, INK));
                    b.spawn(text(t("gz-open"), 15.0, INK));
                });
                p.spawn(button_base(SettingsAction::Open, outline, wide()))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Gear, 18.0, INK));
                        b.spawn(text(t("settings-open"), 15.0, INK));
                    });
                p.spawn(button_base(GameMenuAction::Quit, outline, wide()))
                    .with_children(|b| {
                        b.spawn(icons.node(Icon::Exit, 18.0, INK));
                        b.spawn(text(
                            t(match (menu.quit_anyway, active.0.is_some()) {
                                (true, _) => "game-menu-quit-anyway",
                                (false, true) => "game-menu-quit",
                                (false, false) => "game-menu-quit-unsaved",
                            }),
                            15.0,
                            INK,
                        ));
                    });
                if !menu.saves.is_empty() {
                    p.spawn((
                        label(t("game-menu-load"), QUIET),
                        Node {
                            margin: UiRect::top(px(8)),
                            ..default()
                        },
                    ));
                    for (i, s) in menu.saves.iter().take(SAVES_SHOWN).enumerate() {
                        p.spawn((
                            Node {
                                column_gap: px(10),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(px(10), px(6)),
                                ..panel_node(10.0)
                            },
                            BackgroundColor(CARD),
                            BorderColor::all(LINE),
                        ))
                        .with_children(|row| {
                            let (kind, color) = kind_look(s.meta.kind);
                            row.spawn((
                                Node {
                                    width: px(104),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                children![chip(kind, color, false)],
                            ));
                            row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                flex_grow: 1.0,
                                ..default()
                            })
                            .with_children(|c| {
                                c.spawn(text(save_when(&s.meta), 14.0, INK));
                                c.spawn(text(time_ago(s.meta.written), 12.0, QUIET));
                            });
                            small_button(
                                row,
                                &icons,
                                GameMenuAction::Load(i),
                                Some(Icon::Play),
                                t("save-load"),
                                TEAL,
                            );
                        });
                    }
                }
            });
        });
}

/// The sea's code with a Copy button, and how its challenge is going if it is one.
fn sea_code_row(
    p: &mut ChildSpawnerCommands,
    icons: &Icons,
    sim: &sim::Sim,
    active: &ActiveWorld,
    copied: bool,
) {
    let Some(code) = crate::challenge::code_of(sim) else {
        return;
    };
    p.spawn(Node {
        column_gap: px(10),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|c| {
        c.spawn(text(t("sea-code"), 13.0, QUIET));
        c.spawn(heading(code, 16.0, TEAL_SOFT));
        c.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        small_button(
            c,
            icons,
            GameMenuAction::CopyCode,
            copied.then_some(Icon::Check),
            t(if copied { "code-copied" } else { "code-copy" }),
            if copied { GREEN } else { INK },
        );
    });
    if let Some((_, meta)) = &active.0
        && let Some(ch) = &meta.challenge
    {
        p.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|c| {
            c.spawn(chip(crate::challenge::kind_label(ch), GOLD, true));
            c.spawn(text(
                crate::challenge::status_line(ch, Some(sim)),
                13.0,
                if ch.score.is_some() { GOLD_SOFT } else { BODY },
            ));
        });
    }
}
