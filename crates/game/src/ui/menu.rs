//! The title screen and its pages: the title (Continue, New game, Worlds and saves, Settings,
//! language), New game (name the world, choose where life begins, map size), and Worlds and
//! saves (every world, its saves, load, rename, delete), Challenges (the daily sea, or a sea
//! code from a friend; see `crate::challenge`), and Credits and about (see `credits`).

use super::theme::*;
use super::{UiAction, UiState, despawn_all, guide::Guide, home_branch, hscroll};
use crate::AppState;
use crate::i18n::{self, CurrentLang, t, tf};
use crate::profile::Profile;
use crate::saves::{SaveEntry, SaveKind, SaveMeta, Store, WorldEntry};
use crate::settings::{Settings, SettingsAction};
use crate::sim_plugin::{DataRes, MAP_SIZES, MapSize, MenuNotice, NewGame};
use crate::targs;
use bevy::clipboard::Clipboard;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use bevy::window::{Ime, PrimaryWindow};
use sim::Start;
use sim::challenge::{CodeError, SeaCode};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .init_resource::<NameInput>()
            .add_systems(
                OnEnter(AppState::Menu),
                (refresh_worlds, spawn_menu).chain(),
            )
            .add_systems(
                Update,
                spawn_menu
                    .run_if(in_state(AppState::Menu))
                    .run_if(menu_changed),
            )
            .add_systems(
                Update,
                (
                    update_map_specs,
                    ime_window,
                    paste_keys,
                    type_name,
                    show_name,
                    show_code_status,
                )
                    .chain()
                    .run_if(in_state(AppState::Menu)),
            )
            .add_observer(on_menu_activate)
            .add_systems(
                OnExit(AppState::Menu),
                (despawn_all::<MenuRoot>, ime_off, clear_typing),
            );
    }
}

#[derive(Component)]
struct MenuRoot;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Title,
    NewGame,
    Worlds,
    Challenges,
    Credits,
}

/// What is being typed into, if anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Editing {
    /// The new world's name.
    NewName,
    /// Renaming a world (index into `MenuState::worlds`).
    Rename(usize),
    /// A sea code on the Challenges page.
    Code,
}

/// Which page of the title screen is showing, and what it lists.
#[derive(Resource, Default)]
pub struct MenuState {
    pub page: Page,
    /// Every world on disk, most recently played first. Read on entering the menu and after
    /// each change.
    pub worlds: Vec<WorldEntry>,
    /// The world open on the Worlds page.
    pub selected: usize,
    /// A delete waiting for its second click.
    pub confirm: Option<MenuAction>,
    pub editing: Option<Editing>,
    /// The world whose sea code was just copied, to say so on its button.
    pub copied: Option<usize>,
    /// The page to open on the next return to the title screen (instead of the title page).
    pub return_to: Option<Page>,
}

/// Typed text, kept apart from `MenuState` so a keystroke doesn't rebuild the page.
#[derive(Resource, Default)]
pub struct NameInput {
    /// The new world's name; empty means "name it after where life begins".
    pub new_name: String,
    pub rename: String,
    /// A sea code being typed or pasted on the Challenges page.
    pub code: String,
    /// Text an IME is still composing (such as a Hangul syllable being built), shown after the
    /// name but not part of it yet.
    pub preedit: String,
    /// The IME has sent text while editing, so it (not key presses) supplies characters.
    pub ime_seen: bool,
}

/// Longest world name, in characters.
const NAME_MAX: usize = 40;

/// Everything a button on the title screen can do.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum MenuAction {
    Continue,
    Page(Page),
    Start(Start),
    /// Triton's lesson in a practice sea.
    Tutorial,
    EditName,
    SelectWorld(usize),
    /// Play a world from its newest save.
    PlayWorld(usize),
    LoadSave(usize, usize),
    DeleteSave(usize, usize),
    DeleteWorld(usize),
    Rename(usize),
    /// Keep the typed name.
    RenameDone,
    RenameCancel,
    /// Start today's daily sea.
    PlayDaily,
    EditCode,
    /// Put the clipboard's text in the sea code field.
    PasteCode,
    /// Start the typed sea code.
    PlayCode,
    /// Copy a world's sea code (index into `MenuState::worlds`).
    CopyCode(usize),
}

/// The text showing a typed name.
#[derive(Component)]
struct NameText(Editing);

/// How a starting branch is shown on its card.
pub struct BranchLook {
    pub start: Start,
    pub icon: Icon,
    pub color: Color,
    pub blurb: &'static str,
    pub energy: &'static str,
    /// 1 gentle, 2 steady, 3 hard.
    pub level: usize,
}

pub const BRANCHES: [BranchLook; 7] = [
    BranchLook {
        start: Start::Vents,
        icon: Icon::Vents,
        color: ORANGE,
        blurb: "branch-blurb-vents",
        energy: "branch-energy-vents",
        level: 1,
    },
    BranchLook {
        start: Start::OpenOcean,
        icon: Icon::Ocean,
        color: BLUE,
        blurb: "branch-blurb-open",
        energy: "branch-energy-open",
        level: 1,
    },
    BranchLook {
        start: Start::Kelp,
        icon: Icon::Kelp,
        color: GREEN,
        blurb: "branch-blurb-kelp",
        energy: "branch-energy-kelp",
        level: 2,
    },
    BranchLook {
        start: Start::Seeps,
        icon: Icon::Seeps,
        color: VIOLET,
        blurb: "branch-blurb-seeps",
        energy: "branch-energy-seeps",
        level: 2,
    },
    BranchLook {
        start: Start::Reef,
        icon: Icon::Reef,
        color: PINK,
        blurb: "branch-blurb-reef",
        energy: "branch-energy-reef",
        level: 3,
    },
    BranchLook {
        start: Start::Polar,
        icon: Icon::Polar,
        color: ICE,
        blurb: "branch-blurb-polar",
        energy: "branch-energy-polar",
        level: 2,
    },
    BranchLook {
        start: Start::WhaleFall,
        icon: Icon::WhaleFall,
        color: BONE,
        blurb: "branch-blurb-whalefall",
        energy: "branch-energy-whalefall",
        level: 2,
    },
];

fn menu_changed(lang: Res<CurrentLang>, state: Res<MenuState>, notice: Res<MenuNotice>) -> bool {
    lang.is_changed() || state.is_changed() || notice.is_changed()
}

/// Arriving at the title screen (at start, or after quitting a game): start on the title page.
fn refresh_worlds(mut state: ResMut<MenuState>) {
    state.page = state.return_to.take().unwrap_or(Page::Title);
    state.worlds = Store::open().list();
    state.selected = state.selected.min(state.worlds.len().saturating_sub(1));
    state.confirm = None;
    state.editing = None;
    state.copied = None;
}

