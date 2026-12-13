//! Updates: check GitHub for a newer release, download it, check it, and install it once the
//! player says so.
//!
//! - On start (unless turned off in Settings > General) a background thread fetches the
//!   newest release's `latest.json` (see [`manifest`]). Settings also has "Check now".
//! - A newer version shows a card on the title screen. Nothing downloads until the player
//!   picks Download, and nothing installs until they pick Install and restart.
//! - Downloads land in the user's cache folder and are checked against the size and SHA-256
//!   in the manifest before use. How the update installs depends on how the game was
//!   installed; see [`install`].
//!
//! Switches:
//! - Cargo feature `updater` (on by default). Store builds (Steam) build without it: no
//!   network code at all, and Settings says the store handles updates.
//! - An `install-kind` file in the assets folder, written by the release packaging (`msi`,
//!   `dmg`, `deb`, `rpm`, `archive`; `steam` turns updates off). Without one (a source build)
//!   the game only points at the releases page.
//! - `SEA_KEEPER_NO_UPDATES=1` turns checks off. `SEA_KEEPER_UPDATE_URL` points at a test
//!   manifest (its files sit next to it). `SEA_KEEPER_INSTALL_KIND` overrides the file.

// Without the updater feature most of this is never reached.
#![cfg_attr(
    not(all(
        feature = "updater",
        not(any(target_os = "android", target_os = "ios"))
    )),
    allow(dead_code)
)]

pub mod install;
pub mod manifest;
#[cfg(all(
    feature = "updater",
    not(any(target_os = "android", target_os = "ios"))
))]
mod net;

use crate::AppState;
use crate::i18n::{CurrentLang, t, tf};
use crate::settings::{Settings, SettingsScreen};
use crate::ui::theme::{
    BODY, ButtonLook, GOLD, INK, LINE, PANEL_SOLID, QUIET, RED, TEAL, button_base, heading,
    panel_node, text,
};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use install::{Manual, Outcome};
use manifest::{FileEntry, InstallKind, Version};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// A newer release, and the file that updates this copy (if it can update itself).
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub version: Version,
    pub file: Option<FileEntry>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    Network,
    BadData,
    Checksum,
    Disk(String),
    Install(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Off {
    /// The player turned checks off.
    Setting,
    /// A store build or install, or `SEA_KEEPER_NO_UPDATES`.
    Elsewhere,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Off(Off),
    Idle,
    Checking,
    UpToDate,
    Available(Offer),
    Downloading(Offer),
    Ready(Offer, PathBuf),
    Installing(Offer),
    Manual(Offer, Manual),
    Failed(Failure, Option<Offer>),
}

/// What the background thread reports.
enum Event {
    Status(Status),
    Restart(PathBuf, Vec<OsString>),
    Close,
}

/// What we remember between runs, in `updates.ron` next to `settings.ron`.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Memory {
    /// The player chose "Skip this version" for this one.
    skipped: Option<String>,
    /// A checked download waiting to install: version and file.
    downloaded: Option<(String, PathBuf)>,
}

impl Memory {
    fn path() -> PathBuf {
        crate::settings::settings_path().with_file_name("updates.ron")
    }

    fn load() -> Memory {
        std::fs::read_to_string(Memory::path())
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save(&self) {
        if let Ok(s) = ron::ser::to_string_pretty(self, Default::default()) {
            let p = Memory::path();
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, s);
        }
    }
}

#[derive(Resource)]
pub struct Updates {
    pub kind: InstallKind,
    pub status: Status,
    /// Show the card on the title screen.
    card: bool,
    /// The current check was asked for (Check now), so report failures and skipped versions.
    manual: bool,
    manifest_url: String,
    memory: Memory,
    /// The executable, taken at start (on Linux it reads "(deleted)" once replaced).
    exe: Option<PathBuf>,
    events: Arc<Mutex<Vec<Event>>>,
    progress: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
}