/// How long ago, in words: "just now", "5 minutes ago".
pub fn time_ago(ms: u64) -> String {
    let secs = crate::saves::now_ms().saturating_sub(ms) / 1000;
    let (id, n) = match secs {
        0..60 => return t("time-just-now"),
        60..3600 => ("time-minutes-ago", secs / 60),
        3600..86400 => ("time-hours-ago", secs / 3600),
        _ => ("time-days-ago", secs / 86400),
    };
    tf(id, &targs! { "n" => n as i64 })
}

/// "Year 3, summer".
pub fn save_when(meta: &SaveMeta) -> String {
    tf(
        "top-season",
        &targs! { "season" => i18n::season(meta.season), "year" => meta.year as i64 },
    )
}

/// The chip text and colour for a kind of save.
pub fn kind_look(kind: SaveKind) -> (String, Color) {
    match kind {
        SaveKind::Auto => (t("save-kind-auto"), BLUE),
        SaveKind::Quick => (t("save-kind-quick"), VIOLET),
        SaveKind::Manual => (t("save-kind-manual"), GOLD),
    }
}

/// The name a new world gets when the player leaves the field empty: "Hydrothermal vents 2".
fn default_name(worlds: &[WorldEntry], start: Start) -> String {
    let n = worlds.iter().filter(|w| w.meta.start == start).count() + 1;
    tf(
        "world-name-default",
        &targs! { "start" => i18n::start_label(start), "n" => n as i64 },
    )
}

#[allow(clippy::too_many_arguments)]
fn on_menu_activate(
    ev: On<Activate>,
    actions: Query<&MenuAction>,
    mut commands: Commands,
    mut state: ResMut<MenuState>,
    mut input: ResMut<NameInput>,
    mut ui: ResMut<UiState>,
    mut guide: ResMut<Guide>,
    settings: Res<Settings>,
    mut notice: ResMut<MenuNotice>,
    drag: Res<hscroll::HScrollDrag>,
    mut clipboard: ResMut<Clipboard>,
    profile: Res<Profile>,
) {
    let Ok(action) = actions.get(ev.entity).copied() else {
        return;
    };
    // The press began a drag of the branch cards, not a click on one.
    if drag.moved {
        return;
    }
    // A delete needs a second click on the same button; anything else calls it off.
    let confirmed = state.confirm == Some(action);
    if state.confirm.is_some() {
        state.confirm = None;
    }
    if !matches!(action, MenuAction::EditName | MenuAction::Start(_)) && notice.0.is_some() {
        notice.0 = None;
    }
    if !matches!(action, MenuAction::CopyCode(_)) && state.copied.is_some() {
        state.copied = None;
    }
    let store = Store::open();
    let mut load = |world: &WorldEntry, save: &SaveEntry, ui: &mut UiState, guide: &mut Guide| {
        commands.insert_resource(NewGame::Load {
            world: world.id.clone(),
            save: save.id.clone(),
        });
        let home = home_branch(world.meta.start);
        *ui = UiState {
            home,
            codex_branch: home,
            ..default()
        };
        guide.start(false);
    };
    match action {
        MenuAction::Continue => {
            if let Some((w, s)) = store.latest() {
                load(&w, &s, &mut ui, &mut guide);
            }
        }
        MenuAction::Page(p) => {
            state.page = p;
            state.editing = None;
            if p == Page::Worlds {
                state.worlds = store.list();
                state.selected = state.selected.min(state.worlds.len().saturating_sub(1));
            }
        }
        MenuAction::Start(start) => {
            let typed = input.new_name.trim();
            let name = if typed.is_empty() {
                default_name(&state.worlds, start)
            } else {
                typed.to_string()
            };
            begin(
                &mut commands,
                start,
                name,
                None,
                None,
                &mut ui,
                &mut guide,
                &settings,
            );
            input.new_name.clear();
            state.editing = None;
        }
        MenuAction::PlayDaily => {
            let day = crate::challenge::today();
            let code = SeaCode::daily(day);
            let name = tf(
                "challenge-daily-name",
                &targs! { "date" => sim::challenge::date_label(day) },
            );
            begin(
                &mut commands,
                code.start,
                name,
                Some(code),
                Some(day),
                &mut ui,
                &mut guide,
                &settings,
            );
            state.editing = None;
        }
        MenuAction::EditCode => state.editing = Some(Editing::Code),
        MenuAction::PasteCode => {
            if let Some(Ok(text)) = clipboard.fetch_text().poll_result() {
                set_code(&mut input.code, &text);
            }
            state.editing = None;
        }
        MenuAction::PlayCode => {
            if let Ok(code) = check_code(&input.code, &profile) {
                let name = tf("challenge-code-name", &targs! { "code" => code.encode() });
                begin(
                    &mut commands,
                    code.start,
                    name,
                    Some(code),
                    None,
                    &mut ui,
                    &mut guide,
                    &settings,
                );
                input.code.clear();
            }
            state.editing = None;
        }
        MenuAction::CopyCode(i) => {
            let code = state
                .worlds
                .get(i)
                .and_then(|w| crate::challenge::code_of_meta(&w.meta));
            if let Some(code) = code {
                match clipboard.set_text(code) {
                    Ok(()) => state.copied = Some(i),
                    Err(e) => warn!("could not copy the sea code: {e:?}"),
                }
            }
        }
        MenuAction::Tutorial => {
            commands.insert_resource(NewGame::Tutorial);
            state.editing = None;
            let home = home_branch(crate::sim_plugin::TUTORIAL_START);
            *ui = UiState {
                home,
                codex_branch: home,
                ..default()
            };
            // The lesson itself starts when the practice sea opens.
            guide.start(false);
        }
        MenuAction::EditName => state.editing = Some(Editing::NewName),
        MenuAction::SelectWorld(i) => {
            state.selected = i;
            state.editing = None;
        }
        MenuAction::PlayWorld(i) => {
            if let Some(w) = state.worlds.get(i)
                && let Some(s) = w.latest()
            {
                load(w, s, &mut ui, &mut guide);
            }
        }
        MenuAction::LoadSave(i, j) => {
            if let Some(w) = state.worlds.get(i)
                && let Some(s) = w.saves.get(j)
            {
                load(w, s, &mut ui, &mut guide);
            }
        }
        MenuAction::DeleteSave(..) | MenuAction::DeleteWorld(_) if !confirmed => {
            state.confirm = Some(action);
        }
        MenuAction::DeleteSave(i, j) => {
            let result = match state.worlds.get(i).and_then(|w| Some((w, w.saves.get(j)?))) {
                Some((w, s)) => store.delete_save(&w.id, &s.id),
                None => Ok(()),
            };
            if let Err(e) = result {
                notice.0 = Some(tf("delete-failed", &targs! { "error" => e.to_string() }));
            }
            state.worlds = store.list();
        }
        MenuAction::DeleteWorld(i) => {
            let result = match state.worlds.get(i) {
                Some(w) => store.delete_world(&w.id),
                None => Ok(()),
            };
            if let Err(e) = result {
                notice.0 = Some(tf("delete-failed", &targs! { "error" => e.to_string() }));
            }
            state.worlds = store.list();
            state.selected = state.selected.min(state.worlds.len().saturating_sub(1));
        }
        MenuAction::Rename(i) => {
            if let Some(w) = state.worlds.get(i) {
                input.rename = w.meta.name.clone();
                state.editing = Some(Editing::Rename(i));
            }
        }
        MenuAction::RenameDone => finish_rename(&mut state, &input, &store),
        MenuAction::RenameCancel => state.editing = None,
    }
}

/// Start a new world; a sea code makes it a challenge.
#[allow(clippy::too_many_arguments)]
fn begin(
    commands: &mut Commands,
    start: Start,
    name: String,
    code: Option<SeaCode>,
    daily: Option<i64>,
    ui: &mut UiState,
    guide: &mut Guide,
    settings: &Settings,
) {
    commands.insert_resource(NewGame::Fresh {
        start,
        name: Some(name),
        code,
        challenge: code.map(|_| crate::saves::ChallengeMeta { daily, score: None }),
    });
    let home = home_branch(start);
    *ui = UiState {
        home,
        codex_branch: home,
        ..default()
    };
    guide.start(!settings.tutorial_done);
}

/// Longest sea code text kept, dashes and all.
const CODE_MAX: usize = 20;

/// Put pasted or typed text in the code field: letters and digits, upper case, dashes kept.
fn set_code(buf: &mut String, text: &str) {
    buf.clear();
    push_code(buf, text);
}

fn push_code(buf: &mut String, text: &str) {
    for c in text.chars() {
        if buf.chars().count() >= CODE_MAX {
            break;
        }
        if c.is_ascii_alphanumeric() || c == '-' {
            buf.push(c.to_ascii_uppercase());
        }
    }
}

/// A typed sea code, if it can be played: whale fall codes need whale fall unlocked.
fn check_code(text: &str, profile: &Profile) -> Result<SeaCode, String> {
    if text.trim().is_empty() {
        return Err(t("code-empty"));
    }
    let code = SeaCode::decode(text).map_err(|e| {
        t(match e {
            CodeError::Length => "code-error-length",
            CodeError::Character => "code-error-character",
            CodeError::Checksum => "code-error-typo",
            CodeError::Newer => "code-error-newer",
            CodeError::Invalid => "code-error-invalid",
        })
    })?;
    if code.start == Start::WhaleFall && !profile.whale_fall {
        return Err(t("branch-locked-whalefall"));
    }
    Ok(code)
}

fn finish_rename(state: &mut MenuState, input: &NameInput, store: &Store) {
    if let Some(Editing::Rename(i)) = state.editing {
        let name = input.rename.trim();
        let id = state
            .worlds
            .get(i)
            .filter(|w| !name.is_empty() && name != w.meta.name)
            .map(|w| w.id.clone());
        if let Some(id) = id {
            let _ = store.rename_world(&id, name);
            state.worlds = store.list();
            // Renaming doesn't change the order, but find the world again to be sure.
            if let Some(k) = state.worlds.iter().position(|x| x.id == id) {
                state.selected = k;
            }
        }
    }
    state.editing = None;
}

/// Turn the window's input method (IME) on while a name is being edited, so Korean, Chinese
/// and other composed scripts can be typed, and put its candidate box under the field.
fn ime_window(
    state: Res<MenuState>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    fields: Query<(&NameText, &ComputedNode, &UiGlobalTransform)>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let on = state.editing.is_some();
    if window.ime_enabled != on {
        window.ime_enabled = on;
    }
    if let Some(editing) = state.editing
        && let Some((_, node, t)) = fields.iter().find(|(n, ..)| n.0 == editing)
    {
        // Node positions are physical pixels at the node's centre; the IME wants logical
        // pixels from the window's top left.
        let scale = window.scale_factor().max(0.1);
        let size = node.size();
        let at = Vec2::new(
            t.translation.x - size.x / 2.0,
            t.translation.y + size.y / 2.0,
        ) / scale;
        if window.ime_position.distance(at) > 1.0 {
            window.ime_position = at;
        }
    }
}

fn ime_off(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut w in &mut windows {
        if w.ime_enabled {
            w.ime_enabled = false;
        }
    }
}

fn clear_typing(mut state: ResMut<MenuState>, mut input: ResMut<NameInput>) {
    state.editing = None;
    input.preedit.clear();
    input.ime_seen = false;
}

/// Typing into the name being edited: committed IME text, or plain key presses where no IME is
/// running. Enter keeps the name; Esc is handled with the other Esc uses in settings.rs.
fn type_name(
    mut keys: MessageReader<KeyboardInput>,
    mut ime: MessageReader<Ime>,
    mut state: ResMut<MenuState>,
    mut input: ResMut<NameInput>,
    held: Res<ButtonInput<KeyCode>>,
) {
    // Shortcuts such as Ctrl+V type nothing (see `paste_keys`).
    let shortcut = held.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let Some(editing) = state.editing else {
        keys.clear();
        ime.clear();
        if !input.preedit.is_empty() || input.ime_seen {
            input.preedit.clear();
            input.ime_seen = false;
        }
        return;
    };
    let input = &mut *input;
    let buf = match editing {
        Editing::NewName => &mut input.new_name,
        Editing::Rename(_) => &mut input.rename,
        Editing::Code => &mut input.code,
    };
    let push = |buf: &mut String, text: &str| {
        if editing == Editing::Code {
            push_code(buf, text);
            return;
        }
        for c in text.chars().filter(|c| !c.is_control()) {
            if buf.chars().count() < NAME_MAX {
                buf.push(c);
            }
        }
    };
    // Whether a composition was under way before this frame's IME events: keys pressed while
    // composing (Backspace, Enter) belong to the IME.
    let was_composing = !input.preedit.is_empty();
    for ev in ime.read() {
        match ev {
            Ime::Preedit { value, .. } => {
                input.ime_seen = true;
                input.preedit.clone_from(value);
            }
            Ime::Commit { value, .. } => {
                input.ime_seen = true;
                input.preedit.clear();
                push(buf, value);
            }
            Ime::Enabled { .. } | Ime::Disabled { .. } => {}
        }
    }
    let mut done = false;
    for k in keys.read() {
        if k.state != ButtonState::Pressed || was_composing || !input.preedit.is_empty() {
            continue;
        }
        match &k.logical_key {
            Key::Enter => done = true,
            Key::Backspace => {
                buf.pop();
            }
            // With an IME running, characters arrive as commits above; taking them here too
            // would type each one twice.
            _ if input.ime_seen || shortcut => {}
            _ => {
                if let Some(text) = &k.text {
                    push(buf, text);
                }
            }
        }
    }
    if done {
        input.preedit.clear();
        match editing {
            Editing::NewName | Editing::Code => state.editing = None,
            Editing::Rename(_) => finish_rename(&mut state, input, &Store::open()),
        }
    }
}