/// Updates are possible at all in this build and install.
fn available(kind: InstallKind) -> bool {
    cfg!(all(
        feature = "updater",
        not(any(target_os = "android", target_os = "ios"))
    )) && kind != InstallKind::Store
        && crate::appenv::var_os("NO_UPDATES").is_none_or(|v| v.is_empty() || v == "0")
}

fn install_kind() -> InstallKind {
    let marker = crate::appenv::var("INSTALL_KIND").ok().or_else(|| {
        std::fs::read_to_string(crate::sim_plugin::assets_dir().join("install-kind")).ok()
    });
    marker
        .map(|m| InstallKind::from_marker(&m))
        .unwrap_or(InstallKind::Unknown)
}

fn downloads_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(crate::appenv::APP_DIR)
        .join("updates")
}

impl Updates {
    fn new(settings: &Settings) -> Updates {
        let kind = install_kind();
        let mut memory = Memory::load();
        // A download from before the last update (or for this very version) is done with.
        if let Some((v, path)) = &memory.downloaded
            && Version::parse(v).is_none_or(|v| v <= Version::current())
        {
            let _ = std::fs::remove_file(path);
            memory.downloaded = None;
            memory.save();
        }
        let status = if !available(kind) {
            Status::Off(Off::Elsewhere)
        } else if !settings.check_updates {
            Status::Off(Off::Setting)
        } else {
            Status::Idle
        };
        Updates {
            kind,
            status,
            card: false,
            manual: false,
            manifest_url: crate::appenv::var("UPDATE_URL")
                .unwrap_or_else(|_| manifest::MANIFEST_URL.to_string()),
            memory,
            exe: install::current_exe(),
            events: Arc::default(),
            progress: Arc::default(),
            cancel: Arc::default(),
        }
    }

    fn busy(&self) -> bool {
        matches!(
            self.status,
            Status::Checking | Status::Downloading(_) | Status::Installing(_)
        )
    }

    /// Run `job` on a background thread; it reports through `events`.
    fn spawn(&self, job: impl FnOnce(&dyn Fn(Event)) + Send + 'static) {
        let events = self.events.clone();
        std::thread::spawn(move || {
            let send = |e: Event| events.lock().unwrap_or_else(|e| e.into_inner()).push(e);
            job(&send);
        });
    }

    pub fn check(&mut self, manual: bool) {
        if self.busy() || matches!(self.status, Status::Off(Off::Elsewhere)) {
            return;
        }
        self.manual = manual;
        if manual {
            self.card = true;
        }
        self.status = Status::Checking;
        let url = self.manifest_url.clone();
        let key = manifest::file_key(self.kind, std::env::consts::OS, std::env::consts::ARCH);
        self.spawn(move |send| send(Event::Status(check_now(&url, key))));
    }

    fn download(&mut self) {
        let Status::Available(offer) = self.status.clone() else {
            return;
        };
        let (Some(file), Some(url)) = (offer.file.clone(), offer.url.clone()) else {
            return;
        };
        self.card = true;
        self.progress.store(0, Ordering::Relaxed);
        self.cancel.store(false, Ordering::Relaxed);
        self.status = Status::Downloading(offer.clone());
        let (progress, cancel) = (self.progress.clone(), self.cancel.clone());
        self.spawn(move |send| {
            send(Event::Status(download_now(
                offer, &url, &file, &progress, &cancel,
            )))
        });
    }

    fn install(&mut self) {
        let Status::Ready(offer, file) = self.status.clone() else {
            return;
        };
        let Some(exe) = self.exe.clone() else {
            self.status = Status::Failed(Failure::Install("no executable".into()), Some(offer));
            return;
        };
        self.status = Status::Installing(offer.clone());
        let kind = self.kind;
        self.spawn(move |send| match install::install(kind, &file, &exe) {
            Ok(Outcome::Restart(program, args)) => send(Event::Restart(program, args)),
            Ok(Outcome::CloseForInstaller) => send(Event::Close),
            Ok(Outcome::Manual(m)) => send(Event::Status(Status::Manual(offer, m))),
            Err(e) => {
                warn!("Update install failed: {e}");
                send(Event::Status(Status::Failed(
                    Failure::Install(e),
                    Some(offer),
                )))
            }
        });
    }

    /// The version on offer, if any.
    fn offer(&self) -> Option<&Offer> {
        match &self.status {
            Status::Available(o)
            | Status::Downloading(o)
            | Status::Ready(o, _)
            | Status::Installing(o)
            | Status::Manual(o, _) => Some(o),
            Status::Failed(_, o) => o.as_ref(),
            _ => None,
        }
    }
}

#[cfg(all(
    feature = "updater",
    not(any(target_os = "android", target_os = "ios"))
))]
fn check_now(url: &str, key: Option<&str>) -> Status {
    use net::NetError;
    match net::fetch_manifest(url) {
        Ok(m) => {
            let version = m.version();
            if version <= Version::current() {
                return Status::UpToDate;
            }
            let file = key.and_then(|k| m.files.get(k)).cloned();
            let url = file
                .as_ref()
                .map(|f| manifest::download_url(url, &version, &f.name));
            Status::Available(Offer { version, file, url })
        }
        Err(e) => {
            warn!("Update check failed: {e:?}");
            Status::Failed(
                match e {
                    NetError::BadData(_) => Failure::BadData,
                    _ => Failure::Network,
                },
                None,
            )
        }
    }
}

#[cfg(not(all(
    feature = "updater",
    not(any(target_os = "android", target_os = "ios"))
)))]
fn check_now(_url: &str, _key: Option<&str>) -> Status {
    Status::Off(Off::Elsewhere)
}

#[cfg(all(
    feature = "updater",
    not(any(target_os = "android", target_os = "ios"))
))]
fn download_now(
    offer: Offer,
    url: &str,
    file: &FileEntry,
    progress: &Arc<AtomicU64>,
    cancel: &Arc<AtomicBool>,
) -> Status {
    use net::NetError;
    match net::download(url, file, &downloads_dir(), progress, cancel) {
        Ok(path) => Status::Ready(offer, path),
        Err(NetError::Cancelled) => Status::Available(offer),
        Err(e) => {
            warn!("Update download failed: {e:?}");
            let f = match e {
                NetError::Checksum => Failure::Checksum,
                NetError::BadData(_) => Failure::BadData,
                NetError::Disk(d) => Failure::Disk(d),
                _ => Failure::Network,
            };
            Status::Failed(f, Some(offer))
        }
    }
}

#[cfg(not(all(
    feature = "updater",
    not(any(target_os = "android", target_os = "ios"))
)))]
fn download_now(
    _offer: Offer,
    _url: &str,
    _file: &FileEntry,
    _progress: &Arc<AtomicU64>,
    _cancel: &Arc<AtomicBool>,
) -> Status {
    Status::Off(Off::Elsewhere)
}

pub struct UpdatePlugin;

impl Plugin for UpdatePlugin {
    fn build(&self, app: &mut App) {
        let updates = Updates::new(app.world().resource::<Settings>());
        app.insert_resource(updates)
            .add_systems(Startup, start)
            .add_systems(
                Update,
                (
                    poll,
                    follow_setting,
                    status_lines,
                    rebuild_card,
                    progress_text,
                )
                    .chain(),
            )
            .add_observer(on_update_action);
    }
}

fn start(mut updates: ResMut<Updates>) {
    install::clean_up();
    // Screenshot and benchmark runs stay offline and keep the title screen clean.
    let devshot = ["SHOT", "GALLERY", "BENCH", "START"]
        .iter()
        .any(|v| crate::appenv::var_os(v).is_some());
    if updates.status == Status::Idle && !devshot {
        updates.check(false);
    }
}