/// Keep the name fields showing what has been typed, with a caret while editing.
fn show_name(
    state: Res<MenuState>,
    input: Res<NameInput>,
    mut q: Query<(&NameText, &mut Text, &mut TextColor)>,
    time: Res<Time>,
) {
    let caret = if ((time.elapsed_secs() * 2.0) as u32).is_multiple_of(2) {
        "|"
    } else {
        " "
    };
    for (which, mut text, mut color) in &mut q {
        let editing = state.editing == Some(which.0);
        let buf = match which.0 {
            Editing::NewName => &input.new_name,
            Editing::Rename(_) => &input.rename,
            Editing::Code => &input.code,
        };
        let (s, c) = if editing {
            (format!("{buf}{}{caret}", input.preedit), INK)
        } else if buf.is_empty() {
            (
                t(if which.0 == Editing::Code {
                    "code-placeholder"
                } else {
                    "world-name-placeholder"
                }),
                QUIET,
            )
        } else {
            (buf.clone(), INK)
        };
        if text.0 != s {
            text.0 = s;
        }
        if color.0 != c {
            color.0 = c;
        }
    }
}

/// Ctrl+V (Cmd+V on a Mac) pastes into the sea code field while it is being edited.
fn paste_keys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<MenuState>,
    mut input: ResMut<NameInput>,
    mut clipboard: ResMut<Clipboard>,
) {
    let held = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    if state.editing == Some(Editing::Code)
        && held
        && keys.just_pressed(KeyCode::KeyV)
        && let Some(Ok(text)) = clipboard.fetch_text().poll_result()
    {
        let mut buf = input.code.clone();
        push_code(&mut buf, &text);
        input.code = buf;
    }
}

/// The line under the sea code field: what sea the code makes, or what's wrong with it.
#[derive(Component)]
struct CodeStatus;

fn show_code_status(
    input: Res<NameInput>,
    profile: Res<Profile>,
    lang: Res<CurrentLang>,
    mut q: Query<(&mut Text, &mut TextColor), With<CodeStatus>>,
) {
    if !input.is_changed() && !lang.is_changed() && !profile.is_changed() {
        // Rebuilt pages start empty: fill them in too.
        if q.iter().all(|(t, _)| !t.0.is_empty()) {
            return;
        }
    }
    let (line, color) = match check_code(&input.code, &profile) {
        Ok(code) => {
            let ok = tf(
                "code-ok",
                &targs! {
                    "start" => i18n::start_label(code.start),
                    "size" => format!("{0}x{0}", code.size),
                },
            );
            // Still playable, but it won't be the sea the friend played.
            match crate::challenge::mods_warning(&code) {
                Some(w) => (format!("{ok}\n{w}"), GOLD_SOFT),
                None => (ok, GREEN),
            }
        }
        Err(e) if input.code.trim().is_empty() => (e, QUIET),
        Err(e) => (e, GOLD_SOFT),
    };
    for (mut text, mut c) in &mut q {
        if text.0 != line {
            text.0 = line.clone();
        }
        if c.0 != color {
            c.0 = color;
        }
    }
}

// ---------------------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn spawn_menu(
    mut commands: Commands,
    old: Query<Entity, With<MenuRoot>>,
    icons: Res<Icons>,
    lang: Res<CurrentLang>,
    profile: Res<Profile>,
    data: Res<DataRes>,
    state: Res<MenuState>,
    notice: Res<MenuNotice>,
    settings: Res<Settings>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let root = commands
        .spawn((
            MenuRoot,
            BlocksWorld,
            // Scrolls when the screen is too short for it (the interface also shrinks to fit
            // small screens, see `settings::fit_scale`).
            ScrollArea,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::new(px(24), px(24), px(20), px(20)),
                row_gap: px(14),
                overflow: Overflow::scroll_y(),
                // Without this the widest row (the branch cards) sets the screen's minimum
                // width, and on a narrow screen the page runs off both sides.
                min_width: px(0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.027, 0.067, 0.122)),
        ))
        .id();
    commands.entity(root).with_children(|r| {
        if let Some(n) = &notice.0 {
            r.spawn((
                Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(14), px(8)),
                    max_width: px(900),
                    ..panel_node(10.0)
                },
                BackgroundColor(alpha(RED, 0.12)),
                BorderColor::all(alpha(RED, 0.5)),
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Warn, 16.0, RED));
                b.spawn(text(n.clone(), 14.0, INK));
            });
        }
        match state.page {
            Page::Title => title_page(
                r,
                &icons,
                &lang,
                &profile,
                &data,
                &state,
                settings.tutorial_done,
            ),
            Page::NewGame => new_game_page(r, &icons, &profile, &state),
            Page::Worlds => worlds_page(r, &icons, &state),
            Page::Challenges => challenges_page(r, &icons, &state),
            Page::Credits => {
                page_header(r, &icons, t("credits-title"));
                super::credits::credits_page(r, &icons);
            }
        }
    });
}

/// The game's name, big, with Poseidon over it.
fn title_block(r: &mut ChildSpawnerCommands, icons: &Icons, size: f32) {
    r.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(2),
        margin: UiRect::top(px(8)),
        ..default()
    })
    .with_children(|title| {
        title
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            })
            .with_children(|k| {
                k.spawn(icons.node(Icon::Trident, 22.0, TEAL));
                k.spawn(heading(t("menu-kicker"), 18.0, TEAL_SOFT));
            });
        title.spawn(heading(t("menu-title"), size, INK));
    });
}

/// A wide button on the title page: icon, label, and an optional second line.
#[allow(clippy::too_many_arguments)]
fn big_button(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: impl Component,
    look: ButtonLook,
    icon: Icon,
    label_text: String,
    sub: Option<String>,
    ink: Color,
) {
    r.spawn(button_base(
        action,
        look,
        Node {
            width: px(420),
            min_height: px(52),
            padding: UiRect::axes(px(18), px(8)),
            column_gap: px(14),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
    ))
    .with_children(|b| {
        b.spawn(icons.node(icon, 20.0, ink));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|c| {
            c.spawn(heading(label_text, 17.0, ink));
            if let Some(s) = sub {
                c.spawn(text(
                    s,
                    13.0,
                    if ink == ON_ACCENT { ON_ACCENT } else { QUIET },
                ));
            }
        });
    });
}