/// Take what the background thread reported.
fn poll(mut updates: ResMut<Updates>, mut exit: MessageWriter<AppExit>) {
    let events: Vec<Event> = std::mem::take(
        &mut *updates
            .bypass_change_detection()
            .events
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    );
    for event in events {
        match event {
            Event::Status(s) => {
                match &s {
                    Status::Available(o) => {
                        let skipped = updates.memory.skipped.as_deref()
                            == Some(o.version.to_string().as_str());
                        // A finished download from an earlier run is still good.
                        let ready = updates
                            .memory
                            .downloaded
                            .as_ref()
                            .filter(|(v, p)| *v == o.version.to_string() && p.is_file())
                            .map(|(_, p)| p.clone());
                        if updates.manual || !skipped {
                            updates.card = true;
                        }
                        if let Some(p) = ready
                            && updates.status == Status::Checking
                        {
                            updates.status = Status::Ready(o.clone(), p);
                            continue;
                        }
                    }
                    Status::Ready(o, p) => {
                        updates.memory.downloaded = Some((o.version.to_string(), p.clone()));
                        updates.memory.save();
                    }
                    // A failed check nobody asked for stays quiet.
                    Status::Failed(_, None) if !updates.manual => updates.card = false,
                    _ => {}
                }
                updates.status = s;
            }
            Event::Restart(program, args) => {
                info!("Update installed; restarting with {}", program.display());
                if let Err(e) = install::spawn(&program, &args) {
                    warn!("Could not restart: {e}");
                }
                exit.write(AppExit::Success);
            }
            Event::Close => {
                info!("Closing so the installer can update the game");
                exit.write(AppExit::Success);
            }
        }
    }
}

/// Turning "Check for updates" off stops checks; turning it on checks right away.
fn follow_setting(settings: Res<Settings>, mut updates: ResMut<Updates>) {
    if !settings.is_changed() {
        return;
    }
    match (&updates.status, settings.check_updates) {
        (Status::Off(Off::Setting), true) => {
            updates.status = Status::Idle;
            updates.check(false);
        }
        (Status::Idle | Status::UpToDate | Status::Available(_) | Status::Failed(..), false) => {
            updates.status = Status::Off(Off::Setting);
            updates.card = false;
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------------------
// Settings rows
// ---------------------------------------------------------------------------------------

/// The line on Settings > General that says where updates stand.
#[derive(Component)]
struct StatusLine;

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum UpdateAction {
    CheckNow,
    Download,
    WhatsNew,
    Later,
    Skip,
    Cancel,
    Install,
    OpenDmg,
    OpenFolder,
    DownloadPage,
}

/// Can this copy check for updates at all? (False for store builds.)
pub fn can_check(updates: &Updates) -> bool {
    updates.status != Status::Off(Off::Elsewhere)
}

/// The version line and "Check now" on Settings > General.
pub fn settings_rows(b: &mut ChildSpawnerCommands, updates: &Updates) {
    b.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(10),
        min_height: px(34),
        ..default()
    })
    .with_children(|r| {
        r.spawn(text(
            tf(
                "update-version",
                &crate::targs! { "version" => manifest::CURRENT },
            ),
            14.0,
            INK,
        ));
        if can_check(updates) {
            r.spawn(small_button(
                UpdateAction::CheckNow,
                t("update-check-now"),
                false,
            ));
        }
        r.spawn((StatusLine, text(String::new(), 13.0, QUIET)));
    });
}

fn status_text(u: &Updates) -> String {
    let v = |o: &Offer| crate::targs! { "version" => o.version.to_string() };
    match &u.status {
        Status::Off(Off::Setting) => t("update-status-off"),
        Status::Off(Off::Elsewhere) => t("update-status-store"),
        Status::Idle => String::new(),
        Status::Checking => t("update-status-checking"),
        Status::UpToDate => t("update-status-latest"),
        Status::Available(o) => tf("update-status-available", &v(o)),
        Status::Downloading(o) => tf("update-status-downloading", &v(o)),
        Status::Ready(o, _) | Status::Manual(o, _) => tf("update-status-ready", &v(o)),
        Status::Installing(o) => tf("update-status-installing", &v(o)),
        Status::Failed(..) => t("update-status-failed"),
    }
}

fn status_lines(
    updates: Res<Updates>,
    lang: Res<CurrentLang>,
    mut q: Query<(Ref<StatusLine>, &mut Text)>,
) {
    for (line, mut txt) in &mut q {
        if line.is_added() || updates.is_changed() || lang.is_changed() {
            txt.0 = status_text(&updates);
        }
    }
}

// ---------------------------------------------------------------------------------------
// The title-screen card
// ---------------------------------------------------------------------------------------

#[derive(Component)]
struct UpdateCard;

#[derive(Component)]
struct ProgressText;

fn small_button(action: UpdateAction, label: String, primary: bool) -> impl Bundle {
    let look = if primary {
        ButtonLook::PRIMARY
    } else {
        ButtonLook::OUTLINE
    };
    let ink = if primary {
        crate::ui::theme::ON_ACCENT
    } else {
        INK
    };
    (
        button_base(
            action,
            look,
            Node {
                padding: UiRect::axes(px(12), px(5)),
                min_height: px(30),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
        ),
        children![text(label, 13.0, ink)],
    )
}

fn mb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_048_576.0)
}