fn title_page(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    lang: &CurrentLang,
    profile: &Profile,
    data: &DataRes,
    state: &MenuState,
    tutorial_done: bool,
) {
    r.spawn(Node {
        flex_grow: 0.6,
        ..default()
    });
    title_block(r, icons, 72.0);
    r.spawn((
        text(t("menu-intro"), 18.0, BODY),
        TextLayout::justify(Justify::Center),
        Node {
            max_width: px(760),
            ..default()
        },
    ));
    if !profile.laurels.is_empty() {
        r.spawn(Node {
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|l| {
            l.spawn(icons.node(Icon::Laurel, 18.0, GOLD));
            l.spawn(text(
                tf(
                    "menu-laurels",
                    &targs! {
                        "count" => profile.laurels.len() as i64,
                        "glory" => (profile.laurels.len() as f64 * data.0.endgames.laurel_glory).round() as i64,
                    },
                ),
                14.0,
                GOLD_SOFT,
            ));
        });
    }
    // The newest save anywhere is what Continue loads.
    let latest = state
        .worlds
        .iter()
        .filter_map(|w| w.latest().map(|s| (w, s)))
        .max_by_key(|(_, s)| s.meta.written);
    r.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(10),
        margin: UiRect::top(px(18)),
        ..default()
    })
    .with_children(|col| {
        if let Some((w, s)) = latest {
            big_button(
                col,
                icons,
                MenuAction::Continue,
                ButtonLook::PRIMARY,
                Icon::Play,
                t("menu-continue"),
                Some(format!("{} · {}", w.meta.name, save_when(&s.meta))),
                ON_ACCENT,
            );
        }
        // A first-time player is offered Triton's lesson first.
        let first_time = latest.is_none() && !tutorial_done;
        let lesson = |col: &mut ChildSpawnerCommands, look: ButtonLook, ink: Color| {
            big_button(
                col,
                icons,
                MenuAction::Tutorial,
                look,
                Icon::Conch,
                t("menu-tutorial"),
                Some(t("menu-tutorial-sub")),
                ink,
            );
        };
        if first_time {
            lesson(col, ButtonLook::PRIMARY, ON_ACCENT);
        }
        let quiet_new = latest.is_some() || first_time;
        big_button(
            col,
            icons,
            MenuAction::Page(Page::NewGame),
            if quiet_new {
                ButtonLook {
                    normal: alpha(TEAL, 0.14),
                    border: alpha(TEAL, 0.6),
                    ..ButtonLook::OUTLINE
                }
            } else {
                ButtonLook::PRIMARY
            },
            Icon::Plus,
            t("menu-new-game"),
            Some(t("menu-new-game-sub")),
            if quiet_new { INK } else { ON_ACCENT },
        );
        if !state.worlds.is_empty() {
            big_button(
                col,
                icons,
                MenuAction::Page(Page::Worlds),
                ButtonLook {
                    normal: PANEL,
                    ..ButtonLook::OUTLINE
                },
                Icon::Folder,
                t("menu-worlds"),
                Some(tf(
                    "menu-worlds-sub",
                    &targs! { "count" => state.worlds.len() as i64 },
                )),
                INK,
            );
        }
        big_button(
            col,
            icons,
            MenuAction::Page(Page::Challenges),
            ButtonLook {
                normal: PANEL,
                ..ButtonLook::OUTLINE
            },
            Icon::Glory,
            t("menu-challenges"),
            Some(t("menu-challenges-sub")),
            INK,
        );
        if !first_time {
            lesson(
                col,
                ButtonLook {
                    normal: PANEL,
                    ..ButtonLook::OUTLINE
                },
                INK,
            );
        }
        col.spawn(Node {
            column_gap: px(10),
            width: px(420),
            ..default()
        })
        .with_children(|row| {
            let look = ButtonLook {
                normal: PANEL,
                ..ButtonLook::OUTLINE
            };
            let node = || Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                ..row_node(46.0)
            };
            row.spawn(button_base(UiAction::OpenAchievements, look, node()))
                .with_children(|b| {
                    b.spawn(icons.node(Icon::Laurel, 18.0, GOLD));
                    b.spawn(text(t("ach-open"), 15.0, INK));
                });
            for (icon, label_text) in [
                (Icon::Gear, t("settings-open")),
                (Icon::Globe, i18n::endonym(lang.0).to_string()),
            ] {
                row.spawn(button_base(SettingsAction::Open, look, node()))
                    .with_children(|b| {
                        b.spawn(icons.node(icon, 18.0, INK));
                        b.spawn(text(label_text, 15.0, INK));
                    });
            }
        });
        col.spawn(button_base(
            MenuAction::Page(Page::Credits),
            ButtonLook::GHOST,
            row_node(34.0),
        ))
        .with_children(|b| {
            b.spawn(text(
                tf(
                    "credits-open",
                    &targs! { "version" => super::credits::VERSION },
                ),
                13.0,
                QUIET,
            ));
        });
    });
    r.spawn(Node {
        flex_grow: 1.0,
        ..default()
    });
}

/// "< Back" and a page title.
fn page_header(r: &mut ChildSpawnerCommands, icons: &Icons, title: String) {
    r.spawn(Node {
        width: percent(100),
        max_width: px(1400),
        align_items: AlignItems::Center,
        column_gap: px(16),
        ..default()
    })
    .with_children(|h| {
        h.spawn(button_base(
            MenuAction::Page(Page::Title),
            ButtonLook::OUTLINE,
            row_node(40.0),
        ))
        .with_children(|b| {
            b.spawn(icons.node(Icon::ChevronLeft, 18.0, INK));
            b.spawn(text(t("menu-back"), 15.0, INK));
        });
        h.spawn(heading(title, 30.0, INK));
        h.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        h.spawn(Node {
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|k| {
            k.spawn(icons.node(Icon::Trident, 18.0, TEAL));
            k.spawn(heading(t("menu-title"), 16.0, TEAL_SOFT));
        });
    });
}

/// A field showing a typed name; click to type into it.
fn name_field(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: MenuAction,
    which: Editing,
    editing: bool,
    width: f32,
) {
    r.spawn(button_base(
        action,
        ButtonLook {
            normal: alpha(Color::BLACK, 0.25),
            hover: alpha(Color::BLACK, 0.35),
            active: alpha(Color::BLACK, 0.35),
            border: if editing { TEAL } else { LINE_STRONG },
            border_active: TEAL,
        },
        Node {
            width: px(width),
            height: px(42),
            padding: UiRect::horizontal(px(12)),
            column_gap: px(10),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
    ))
    .with_children(|f| {
        f.spawn(icons.node(Icon::Edit, 16.0, if editing { TEAL } else { QUIET }));
        f.spawn((NameText(which), text("", 16.0, INK)));
    });
}

fn new_game_page(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    profile: &Profile,
    state: &MenuState,
) {
    page_header(r, icons, t("menu-new-game"));
    // The world's name and the map size share a row, so the cards keep their height on a
    // short screen without the page scrolling.
    r.spawn(Node {
        column_gap: px(40),
        row_gap: px(12),
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexStart,
        width: percent(100),
        max_width: px(1400),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|top| {
        top.spawn(Node {
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(label(t("world-name"), QUIET));
            name_field(
                row,
                icons,
                MenuAction::EditName,
                Editing::NewName,
                state.editing == Some(Editing::NewName),
                420.0,
            );
        });
        map_size_picker(top);
    });
    r.spawn(label(t("menu-choose"), QUIET));
    // One card per starting branch, in one row that scrolls sideways on a narrow screen.
    let row = hscroll::spawn(r, 1400.0, 16.0);
    r.commands().entity(row).with_children(|row| {
        for b in &BRANCHES {
            let locked = b.start == Start::WhaleFall && !profile.whale_fall;
            branch_card(row, b, icons, locked);
        }
    });
}

/// Map size for a new game, with what it asks of the computer.
fn map_size_picker(r: &mut ChildSpawnerCommands) {
    r.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(6),
        ..default()
    })
    .with_children(|col| {
        col.spawn(Node {
            column_gap: px(12),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(label(t("map-size"), QUIET));
            row.spawn((
                Node {
                    column_gap: px(4),
                    padding: UiRect::all(px(4)),
                    ..panel_node(12.0)
                },
                BackgroundColor(PANEL),
                BorderColor::all(LINE),
            ))
            .with_children(|seg| {
                for (n, key, ..) in MAP_SIZES {
                    seg.spawn(button_base(
                        UiAction::MapSize(n),
                        ButtonLook::SEGMENT,
                        Node {
                            min_width: px(104),
                            ..row_node(36.0)
                        },
                    ))
                    .with_children(|b| {
                        b.spawn(heading(t(key), 14.0, INK));
                        b.spawn(text(format!("{n}x{n}"), 12.0, QUIET));
                    });
                }
            });
        });
        col.spawn((
            MapSpecs,
            text("", 12.0, QUIET),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: px(540),
                ..default()
            },
        ));
    });
}

fn worlds_page(r: &mut ChildSpawnerCommands, icons: &Icons, state: &MenuState) {
    page_header(r, icons, t("menu-worlds"));
    if state.worlds.is_empty() {
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            margin: UiRect::top(px(60)),
            ..default()
        })
        .with_children(|c| {
            c.spawn(text(t("worlds-empty"), 18.0, BODY));
            big_button(
                c,
                icons,
                MenuAction::Page(Page::NewGame),
                ButtonLook::PRIMARY,
                Icon::Plus,
                t("menu-new-game"),
                None,
                ON_ACCENT,
            );
        });
        return;
    }
    r.spawn(Node {
        width: percent(100),
        max_width: px(1400),
        flex_grow: 1.0,
        min_height: px(0),
        column_gap: px(18),
        margin: UiRect::top(px(6)),
        ..default()
    })
    .with_children(|cols| {
        // Every world.
        cols.spawn(Node {
            width: px(440),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            overflow: Overflow::scroll_y(),
            ..default()
        })
        .with_children(|list| {
            for (i, w) in state.worlds.iter().enumerate() {
                world_card(list, icons, i, w, i == state.selected);
            }
        });
        // The chosen world and its saves.
        if let Some(w) = state.worlds.get(state.selected) {
            cols.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    padding: UiRect::all(px(20)),
                    ..panel_node(16.0)
                },
                BackgroundColor(PANEL),
                BorderColor::all(LINE),
            ))
            .with_children(|p| world_detail(p, icons, state, state.selected, w));
        }
    });
}