fn progress_line(u: &Updates) -> String {
    let total = u
        .offer()
        .and_then(|o| o.file.as_ref())
        .map_or(0, |f| f.size);
    tf(
        "update-progress",
        &crate::targs! {
            "done" => mb(u.progress.load(Ordering::Relaxed)),
            "total" => mb(total),
        },
    )
}

/// What the card says and offers: title, body, an extra line, and buttons (primary or not).
type CardContent = (
    String,
    String,
    Option<String>,
    Vec<(UpdateAction, String, bool)>,
);

/// What the card says and offers for the current status.
fn card_content(u: &Updates) -> Option<CardContent> {
    use UpdateAction::*;
    let args = |o: &Offer| {
        crate::targs! {
            "version" => o.version.to_string(),
            "current" => manifest::CURRENT,
        }
    };
    Some(match &u.status {
        Status::Available(o) if o.file.is_some() => (
            tf("update-available-title", &args(o)),
            tf("update-available-body", &args(o)),
            None,
            vec![
                (Download, t("update-download"), true),
                (WhatsNew, t("update-whats-new"), false),
                (Later, t("update-later"), false),
                (Skip, t("update-skip"), false),
            ],
        ),
        Status::Available(o) => (
            tf("update-available-title", &args(o)),
            tf("update-available-manual", &args(o)),
            None,
            vec![
                (DownloadPage, t("update-download-page"), true),
                (Later, t("update-later"), false),
                (Skip, t("update-skip"), false),
            ],
        ),
        Status::Downloading(o) => (
            tf("update-downloading-title", &args(o)),
            String::new(),
            None,
            vec![(Cancel, t("update-cancel"), false)],
        ),
        Status::Ready(o, _) => {
            let note = match u.kind {
                InstallKind::Msi => Some(t("update-note-windows")),
                InstallKind::Deb | InstallKind::Rpm => Some(t("update-note-linux")),
                _ => None,
            };
            (
                tf("update-ready-title", &args(o)),
                t("update-ready-body"),
                note,
                vec![
                    (Install, t("update-install"), true),
                    (WhatsNew, t("update-whats-new"), false),
                    (Later, t("update-later"), false),
                ],
            )
        }
        Status::Installing(o) => (
            tf("update-installing-title", &args(o)),
            t("update-installing-body"),
            None,
            vec![],
        ),
        Status::Manual(_, Manual::OpenDmg(_)) => (
            t("update-manual-title"),
            t("update-manual-dmg"),
            None,
            vec![
                (OpenDmg, t("update-open-dmg"), true),
                (Later, t("update-later"), false),
            ],
        ),
        Status::Manual(_, Manual::Command(cmd, _)) => (
            t("update-manual-title"),
            t("update-manual-command"),
            Some(cmd.clone()),
            vec![
                (OpenFolder, t("update-open-folder"), true),
                (Later, t("update-later"), false),
            ],
        ),
        Status::Failed(f, _) => {
            let body = match f {
                Failure::Network => t("update-failed-network"),
                Failure::BadData => t("update-failed-data"),
                Failure::Checksum => t("update-failed-checksum"),
                Failure::Disk(d) => tf(
                    "update-failed-disk",
                    &crate::targs! { "detail" => d.clone() },
                ),
                Failure::Install(d) => tf(
                    "update-failed-install",
                    &crate::targs! { "detail" => d.clone() },
                ),
            };
            (
                t("update-failed-title"),
                body,
                None,
                vec![
                    (CheckNow, t("update-try-again"), true),
                    (DownloadPage, t("update-download-page"), false),
                    (Later, t("update-close"), false),
                ],
            )
        }
        _ => return None,
    })
}