/// A panel on the Challenges page.
fn challenge_panel(r: &mut ChildSpawnerCommands, body: impl FnOnce(&mut ChildSpawnerCommands)) {
    r.spawn((
        Node {
            width: px(520),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            padding: UiRect::all(px(22)),
            ..panel_node(16.0)
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(body);
}

/// A wide primary button with an icon.
fn primary_button(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: MenuAction,
    label_text: String,
) {
    r.spawn(button_base(action, ButtonLook::PRIMARY, row_node(46.0)))
        .with_children(|b| {
            b.spawn(icons.node(Icon::Play, 16.0, ON_ACCENT));
            b.spawn(heading(label_text, 16.0, ON_ACCENT));
        });
}

/// The Challenges page: today's daily sea, a field for a friend's sea code, and the
/// challenges played so far with their scores.
fn challenges_page(r: &mut ChildSpawnerCommands, icons: &Icons, state: &MenuState) {
    use crate::challenge::{CHALLENGE_YEARS, status_line};
    page_header(r, icons, t("menu-challenges"));
    let day = crate::challenge::today();
    let daily = SeaCode::daily(day);
    let date = sim::challenge::date_label(day);
    r.spawn((
        text(
            tf(
                "challenge-intro",
                &targs! { "years" => CHALLENGE_YEARS as i64 },
            ),
            15.0,
            BODY,
        ),
        TextLayout::justify(Justify::Center),
        Node {
            max_width: px(900),
            ..default()
        },
    ));
    r.spawn(Node {
        column_gap: px(20),
        row_gap: px(20),
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Stretch,
        width: percent(100),
        max_width: px(1400),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        // Today's sea.
        challenge_panel(row, |p| {
            p.spawn(label(
                tf("challenge-daily-title", &targs! { "date" => date.clone() }),
                TEAL_SOFT,
            ));
            p.spawn(Node {
                column_gap: px(14),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|h| {
                let (icon, color) = branch_look(home_branch(daily.start));
                h.spawn(icons.tile(icon, 52.0, color, 14.0));
                h.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    ..default()
                })
                .with_children(|n| {
                    n.spawn(heading(i18n::start_label(daily.start), 24.0, INK));
                    n.spawn(text(
                        tf(
                            "challenge-sea-line",
                            &targs! {
                                "size" => format!("{0}x{0}", daily.size),
                                "code" => daily.with_mods(crate::mods::get().fingerprint).encode(),
                            },
                        ),
                        13.0,
                        QUIET,
                    ));
                });
            });
            p.spawn((
                text(
                    tf(
                        "challenge-daily-rules",
                        &targs! { "years" => CHALLENGE_YEARS as i64 },
                    ),
                    14.0,
                    BODY,
                ),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            // Mods that change the data change today's sea too.
            if crate::mods::get().fingerprint.is_some() {
                p.spawn(text(t("challenge-daily-mods"), 13.0, GOLD_SOFT));
            }
            // How today has gone so far.
            let today: Vec<_> = state
                .worlds
                .iter()
                .enumerate()
                .filter(|(_, w)| w.meta.challenge.as_ref().and_then(|c| c.daily) == Some(day))
                .collect();
            if let Some(best) = today
                .iter()
                .filter_map(|(_, w)| w.meta.challenge.as_ref()?.score)
                .max()
            {
                p.spawn(Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|l| {
                    l.spawn(icons.node(Icon::Laurel, 18.0, GOLD));
                    l.spawn(heading(
                        tf("challenge-best-today", &targs! { "glory" => best as i64 }),
                        16.0,
                        GOLD_SOFT,
                    ));
                });
            }
            p.spawn(Node {
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|a| {
                primary_button(a, icons, MenuAction::PlayDaily, t("challenge-play-daily"));
                // Pick up today's sea where it was left, if it isn't scored yet.
                let open = today.iter().find(|(_, w)| {
                    w.latest().is_some()
                        && w.meta.challenge.as_ref().is_some_and(|c| c.score.is_none())
                });
                if let Some((i, _)) = open {
                    small_button(
                        a,
                        icons,
                        MenuAction::PlayWorld(*i),
                        None,
                        t("challenge-continue-daily"),
                        INK,
                    );
                }
            });
        });
        // A friend's code.
        challenge_panel(row, |p| {
            p.spawn(label(t("challenge-code-title"), TEAL_SOFT));
            p.spawn(text(t("challenge-code-text"), 14.0, BODY));
            p.spawn(Node {
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|f| {
                name_field(
                    f,
                    icons,
                    MenuAction::EditCode,
                    Editing::Code,
                    state.editing == Some(Editing::Code),
                    330.0,
                );
                small_button(f, icons, MenuAction::PasteCode, None, t("code-paste"), INK);
            });
            p.spawn((CodeStatus, text("", 14.0, QUIET)));
            p.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            p.spawn(Node::default()).with_children(|a| {
                primary_button(a, icons, MenuAction::PlayCode, t("challenge-play-code"));
            });
            p.spawn(text(t("challenge-share-hint"), 13.0, QUIET));
        });
    });
    // Challenges played so far.
    let played: Vec<_> = state
        .worlds
        .iter()
        .enumerate()
        .filter_map(|(i, w)| Some((i, w, w.meta.challenge.as_ref()?)))
        .take(6)
        .collect();
    if played.is_empty() {
        return;
    }
    r.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        width: percent(100),
        max_width: px(1060),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|list| {
        list.spawn(label(t("challenge-played"), QUIET));
        for (i, w, ch) in played {
            list.spawn((
                Node {
                    column_gap: px(12),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(12), px(8)),
                    flex_shrink: 0.0,
                    ..panel_node(10.0)
                },
                BackgroundColor(CARD),
                BorderColor::all(LINE),
            ))
            .with_children(|row| {
                let (icon, color) = branch_look(home_branch(w.meta.start));
                row.spawn(icons.tile(icon, 34.0, color, 9.0));
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|c| {
                    c.spawn(text(w.meta.name.clone(), 15.0, INK));
                    c.spawn(text(
                        format!(
                            "{} · {}",
                            i18n::start_label(w.meta.start),
                            crate::challenge::code_of_meta(&w.meta).unwrap_or_default()
                        ),
                        12.0,
                        QUIET,
                    ));
                });
                row.spawn(text(
                    status_line(ch, None),
                    14.0,
                    if ch.score.is_some() { GOLD_SOFT } else { BODY },
                ));
                if w.latest().is_some() {
                    small_button(
                        row,
                        icons,
                        MenuAction::PlayWorld(i),
                        Some(Icon::Play),
                        t("world-play"),
                        TEAL,
                    );
                }
            });
        }
    });
}

fn world_card(
    list: &mut ChildSpawnerCommands,
    icons: &Icons,
    i: usize,
    w: &WorldEntry,
    chosen: bool,
) {
    let (icon, color) = branch_look(home_branch(w.meta.start));
    let look = if chosen {
        ButtonLook {
            normal: alpha(TEAL, 0.12),
            border: TEAL,
            ..ButtonLook::CARD
        }
    } else {
        ButtonLook::CARD
    };
    list.spawn(button_base(
        MenuAction::SelectWorld(i),
        look,
        Node {
            column_gap: px(14),
            padding: UiRect::all(px(14)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(14)),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|c| {
        c.spawn(icons.tile(icon, 46.0, color, 12.0));
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|t2| {
            t2.spawn(heading(w.meta.name.clone(), 17.0, INK));
            let where_ = match w.latest() {
                Some(s) => format!(
                    "{} · {}",
                    i18n::start_label(w.meta.start),
                    save_when(&s.meta)
                ),
                None => i18n::start_label(w.meta.start),
            };
            t2.spawn(text(where_, 13.0, BODY));
            t2.spawn(text(
                tf(
                    "world-card-line",
                    &targs! {
                        "ago" => time_ago(w.meta.last_played),
                        "count" => w.saves.len() as i64,
                    },
                ),
                12.0,
                QUIET,
            ));
        });
        if chosen {
            c.spawn(icons.node(Icon::ChevronRight, 18.0, TEAL));
        }
    });
}

fn world_detail(
    p: &mut ChildSpawnerCommands,
    icons: &Icons,
    state: &MenuState,
    i: usize,
    w: &WorldEntry,
) {
    let (icon, color) = branch_look(home_branch(w.meta.start));
    // Name (or the rename field), then what kind of sea it is.
    p.spawn(Node {
        column_gap: px(14),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|h| {
        h.spawn(icons.tile(icon, 52.0, color, 14.0));
        if state.editing == Some(Editing::Rename(i)) {
            name_field(
                h,
                icons,
                MenuAction::Rename(i),
                Editing::Rename(i),
                true,
                360.0,
            );
            small_button(
                h,
                icons,
                MenuAction::RenameDone,
                Some(Icon::Check),
                t("world-rename-done"),
                TEAL,
            );
            small_button(
                h,
                icons,
                MenuAction::RenameCancel,
                None,
                t("world-rename-cancel"),
                INK,
            );
        } else {
            h.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                flex_grow: 1.0,
                ..default()
            })
            .with_children(|n| {
                n.spawn(heading(w.meta.name.clone(), 26.0, INK));
                n.spawn(text(
                    tf(
                        "world-detail-line",
                        &targs! {
                            "start" => i18n::start_label(w.meta.start),
                            "size" => format!("{0}x{0}", w.meta.map_size),
                            "ago" => time_ago(w.meta.created),
                        },
                    ),
                    13.0,
                    QUIET,
                ));
            });
            small_button(
                h,
                icons,
                MenuAction::Rename(i),
                Some(Icon::Edit),
                t("world-rename"),
                INK,
            );
        }
    });
    // The sea's code, to share, and how its challenge went.
    if let Some(code) = crate::challenge::code_of_meta(&w.meta) {
        p.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..default()
        })
        .with_children(|c| {
            c.spawn(text(t("sea-code"), 13.0, QUIET));
            c.spawn(heading(code, 16.0, TEAL_SOFT));
            let copied = state.copied == Some(i);
            small_button(
                c,
                icons,
                MenuAction::CopyCode(i),
                copied.then_some(Icon::Check),
                t(if copied { "code-copied" } else { "code-copy" }),
                if copied { GREEN } else { INK },
            );
            if let Some(ch) = &w.meta.challenge {
                c.spawn(chip(crate::challenge::kind_label(ch), GOLD, true));
                c.spawn(text(
                    crate::challenge::status_line(ch, None),
                    13.0,
                    if ch.score.is_some() { GOLD_SOFT } else { BODY },
                ));
            }
        });
    }
    // Play from the newest save, or delete the whole world.
    p.spawn(Node {
        column_gap: px(10),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|a| {
        if w.latest().is_some() {
            a.spawn(button_base(
                MenuAction::PlayWorld(i),
                ButtonLook::PRIMARY,
                row_node(44.0),
            ))
            .with_children(|b| {
                b.spawn(icons.node(Icon::Play, 16.0, ON_ACCENT));
                b.spawn(heading(t("world-play"), 16.0, ON_ACCENT));
            });
        }
        a.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        let confirming = state.confirm == Some(MenuAction::DeleteWorld(i));
        small_button(
            a,
            icons,
            MenuAction::DeleteWorld(i),
            Some(Icon::Trash),
            t(if confirming {
                "world-delete-confirm"
            } else {
                "world-delete"
            }),
            if confirming { RED } else { QUIET },
        );
    });
    p.spawn(label(t("world-saves"), QUIET));
    if w.saves.is_empty() {
        p.spawn(text(t("world-no-saves"), 14.0, BODY));
        return;
    }
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        overflow: Overflow::scroll_y(),
        flex_grow: 1.0,
        min_height: px(0),
        ..default()
    })
    .with_children(|list| {
        for (j, s) in w.saves.iter().enumerate() {
            save_row(
                list,
                icons,
                state,
                MenuAction::LoadSave(i, j),
                MenuAction::DeleteSave(i, j),
                s,
            );
        }
    });
}