fn rebuild_card(
    mut commands: Commands,
    updates: Res<Updates>,
    lang: Res<CurrentLang>,
    state: Res<State<AppState>>,
    screen: Res<SettingsScreen>,
    cards: Query<Entity, With<UpdateCard>>,
) {
    if !updates.is_changed() && !lang.is_changed() && !state.is_changed() && !screen.is_changed() {
        return;
    }
    for e in &cards {
        commands.entity(e).despawn();
    }
    // On the title screen only: installing closes the game, so never in the middle of one.
    if !updates.card || *state.get() != AppState::Menu || screen.open {
        return;
    }
    let Some((title, body, extra, buttons)) = card_content(&updates) else {
        return;
    };
    let downloading = matches!(updates.status, Status::Downloading(_));
    let accent = match updates.status {
        Status::Failed(..) => RED,
        Status::Ready(..) => TEAL,
        _ => GOLD,
    };
    commands
        .spawn((
            UpdateCard,
            crate::ui::theme::BlocksWorld,
            GlobalZIndex(50),
            Node {
                position_type: PositionType::Absolute,
                right: px(24),
                bottom: px(24),
                width: px(380),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                padding: UiRect::all(px(16)),
                border: UiRect::left(px(3)),
                ..panel_node(12.0)
            },
            BackgroundColor(PANEL_SOLID),
            BorderColor {
                left: accent,
                ..BorderColor::all(LINE)
            },
        ))
        .with_children(|c| {
            c.spawn(heading(title, 16.0, INK));
            if !body.is_empty() {
                c.spawn(text(body, 13.0, BODY));
            }
            if downloading {
                c.spawn((ProgressText, text(progress_line(&updates), 13.0, BODY)));
            }
            if let Some(extra) = extra {
                c.spawn(text(extra, 12.0, QUIET));
            }
            if !buttons.is_empty() {
                c.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(8),
                    row_gap: px(6),
                    margin: UiRect::top(px(4)),
                    ..default()
                })
                .with_children(|row| {
                    for (action, label, primary) in buttons {
                        row.spawn(small_button(action, label, primary));
                    }
                });
            }
        });
}

fn progress_text(updates: Res<Updates>, mut q: Query<&mut Text, With<ProgressText>>) {
    for mut txt in &mut q {
        let line = progress_line(&updates);
        if txt.0 != line {
            txt.0 = line;
        }
    }
}

fn on_update_action(ev: On<Activate>, actions: Query<&UpdateAction>, mut updates: ResMut<Updates>) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    let page = || {
        updates
            .offer()
            .map(|o| manifest::release_page(&o.version))
            .unwrap_or_else(|| format!("{}/latest", manifest::RELEASES))
    };
    match action {
        UpdateAction::CheckNow => updates.check(true),
        UpdateAction::Download => updates.download(),
        UpdateAction::WhatsNew | UpdateAction::DownloadPage => install::open(&page()),
        UpdateAction::Later => updates.card = false,
        UpdateAction::Skip => {
            if let Some(o) = updates.offer() {
                updates.memory.skipped = Some(o.version.to_string());
                updates.memory.save();
            }
            updates.card = false;
        }
        UpdateAction::Cancel => updates.cancel.store(true, Ordering::Relaxed),
        UpdateAction::Install => updates.install(),
        UpdateAction::OpenDmg | UpdateAction::OpenFolder => {
            if let Status::Manual(_, m) = &updates.status {
                let target = match m {
                    Manual::OpenDmg(p) => p.clone(),
                    Manual::Command(_, dir) => dir.clone(),
                };
                install::open(&target.to_string_lossy());
            }
        }
    }
}