/// One save: its kind, when in the sea's time and ours, and Load / Delete.
fn save_row(
    list: &mut ChildSpawnerCommands,
    icons: &Icons,
    state: &MenuState,
    load: impl Component,
    delete: MenuAction,
    s: &SaveEntry,
) {
    list.spawn((
        Node {
            column_gap: px(12),
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(12), px(8)),
            flex_shrink: 0.0,
            ..panel_node(10.0)
        },
        BackgroundColor(CARD),
        BorderColor::all(LINE),
    ))
    .with_children(|row| {
        let (kind, color) = kind_look(s.meta.kind);
        row.spawn((
            Node {
                width: px(110),
                flex_shrink: 0.0,
                ..default()
            },
            children![chip(kind, color, false)],
        ));
        row.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|c| {
            c.spawn(text(save_when(&s.meta), 15.0, INK));
            c.spawn(text(
                tf(
                    "save-row-line",
                    &targs! {
                        "ago" => time_ago(s.meta.written),
                        "glory" => s.meta.glory.round() as i64,
                    },
                ),
                12.0,
                QUIET,
            ));
        });
        small_button(row, icons, load, Some(Icon::Play), t("save-load"), TEAL);
        let confirming = state.confirm == Some(delete);
        small_button(
            row,
            icons,
            delete,
            Some(Icon::Trash),
            if confirming {
                t("save-delete-confirm")
            } else {
                String::new()
            },
            if confirming { RED } else { QUIET },
        );
    });
}

/// A small outlined button: optional icon, optional label.
pub fn small_button(
    r: &mut ChildSpawnerCommands,
    icons: &Icons,
    action: impl Component,
    icon: Option<Icon>,
    label_text: String,
    ink: Color,
) {
    let mut node = row_node(36.0);
    if label_text.is_empty() {
        node.width = px(36);
        node.padding = UiRect::ZERO;
    }
    r.spawn(button_base(action, ButtonLook::OUTLINE, node))
        .with_children(|b| {
            if let Some(i) = icon {
                b.spawn(icons.node(i, 16.0, ink));
            }
            if !label_text.is_empty() {
                b.spawn(text(label_text, 14.0, ink));
            }
        });
}

#[derive(Component)]
struct MapSpecs;

/// Recommended specs for the chosen map size, under the size buttons.
fn update_map_specs(size: Res<MapSize>, mut q: Query<&mut Text, With<MapSpecs>>) {
    let (cores, ram, gpu) = MAP_SIZES
        .iter()
        .find(|m| m.0 >= size.0)
        .or(MAP_SIZES.last())
        .map(|m| (m.2, m.3, m.4))
        .unwrap_or((4, 8, true));
    let line = tf(
        "map-specs",
        &targs! {
            "cores" => cores as i64,
            "ram" => ram as i64,
            "gpu" => t(if gpu { "map-gpu-dedicated" } else { "map-gpu-integrated" }),
        },
    );
    let full = format!("{line} {}", t("map-specs-note"));
    for mut text in &mut q {
        if text.0 != full {
            text.0 = full.clone();
        }
    }
}

fn branch_card(parent: &mut ChildSpawnerCommands, b: &BranchLook, icons: &Icons, locked: bool) {
    let look = ButtonLook {
        normal: alpha(Color::srgb(0.039, 0.094, 0.165), 0.92),
        hover: alpha(Color::srgb(0.063, 0.149, 0.243), 0.96),
        border: LINE,
        border_active: TEAL,
        ..ButtonLook::CARD
    };
    let node = Node {
        width: px(212),
        flex_shrink: 0.0,
        min_height: px(300),
        flex_direction: FlexDirection::Column,
        row_gap: px(12),
        padding: UiRect::new(px(18), px(18), px(24), px(18)),
        border_radius: BorderRadius::all(px(16)),
        ..default()
    };
    if locked {
        // Not a button yet: dimmed, with what unlocks it.
        parent
            .spawn((
                Node {
                    border: UiRect::all(px(1)),
                    ..node
                },
                BackgroundColor(alpha(Color::srgb(0.039, 0.094, 0.165), 0.6)),
                BorderColor::all(LINE),
            ))
            .with_children(|c| {
                c.spawn(icons.tile(b.icon, 56.0, alpha(b.color, 0.35), 14.0));
                c.spawn(heading(i18n::start_label(b.start), 22.0, QUIET));
                c.spawn((
                    text(t("branch-locked-whalefall"), 14.0, QUIET),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
            });
        return;
    }
    parent
        .spawn(button_base(MenuAction::Start(b.start), look, node))
        .with_children(|c| {
            if b.start == Start::Vents {
                c.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(-12),
                        left: px(18),
                        padding: UiRect::axes(px(10), px(3)),
                        border_radius: BorderRadius::all(px(999)),
                        ..default()
                    },
                    BackgroundColor(TEAL),
                    children![heading(t("menu-suggested"), 12.0, ON_ACCENT)],
                ));
            }
            c.spawn(icons.tile(b.icon, 56.0, b.color, 14.0));
            c.spawn(heading(i18n::start_label(b.start), 22.0, INK));
            c.spawn((
                text(t(b.blurb), 14.0, BODY),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            c.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            })
            .with_children(|d| {
                for i in 0..3 {
                    d.spawn((
                        Node {
                            width: px(18),
                            height: px(6),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(if i < b.level { TEAL } else { LINE }),
                    ));
                }
                d.spawn(text(
                    t(
                        ["difficulty-gentle", "difficulty-steady", "difficulty-hard"]
                            [b.level.clamp(1, 3) - 1],
                    ),
                    13.0,
                    BODY,
                ));
            });
            c.spawn(text(
                tf("branch-energy", &targs! { "energy" => t(b.energy) }),
                12.0,
                QUIET,
            ));
        });
}
