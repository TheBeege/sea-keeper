//! Player settings (audio, display, camera, key bindings), saved between sessions in the
//! user's config folder, and the settings screen that edits them.
//!
//! Open the screen from the menu, the top bar's Settings button, or Esc (when not aiming a
//! power). While it is open the sim pauses and gameplay keys are ignored.
//!
//! Every string the screen shows is a Fluent message (ids `settings-*`, `action-*`,
//! `key-space`) looked up through [`text`]. The General page hosts the language picker.

use crate::AppState;
use crate::i18n::{self, CurrentLang, Lang, font};
use crate::moments::{MomentKind, MomentSettings};
use crate::sim_plugin::Speed;
use crate::ui::{BTN, BTN_ACTIVE, BTN_HOVER, BTN_PRESS, INK, QUIET, Targeting};
use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::{
    Monitor, MonitorSelection, PresentMode, PrimaryMonitor, PrimaryWindow, VideoModeSelection,
    WindowMode,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

// ---------------------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------------------

/// The text for a message id, in the current language (see `assets/locales/*/main.ftl`,
/// section "Settings screen").
pub fn text(id: &str) -> String {
    crate::i18n::t(id)
}

// ---------------------------------------------------------------------------------------
// Actions and key names
// ---------------------------------------------------------------------------------------

/// Everything a key can be bound to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Action {
    PanForward,
    PanBack,
    PanLeft,
    PanRight,
    Rise,
    Sink,
    TurnLeft,
    TurnRight,
    TiltUp,
    TiltDown,
    CenterZone,
    Power1,
    Power2,
    Power3,
    Power4,
    Power5,
    Power6,
    Power7,
    Power8,
    Power9,
    Power10,
    Power11,
    PrevPower,
    NextPower,
    Pause,
    CycleSpeed,
    Speed1,
    Speed3,
    Speed10,
    Speed30,
    Overlay,
    Shallower,
    Deeper,
    QuickSave,
    QuickLoad,
    Mute,
    ToggleDrawer,
    Codex,
    HideHud,
    PhotoMode,
    TakePhoto,
}

impl Action {
    pub const ALL: [Action; 41] = [
        Action::PanForward,
        Action::PanBack,
        Action::PanLeft,
        Action::PanRight,
        Action::Rise,
        Action::Sink,
        Action::TurnLeft,
        Action::TurnRight,
        Action::TiltUp,
        Action::TiltDown,
        Action::CenterZone,
        Action::Overlay,
        Action::Shallower,
        Action::Deeper,
        Action::ToggleDrawer,
        Action::Codex,
        Action::PrevPower,
        Action::NextPower,
        Action::Power1,
        Action::Power2,
        Action::Power3,
        Action::Power4,
        Action::Power5,
        Action::Power6,
        Action::Power7,
        Action::Power8,
        Action::Power9,
        Action::Power10,
        Action::Power11,
        Action::Pause,
        Action::CycleSpeed,
        Action::Speed1,
        Action::Speed3,
        Action::Speed10,
        Action::Speed30,
        Action::QuickSave,
        Action::QuickLoad,
        Action::Mute,
        Action::HideHud,
        Action::PhotoMode,
        Action::TakePhoto,
    ];

    pub fn default_key(self) -> KeyCode {
        match self {
            Action::PanForward => KeyCode::KeyW,
            Action::PanBack => KeyCode::KeyS,
            Action::PanLeft => KeyCode::KeyA,
            Action::PanRight => KeyCode::KeyD,
            Action::Rise => KeyCode::KeyR,
            Action::Sink => KeyCode::KeyF,
            Action::TurnLeft => KeyCode::KeyQ,
            Action::TurnRight => KeyCode::KeyE,
            Action::TiltUp => KeyCode::KeyT,
            Action::TiltDown => KeyCode::KeyG,
            Action::PrevPower => KeyCode::Comma,
            Action::NextPower => KeyCode::Period,
            Action::CycleSpeed => KeyCode::Equal,
            Action::ToggleDrawer => KeyCode::Tab,
            Action::Codex => KeyCode::KeyK,
            Action::CenterZone => KeyCode::KeyC,
            Action::Power1 => KeyCode::Digit1,
            Action::Power2 => KeyCode::Digit2,
            Action::Power3 => KeyCode::Digit3,
            Action::Power4 => KeyCode::Digit4,
            Action::Power5 => KeyCode::Digit5,
            Action::Power6 => KeyCode::Digit6,
            Action::Power7 => KeyCode::Digit7,
            Action::Power8 => KeyCode::KeyZ,
            Action::Power9 => KeyCode::KeyX,
            Action::Power10 => KeyCode::KeyV,
            Action::Power11 => KeyCode::KeyB,
            Action::Pause => KeyCode::Space,
            Action::Speed1 => KeyCode::Digit8,
            Action::Speed3 => KeyCode::Digit9,
            Action::Speed10 => KeyCode::Digit0,
            Action::Speed30 => KeyCode::Minus,
            Action::Overlay => KeyCode::KeyO,
            Action::Shallower => KeyCode::BracketLeft,
            Action::Deeper => KeyCode::BracketRight,
            Action::QuickSave => KeyCode::F5,
            Action::QuickLoad => KeyCode::F9,
            Action::Mute => KeyCode::KeyM,
            Action::HideHud => KeyCode::KeyH,
            Action::PhotoMode => KeyCode::KeyP,
            Action::TakePhoto => KeyCode::F12,
        }
    }

    pub fn text_id(self) -> &'static str {
        match self {
            Action::PanForward => "action-pan-forward",
            Action::PanBack => "action-pan-back",
            Action::PanLeft => "action-pan-left",
            Action::PanRight => "action-pan-right",
            Action::Rise => "action-rise",
            Action::Sink => "action-sink",
            Action::TurnLeft => "action-turn-left",
            Action::TurnRight => "action-turn-right",
            Action::TiltUp => "action-tilt-up",
            Action::TiltDown => "action-tilt-down",
            Action::PrevPower => "action-prev-power",
            Action::NextPower => "action-next-power",
            Action::CycleSpeed => "action-cycle-speed",
            Action::ToggleDrawer => "action-drawer",
            Action::Codex => "action-codex",
            Action::CenterZone => "action-center",
            Action::Power1 => "action-power-1",
            Action::Power2 => "action-power-2",
            Action::Power3 => "action-power-3",
            Action::Power4 => "action-power-4",
            Action::Power5 => "action-power-5",
            Action::Power6 => "action-power-6",
            Action::Power7 => "action-power-7",
            Action::Power8 => "action-power-8",
            Action::Power9 => "action-power-9",
            Action::Power10 => "action-power-10",
            Action::Power11 => "action-power-11",
            Action::Pause => "action-pause",
            Action::Speed1 => "action-speed-1",
            Action::Speed3 => "action-speed-3",
            Action::Speed10 => "action-speed-10",
            Action::Speed30 => "action-speed-30",
            Action::Overlay => "action-overlay",
            Action::Shallower => "action-shallower",
            Action::Deeper => "action-deeper",
            Action::QuickSave => "action-quicksave",
            Action::QuickLoad => "action-quickload",
            Action::Mute => "action-mute",
            Action::HideHud => "action-hide-hud",
            Action::PhotoMode => "action-photo-mode",
            Action::TakePhoto => "action-take-photo",
        }
    }

    /// The action that picks power number `index` (0-based, in `sim::Power::ALL` order).
    pub fn power(index: usize) -> Action {
        const POWERS: [Action; 11] = [
            Action::Power1,
            Action::Power2,
            Action::Power3,
            Action::Power4,
            Action::Power5,
            Action::Power6,
            Action::Power7,
            Action::Power8,
            Action::Power9,
            Action::Power10,
            Action::Power11,
        ];
        POWERS[index.min(POWERS.len() - 1)]
    }
}

/// Keys that can be bound, with the label the game shows for them. Esc and Shift are
/// reserved (cancel / keep aiming), so they are not here.
const KEYS: &[(KeyCode, &str)] = &[
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::Space, "Space"),
    (KeyCode::Tab, "Tab"),
    (KeyCode::Enter, "Enter"),
    (KeyCode::Backspace, "Backspace"),
    (KeyCode::Minus, "-"),
    (KeyCode::Equal, "="),
    (KeyCode::BracketLeft, "["),
    (KeyCode::BracketRight, "]"),
    (KeyCode::Semicolon, ";"),
    (KeyCode::Quote, "'"),
    (KeyCode::Comma, ","),
    (KeyCode::Period, "."),
    (KeyCode::Slash, "/"),
    (KeyCode::Backslash, "\\"),
    (KeyCode::Backquote, "`"),
    (KeyCode::ArrowUp, "Up"),
    (KeyCode::ArrowDown, "Down"),
    (KeyCode::ArrowLeft, "Left"),
    (KeyCode::ArrowRight, "Right"),
    (KeyCode::PageUp, "PgUp"),
    (KeyCode::PageDown, "PgDn"),
    (KeyCode::Home, "Home"),
    (KeyCode::End, "End"),
    (KeyCode::Insert, "Ins"),
    (KeyCode::Delete, "Del"),
    (KeyCode::ControlLeft, "Ctrl"),
    (KeyCode::ControlRight, "Right Ctrl"),
    (KeyCode::AltLeft, "Alt"),
    (KeyCode::AltRight, "Right Alt"),
    (KeyCode::Numpad0, "Num 0"),
    (KeyCode::Numpad1, "Num 1"),
    (KeyCode::Numpad2, "Num 2"),
    (KeyCode::Numpad3, "Num 3"),
    (KeyCode::Numpad4, "Num 4"),
    (KeyCode::Numpad5, "Num 5"),
    (KeyCode::Numpad6, "Num 6"),
    (KeyCode::Numpad7, "Num 7"),
    (KeyCode::Numpad8, "Num 8"),
    (KeyCode::Numpad9, "Num 9"),
    (KeyCode::NumpadAdd, "Num +"),
    (KeyCode::NumpadSubtract, "Num -"),
    (KeyCode::NumpadMultiply, "Num *"),
    (KeyCode::NumpadDivide, "Num /"),
    (KeyCode::NumpadDecimal, "Num ."),
    (KeyCode::NumpadEnter, "Num Enter"),
];

/// Short on-screen label for a key ("W", "F5", "Space").
pub fn key_label(key: KeyCode) -> String {
    if key == KeyCode::Space {
        return text("key-space");
    }
    KEYS.iter()
        .find(|(k, _)| *k == key)
        .map(|(_, l)| l.to_string())
        .unwrap_or_else(|| format!("{key:?}"))
}

fn bindable(key: KeyCode) -> bool {
    KEYS.iter().any(|(k, _)| *k == key)
}

/// The name a key is stored under in settings.ron: its Bevy name, such as `KeyW`.
fn key_file_name(key: KeyCode) -> String {
    format!("{key:?}")
}

fn key_from_file_name(name: &str) -> Option<KeyCode> {
    KEYS.iter()
        .map(|(k, _)| *k)
        .find(|k| key_file_name(*k) == name)
}

/// Action -> key, or no key. Stored in the file as key names (empty for none) so it stays
/// readable and survives Bevy renaming its key enum's internals.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(from = "BTreeMap<Action, String>", into = "BTreeMap<Action, String>")]
pub struct Bindings(BTreeMap<Action, Option<KeyCode>>);

impl Default for Bindings {
    fn default() -> Self {
        Bindings(
            Action::ALL
                .iter()
                .map(|a| (*a, Some(a.default_key())))
                .collect(),
        )
    }
}

impl From<BTreeMap<Action, String>> for Bindings {
    fn from(file: BTreeMap<Action, String>) -> Self {
        let mut b = Bindings::default();
        for (action, name) in &file {
            if name.is_empty() {
                b.0.insert(*action, None);
            } else if let Some(key) = key_from_file_name(name) {
                b.0.insert(*action, Some(key));
            }
        }
        // An action added in a later version starts on its default key, unless the player
        // already uses that key for something else: then it starts unbound.
        for a in Action::ALL {
            if file.contains_key(&a) {
                continue;
            }
            let k = a.default_key();
            if Action::ALL
                .iter()
                .any(|o| *o != a && file.contains_key(o) && b.key(*o) == Some(k))
            {
                b.0.insert(a, None);
            }
        }
        b
    }
}

impl From<Bindings> for BTreeMap<Action, String> {
    fn from(b: Bindings) -> Self {
        b.0.into_iter()
            .map(|(a, k)| (a, k.map(key_file_name).unwrap_or_default()))
            .collect()
    }
}

impl Bindings {
    pub fn key(&self, action: Action) -> Option<KeyCode> {
        self.0
            .get(&action)
            .copied()
            .unwrap_or(Some(action.default_key()))
    }

    /// The key's label, or a dash when the action has none.
    pub fn label(&self, action: Action) -> String {
        self.key(action)
            .map(key_label)
            .unwrap_or_else(|| UNBOUND.to_string())
    }

    /// Bind `key` to `action`. If another action had `key`, it takes `action`'s old key.
    pub fn rebind(&mut self, action: Action, key: KeyCode) {
        let old = self.key(action);
        if let Some(other) = Action::ALL
            .iter()
            .copied()
            .find(|a| *a != action && self.key(*a) == Some(key))
        {
            self.0.insert(other, old);
        }
        self.0.insert(action, Some(key));
    }

    /// Leave `action` without a key.
    pub fn clear(&mut self, action: Action) {
        self.0.insert(action, None);
    }
}

/// Shown for an action with no key or button.
pub const UNBOUND: &str = "\u{2014}";

// ---------------------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum DisplayMode {
    #[default]
    Windowed,
    Borderless,
    Fullscreen,
}

impl DisplayMode {
    const ALL: [DisplayMode; 3] = [
        DisplayMode::Windowed,
        DisplayMode::Borderless,
        DisplayMode::Fullscreen,
    ];

    fn text_id(self) -> &'static str {
        match self {
            DisplayMode::Windowed => "settings-display-windowed",
            DisplayMode::Borderless => "settings-display-borderless",
            DisplayMode::Fullscreen => "settings-display-fullscreen",
        }
    }

    pub fn window_mode(self) -> WindowMode {
        match self {
            DisplayMode::Windowed => WindowMode::Windowed,
            DisplayMode::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            DisplayMode::Fullscreen => {
                WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
            }
        }
    }
}

/// Window sizes offered in windowed mode (logical pixels).
const RESOLUTIONS: [(u32, u32); 7] = [
    (1280, 720),
    (1366, 768),
    (1600, 900),
    (1920, 1080),
    (2560, 1080),
    (2560, 1440),
    (3840, 2160),
];

/// Everything the player can set. Missing fields in an older file take their defaults.
#[derive(Resource, Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub master_volume: f32,
    /// The soundtrack.
    pub music_volume: f32,
    /// The sea's own hum and the distant calls.
    pub ambience_volume: f32,
    /// The life layers: the loops and voices of settled species.
    pub life_volume: f32,
    pub effects_volume: f32,
    pub muted: bool,
    /// Silence the game while another window has focus.
    pub mute_in_background: bool,
    pub display_mode: DisplayMode,
    /// Windowed size, logical pixels.
    pub resolution: (u32, u32),
    pub vsync: bool,
    pub ui_scale: f32,
    /// Multipliers on the camera's base speeds.
    pub camera_rotate: f32,
    pub camera_zoom: f32,
    pub camera_pan: f32,
    pub invert_vertical: bool,
    /// Before 0.3.0: autosave on or off. Read from old files only; `false` turns
    /// `autosave_minutes` off.
    #[serde(skip_serializing)]
    pub autosave: bool,
    /// Minutes of play between autosaves; 0 is off.
    pub autosave_minutes: u32,
    /// Chosen language code (such as "en" or "pt-BR"), owned by localization.
    /// `None` means follow the system language.
    pub language: Option<String>,
    pub bindings: Bindings,
    /// Controller buttons, cursor speed and stick layout.
    pub controller: crate::gamepad::PadSettings,
    /// Finished or skipped Triton's tutorial; new games then start without it.
    pub tutorial_done: bool,
    /// Which key moments pause the game and fly the camera there.
    pub moments: MomentSettings,
    /// Look for a new version on start (see `update`).
    pub check_updates: bool,
    /// Quality preset, render scale, frame cap and the expensive effects.
    pub graphics: crate::graphics::Graphics,
    /// Colour-blind palette, captions, reduced motion, high contrast.
    pub access: crate::access::AccessSettings,
    /// Crash reports and play statistics: off until the player says yes.
    pub privacy: crate::telemetry::Privacy,
    /// Mods in load order, and which are switched on. Mods in the folder but not listed here
    /// load after these (see `crate::mods::order`).
    pub mods: Vec<crate::mods::ModChoice>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            master_volume: 0.8,
            music_volume: 0.7,
            ambience_volume: 0.75,
            life_volume: 1.0,
            effects_volume: 1.0,
            muted: false,
            mute_in_background: false,
            display_mode: DisplayMode::Windowed,
            resolution: (1600, 900),
            vsync: true,
            ui_scale: 1.0,
            camera_rotate: 1.0,
            camera_zoom: 1.0,
            camera_pan: 1.0,
            invert_vertical: false,
            autosave: true,
            autosave_minutes: 5,
            language: None,
            bindings: Bindings::default(),
            controller: crate::gamepad::PadSettings::default(),
            tutorial_done: false,
            moments: MomentSettings::default(),
            check_updates: true,
            graphics: crate::graphics::Graphics::default(),
            access: crate::access::AccessSettings::default(),
            privacy: crate::telemetry::Privacy::default(),
            mods: Vec::new(),
        }
    }
}

impl Settings {
    /// Pull hand-edited or corrupt values back into range.
    fn sanitized(mut self) -> Self {
        let unit = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                1.0
            }
        };
        let mult = |v: f32| {
            if v.is_finite() {
                v.clamp(0.25, 3.0)
            } else {
                1.0
            }
        };
        self.master_volume = unit(self.master_volume);
        self.music_volume = unit(self.music_volume);
        self.ambience_volume = unit(self.ambience_volume);
        self.life_volume = unit(self.life_volume);
        self.effects_volume = unit(self.effects_volume);
        self.ui_scale = if self.ui_scale.is_finite() {
            self.ui_scale.clamp(0.75, 1.5)
        } else {
            1.0
        };
        if !self.autosave {
            self.autosave = true;
            self.autosave_minutes = 0;
        }
        self.autosave_minutes = self.autosave_minutes.min(240);
        self.graphics = self.graphics.sanitized();
        self.camera_rotate = mult(self.camera_rotate);
        self.camera_zoom = mult(self.camera_zoom);
        self.camera_pan = mult(self.camera_pan);
        self.controller = self.controller.sanitized();
        self.resolution = (
            self.resolution.0.clamp(800, 7680),
            self.resolution.1.clamp(600, 4320),
        );
        self
    }

    /// `a`'s key or controller button was just pressed. For systems that can't use
    /// [`Controls`]; it doesn't check whether a screen is open.
    pub fn just_pressed(
        &self,
        keys: &ButtonInput<KeyCode>,
        pads: &Query<&Gamepad>,
        a: Action,
    ) -> bool {
        self.bindings.key(a).is_some_and(|k| keys.just_pressed(k))
            || crate::gamepad::just_pressed(pads.iter(), &self.controller, a)
    }

    /// Volume for the soundtrack (0..1), counting master and mute.
    pub fn music_level(&self) -> f32 {
        self.level(self.music_volume)
    }

    /// Volume for the ambient bed and distant calls (0..1), counting master and mute.
    pub fn ambience_level(&self) -> f32 {
        self.level(self.ambience_volume)
    }

    /// Volume for the life layers' loops and voices (0..1), counting master and mute.
    pub fn life_level(&self) -> f32 {
        self.level(self.life_volume)
    }

    /// Volume for one-shot cues (0..1), counting master and mute.
    pub fn effects_level(&self) -> f32 {
        self.level(self.effects_volume)
    }

    fn level(&self, channel: f32) -> f32 {
        if self.muted {
            0.0
        } else {
            self.master_volume * channel
        }
    }

    pub fn present_mode(&self) -> PresentMode {
        if self.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        }
    }

    /// The window to open with. Phones and tablets always fill the screen.
    pub fn window(&self) -> Window {
        if cfg!(any(target_os = "android", target_os = "ios")) {
            return Window {
                title: "Sea Keeper".into(),
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                resizable: false,
                present_mode: self.present_mode(),
                prefers_home_indicator_hidden: true,
                prefers_status_bar_hidden: true,
                ..default()
            };
        }
        Window {
            title: "Sea Keeper".into(),
            // The app id on Wayland and WM_CLASS on X11: matches sea-keeper.desktop, so docks
            // show its icon for the running game.
            name: Some("sea-keeper".into()),
            resolution: dev_window_size().unwrap_or(self.resolution).into(),
            mode: self.display_mode.window_mode(),
            present_mode: self.present_mode(),
            ..default()
        }
    }

    pub fn to_ron(&self) -> String {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).unwrap_or_default()
    }

    pub fn from_ron(s: &str) -> Option<Settings> {
        ron::from_str::<Settings>(s).ok().map(Settings::sanitized)
    }

    /// Load from disk, falling back to defaults if missing or unreadable.
    pub fn load() -> Settings {
        std::fs::read_to_string(settings_path())
            .ok()
            .and_then(|s| Settings::from_ron(&s))
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = settings_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_ron())
    }
}

/// `SEA_KEEPER_CONFIG_DIR/settings.ron` if set, else the user's config folder
/// (`~/.config/sea-keeper` on Linux, `~/Library/Application Support/sea-keeper` on macOS,
/// `%APPDATA%\sea-keeper` on Windows; a `poseidon` folder from before 0.3.0 is moved there), else `settings.ron` in the working directory.
pub fn settings_path() -> PathBuf {
    if let Some(dir) = crate::appenv::var_os("CONFIG_DIR") {
        return PathBuf::from(dir).join("settings.ron");
    }
    dirs::config_dir()
        .map(|d| crate::appenv::app_dir(&d).join("settings.ron"))
        .unwrap_or_else(|| PathBuf::from("settings.ron"))
}

/// Several keys as one label: "1-4" or "8/9/0/-" style, from the current bindings.
fn keys_label(b: &Bindings, actions: &[Action], sep: &str) -> String {
    actions
        .iter()
        .map(|a| b.label(*a))
        .collect::<Vec<_>>()
        .join(sep)
}

/// The menu's controls reminder, using the current bindings.
pub fn controls_hint(s: &Settings) -> String {
    let b = &s.bindings;
    let powers = [
        Action::Power1,
        Action::Power2,
        Action::Power3,
        Action::Power4,
    ];
    let default_powers = powers.iter().all(|a| b.key(*a) == Some(a.default_key()));
    let args = crate::targs! {
        "pan" => keys_label(b, &[Action::PanForward, Action::PanLeft, Action::PanBack, Action::PanRight], ""),
        "updown" => keys_label(b, &[Action::Rise, Action::Sink], "/"),
        "turn" => keys_label(b, &[Action::TurnLeft, Action::TurnRight], "/"),
        "powers" => if default_powers { "1-4".to_string() } else { keys_label(b, &powers, "/") },
        "pause" => b.label(Action::Pause),
        "speed" => keys_label(b, &[Action::Speed1, Action::Speed3, Action::Speed10, Action::Speed30], "/"),
        "overlay" => b.label(Action::Overlay),
        "slice" => keys_label(b, &[Action::Shallower, Action::Deeper], " "),
        "saveload" => keys_label(b, &[Action::QuickSave, Action::QuickLoad], "/"),
        "mute" => b.label(Action::Mute),
    };
    i18n::tf("menu-controls", &args)
}

// ---------------------------------------------------------------------------------------
// Reading input through the bindings
// ---------------------------------------------------------------------------------------

/// Gameplay input, read through the player's bindings. Everything reports "not pressed"
/// while the settings screen is open, so typing a new binding never also fires it.
#[derive(SystemParam)]
pub struct Controls<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    pads: Query<'w, 's, &'static Gamepad>,
    settings: Res<'w, Settings>,
    screen: Res<'w, SettingsScreen>,
    photo: Option<Res<'w, crate::photo::PhotoMode>>,
}

impl Controls<'_, '_> {
    /// False while the settings screen is open or photo mode is on.
    pub fn active(&self) -> bool {
        !self.screen.open && !self.photo.as_ref().is_some_and(|p| p.on)
    }

    /// The action's key or controller button is held.
    pub fn pressed(&self, a: Action) -> bool {
        self.active()
            && (self
                .settings
                .bindings
                .key(a)
                .is_some_and(|k| self.keys.pressed(k))
                || crate::gamepad::pressed(self.pads.iter(), &self.settings.controller, a))
    }

    pub fn just_pressed(&self, a: Action) -> bool {
        self.active()
            && (self
                .settings
                .bindings
                .key(a)
                .is_some_and(|k| self.keys.just_pressed(k))
                || crate::gamepad::just_pressed(self.pads.iter(), &self.settings.controller, a))
    }

    /// A fixed (unbindable) key, such as Shift.
    pub fn key_pressed(&self, k: KeyCode) -> bool {
        self.active() && self.keys.pressed(k)
    }

    pub fn mouse_pressed(&self, b: MouseButton) -> bool {
        self.active() && self.mouse.pressed(b)
    }

    pub fn mouse_just_pressed(&self, b: MouseButton) -> bool {
        self.active() && self.mouse.just_pressed(b)
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }
}

// ---------------------------------------------------------------------------------------
// The screen
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab {
    #[default]
    General,
    Audio,
    Display,
    Graphics,
    Controls,
    Moments,
    Access,
    Privacy,
    Mods,
}

impl Tab {
    const ALL: [Tab; 9] = [
        Tab::General,
        Tab::Audio,
        Tab::Display,
        Tab::Graphics,
        Tab::Controls,
        Tab::Moments,
        Tab::Access,
        Tab::Privacy,
        Tab::Mods,
    ];

    /// The page a developer variable names (`SETTINGS=display`, see `devshot.rs`).
    pub fn named(name: &str) -> Option<Tab> {
        Some(match name {
            "general" => Tab::General,
            "audio" => Tab::Audio,
            "display" => Tab::Display,
            "graphics" => Tab::Graphics,
            "controls" | "controls-pad" => Tab::Controls,
            "moments" => Tab::Moments,
            "access" => Tab::Access,
            "privacy" => Tab::Privacy,
            "mods" => Tab::Mods,
            _ => return None,
        })
    }

    fn text_id(self) -> &'static str {
        match self {
            Tab::General => "settings-tab-general",
            Tab::Audio => "settings-tab-audio",
            Tab::Display => "settings-tab-display",
            Tab::Graphics => "settings-tab-graphics",
            Tab::Controls => "settings-tab-controls",
            Tab::Moments => "settings-tab-moments",
            Tab::Access => "settings-tab-access",
            Tab::Privacy => "settings-tab-privacy",
            Tab::Mods => "settings-tab-mods",
        }
    }
}

/// Whether the settings screen is up, and what it is showing.
#[derive(Resource, Default)]
pub struct SettingsScreen {
    pub open: bool,
    pub tab: Tab,
    /// Waiting for a key (or, on the controller view, a button) to bind to this action.
    pub capturing: Option<Action>,
    /// The Controls page shows controller buttons instead of keys.
    pub pad_view: bool,
    /// We paused the sim on opening, so unpause on closing.
    paused_sim: bool,
}

/// The row holding the language picker on the General page (rebuilt with the page).
#[derive(Component)]
pub struct LanguageSlot;

#[derive(Component)]
struct SettingsRoot;

/// The menu's controls reminder, refreshed when bindings change.
#[derive(Component)]
pub struct ControlsHint;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slider {
    Master,
    Music,
    Ambience,
    Life,
    Effects,
    UiScale,
    Rotate,
    Zoom,
    Pan,
    PadCursor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flag {
    Muted,
    MuteInBackground,
    Vsync,
    Invert,
    SwapSticks,
    /// The key moments master switch.
    Moments,
    MomentZoom,
    Gazette,
    Moment(MomentKind),
    CheckUpdates,
    Captions,
    ReduceMotion,
    HighContrast,
    CrashReports,
    Analytics,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    DisplayMode,
    Resolution,
    Autosave,
    Palette,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum SettingsAction {
    Open,
    Close,
    Tab(Tab),
    ResetTab,
    Step(Slider, i8),
    Toggle(Flag),
    Cycle(Choice, i8),
    Rebind(Action),
    /// Leave the action on the current Controls view without a key or button.
    Unbind(Action),
    /// Show keys (false) or controller buttons (true) on the Controls page.
    PadView(bool),
    Lang(Lang),
    /// A graphics page control (see `crate::graphics`).
    Graphics(crate::graphics::GraphicsAction),
    /// Show the crash reports folder in the file manager (handled in `telemetry`).
    OpenCrashFolder,
    /// Make a new anonymous statistics id (handled in `telemetry`).
    ResetAnalyticsId,
    /// Switch the mod at this place in the load order on or off.
    ModToggle(u8),
    /// Move the mod at this place in the load order up (-1) or down (1).
    ModMove(u8, i8),
    /// Show the mods folder in the file manager (handled in `mods`).
    OpenModsFolder,
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        // main() inserts the loaded Settings before building the window; this covers tests
        // and anything else that builds the plugin alone.
        if !app.world().contains_resource::<Settings>() {
            app.insert_resource(Settings::load());
        }
        let scale = app.world().resource::<Settings>().ui_scale;
        app.insert_resource(UiScale(scale))
            .init_resource::<SettingsScreen>()
            .add_systems(
                Update,
                (
                    escape_key,
                    capture_key,
                    capture_button,
                    open_close,
                    rebuild_screen,
                    settings_button_colors,
                    apply_window,
                    apply_ui_scale,
                    refresh_hint,
                    persist,
                )
                    .chain(),
            )
            .add_observer(on_settings_activate);
    }
}

/// A button for the settings screen, styled like the rest of the UI.
pub fn settings_button(action: SettingsAction, label: String, width: f32) -> impl Bundle {
    crate::ui::sized_button(action, label, width, 14.0, 30.0)
}

/// Esc, innermost first: cancel a key capture, leave photo mode, close this screen, stop typing a
/// name, leave a title-screen page, close the stats screen, the codex or layers menu, cancel
/// aiming, close the in-game menu.
/// Otherwise it opens the in-game menu in a game, or this screen on the title.
#[allow(clippy::too_many_arguments)]
fn escape_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut screen: ResMut<SettingsScreen>,
    mut targeting: ResMut<Targeting>,
    mut ui: ResMut<crate::ui::UiState>,
    mut game_menu: ResMut<crate::ui::GameMenu>,
    mut title: ResMut<crate::ui::MenuState>,
    mut stats: ResMut<crate::ui::stats::StatsUi>,
    mut gazette: ResMut<crate::ui::gazette::GazetteUi>,
    state: Res<State<AppState>>,
    hidden: Res<crate::ui::hide::HudHidden>,
    mut photo: Option<ResMut<crate::photo::PhotoMode>>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    // In photo mode Esc leaves it (the HUD is held hidden there).
    if let Some(photo) = photo.as_mut().filter(|p| p.on) {
        if screen.capturing.is_none() {
            photo.want_exit = true;
        }
        return;
    }
    // Esc while the HUD is hidden only brings it back.
    if hidden.blocks_input() {
        return;
    }
    let playing = *state.get() == AppState::Playing;
    if screen.capturing.is_some() {
        screen.capturing = None;
    } else if screen.open {
        screen.open = false;
    } else if !playing && title.editing.is_some() {
        title.editing = None;
    } else if !playing && title.page != crate::ui::Page::Title {
        title.page = crate::ui::Page::Title;
    } else if !playing {
        screen.open = true;
    } else if gazette.open {
        gazette.open = false;
    } else if stats.open {
        stats.open = false;
    } else if ui.codex_open {
        ui.codex_open = false;
    } else if ui.layers_menu {
        ui.layers_menu = false;
    } else if targeting.0.is_some() {
        targeting.0 = None;
    } else {
        game_menu.open = !game_menu.open;
    }
}

fn capture_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut screen: ResMut<SettingsScreen>,
    mut settings: ResMut<Settings>,
) {
    let Some(action) = screen.capturing else {
        return;
    };
    if screen.pad_view {
        return;
    }
    if let Some(&key) = keys.get_just_pressed().find(|k| bindable(**k)) {
        settings.bindings.rebind(action, key);
        screen.capturing = None;
    }
}

/// On the controller view, the next bindable button pressed on any controller.
fn capture_button(
    pads: Query<&Gamepad>,
    mut screen: ResMut<SettingsScreen>,
    mut settings: ResMut<Settings>,
) {
    let Some(action) = screen.capturing else {
        return;
    };
    if !screen.pad_view {
        return;
    }
    let pressed = pads.iter().find_map(|p| {
        p.get_just_pressed()
            .copied()
            .find(|b| crate::gamepad::bindable(*b))
    });
    if let Some(b) = pressed {
        settings.controller.bindings.rebind(action, b);
        screen.capturing = None;
    }
}

/// Pause the sim while the screen is open in a game, and resume on close.
fn open_close(
    mut screen: ResMut<SettingsScreen>,
    mut speed: ResMut<Speed>,
    state: Res<State<AppState>>,
    mut was_open: Local<bool>,
) {
    if screen.open == *was_open {
        return;
    }
    *was_open = screen.open;
    if screen.open {
        screen.capturing = None;
        if *state.get() == AppState::Playing && speed.multiplier > 0.0 {
            speed.toggle_pause();
            screen.paused_sim = true;
        }
    } else {
        screen.capturing = None;
        if screen.paused_sim && speed.multiplier == 0.0 {
            speed.toggle_pause();
        }
        screen.paused_sim = false;
    }
}

fn on_settings_activate(
    ev: On<Activate>,
    actions: Query<&SettingsAction>,
    mut screen: ResMut<SettingsScreen>,
    mut settings: ResMut<Settings>,
    mut lang: ResMut<CurrentLang>,
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
    drag: Res<crate::ui::hscroll::HScrollDrag>,
) {
    let Ok(action) = actions.get(ev.entity) else {
        return;
    };
    // The press began a drag of the tab row (on a short screen), not a click on a tab.
    if drag.moved {
        return;
    }
    match *action {
        SettingsAction::Open => screen.open = true,
        SettingsAction::Close => screen.open = false,
        SettingsAction::Tab(t) => {
            screen.tab = t;
            screen.capturing = None;
        }
        SettingsAction::ResetTab => {
            let d = Settings::default();
            let s = &mut *settings;
            match screen.tab {
                Tab::General => {
                    s.autosave_minutes = d.autosave_minutes;
                    s.check_updates = d.check_updates;
                }
                Tab::Audio => {
                    s.master_volume = d.master_volume;
                    s.music_volume = d.music_volume;
                    s.ambience_volume = d.ambience_volume;
                    s.life_volume = d.life_volume;
                    s.effects_volume = d.effects_volume;
                    s.muted = d.muted;
                    s.mute_in_background = d.mute_in_background;
                }
                Tab::Display => {
                    s.display_mode = d.display_mode;
                    s.resolution = d.resolution;
                    s.vsync = d.vsync;
                    s.ui_scale = d.ui_scale;
                }
                Tab::Controls if screen.pad_view => s.controller = d.controller,
                Tab::Graphics => s.graphics = d.graphics,
                Tab::Controls => {
                    s.bindings = d.bindings;
                    s.camera_rotate = d.camera_rotate;
                    s.camera_zoom = d.camera_zoom;
                    s.camera_pan = d.camera_pan;
                    s.invert_vertical = d.invert_vertical;
                }
                Tab::Moments => s.moments = d.moments,
                Tab::Access => s.access = d.access,
                Tab::Privacy => {
                    s.privacy.crash_reports = false;
                    s.privacy.analytics = false;
                }
                // Every mod in the folder on, in folder order.
                Tab::Mods => s.mods = d.mods,
            }
            screen.capturing = None;
        }
        SettingsAction::Step(slider, dir) => {
            let d = dir as f32;
            let s = &mut *settings;
            let (v, step, lo, hi) = match slider {
                Slider::Master => (&mut s.master_volume, 0.05, 0.0, 1.0),
                Slider::Music => (&mut s.music_volume, 0.05, 0.0, 1.0),
                Slider::Ambience => (&mut s.ambience_volume, 0.05, 0.0, 1.0),
                Slider::Life => (&mut s.life_volume, 0.05, 0.0, 1.0),
                Slider::Effects => (&mut s.effects_volume, 0.05, 0.0, 1.0),
                Slider::UiScale => (&mut s.ui_scale, 0.05, 0.75, 1.5),
                Slider::Rotate => (&mut s.camera_rotate, 0.25, 0.25, 3.0),
                Slider::Zoom => (&mut s.camera_zoom, 0.25, 0.25, 3.0),
                Slider::Pan => (&mut s.camera_pan, 0.25, 0.25, 3.0),
                Slider::PadCursor => (&mut s.controller.cursor_speed, 0.25, 0.25, 3.0),
            };
            // Round to the step so repeated clicks don't drift.
            *v = (((*v + d * step) / step).round() * step).clamp(lo, hi);
        }
        SettingsAction::Toggle(flag) => {
            let v = match flag {
                Flag::Muted => &mut settings.muted,
                Flag::MuteInBackground => &mut settings.mute_in_background,
                Flag::Vsync => &mut settings.vsync,
                Flag::Invert => &mut settings.invert_vertical,
                Flag::SwapSticks => &mut settings.controller.swap_sticks,
                Flag::Moments => &mut settings.moments.enabled,
                Flag::MomentZoom => &mut settings.moments.zoom,
                Flag::Gazette => &mut settings.moments.gazette,
                Flag::Moment(k) => settings.moments.field_mut(k),
                Flag::CheckUpdates => &mut settings.check_updates,
                Flag::Captions => &mut settings.access.captions,
                Flag::ReduceMotion => &mut settings.access.reduce_motion,
                Flag::HighContrast => &mut settings.access.high_contrast,
                // Answering here counts as answering the first-launch question.
                Flag::CrashReports => {
                    settings.privacy.crash_asked = true;
                    &mut settings.privacy.crash_reports
                }
                Flag::Analytics => {
                    settings.privacy.analytics_asked = true;
                    &mut settings.privacy.analytics
                }
            };
            *v = !*v;
        }
        SettingsAction::Cycle(Choice::DisplayMode, dir) => {
            let all = DisplayMode::ALL;
            let i = all
                .iter()
                .position(|m| *m == settings.display_mode)
                .unwrap_or(0);
            settings.display_mode =
                all[(i as i32 + dir as i32).rem_euclid(all.len() as i32) as usize];
        }
        SettingsAction::Cycle(Choice::Palette, dir) => {
            use crate::access::Palette;
            let all = Palette::ALL;
            let i = all
                .iter()
                .position(|p| *p == settings.access.palette)
                .unwrap_or(0);
            settings.access.palette =
                all[(i as i32 + dir as i32).rem_euclid(all.len() as i32) as usize];
        }
        SettingsAction::Cycle(Choice::Autosave, dir) => {
            let all = crate::saves::AUTOSAVE_MINUTES;
            let cur = settings.autosave_minutes;
            let i = all.iter().position(|m| *m == cur);
            let next = match (i, dir > 0) {
                (Some(i), true) => (i + 1) % all.len(),
                (Some(i), false) => (i + all.len() - 1) % all.len(),
                (None, true) => all.iter().position(|m| *m > cur).unwrap_or(0),
                (None, false) => all.iter().rposition(|m| *m < cur).unwrap_or(0),
            };
            settings.autosave_minutes = all[next];
        }
        SettingsAction::Cycle(Choice::Resolution, dir) => {
            // Offer only sizes that fit the screen, when we know it.
            let fits = |(w, h): (u32, u32)| match monitors.iter().next() {
                Some(m) => {
                    let sf = m.scale_factor.max(0.5);
                    w as f64 <= m.physical_width as f64 / sf
                        && h as f64 <= m.physical_height as f64 / sf
                }
                None => true,
            };
            let mut list: Vec<(u32, u32)> = RESOLUTIONS.into_iter().filter(|r| fits(*r)).collect();
            if list.is_empty() {
                list.push(RESOLUTIONS[0]);
            }
            let cur = settings.resolution;
            let i = list.iter().position(|r| *r == cur);
            let next = match (i, dir > 0) {
                (Some(i), true) => (i + 1) % list.len(),
                (Some(i), false) => (i + list.len() - 1) % list.len(),
                // A custom size from the file: jump to the nearest listed one in that direction.
                (None, true) => list
                    .iter()
                    .position(|r| r.0 * r.1 > cur.0 * cur.1)
                    .unwrap_or(0),
                (None, false) => list
                    .iter()
                    .rposition(|r| r.0 * r.1 < cur.0 * cur.1)
                    .unwrap_or(list.len() - 1),
            };
            settings.resolution = list[next];
        }
        SettingsAction::Lang(l) => {
            if lang.0 != l {
                i18n::choose_language(l, &mut lang, &mut settings);
            }
        }
        SettingsAction::Unbind(a) => {
            if screen.pad_view {
                settings.controller.bindings.clear(a);
            } else {
                settings.bindings.clear(a);
            }
            screen.capturing = None;
        }
        SettingsAction::PadView(v) => {
            screen.pad_view = v;
            screen.capturing = None;
        }
        SettingsAction::Graphics(g) => g.apply(&mut settings.graphics),
        SettingsAction::Rebind(a) => {
            screen.capturing = if screen.capturing == Some(a) {
                None
            } else {
                Some(a)
            };
        }
        SettingsAction::ModToggle(_) | SettingsAction::ModMove(..) => {
            crate::mods::apply_action(&mut settings, *action)
        }
        SettingsAction::OpenCrashFolder
        | SettingsAction::ResetAnalyticsId
        | SettingsAction::OpenModsFolder => {}
    }
}

#[allow(clippy::type_complexity)]
fn settings_button_colors(
    screen: Res<SettingsScreen>,
    lang: Res<CurrentLang>,
    mut q: Query<
        (
            &Hovered,
            Has<Pressed>,
            &SettingsAction,
            &mut BackgroundColor,
        ),
        (With<Button>, Without<crate::ui::theme::ButtonLook>),
    >,
) {
    for (hovered, pressed, action, mut bg) in &mut q {
        let active = match action {
            SettingsAction::Tab(t) => screen.tab == *t,
            SettingsAction::Rebind(a) => screen.capturing == Some(*a),
            SettingsAction::PadView(v) => screen.pad_view == *v,
            SettingsAction::Lang(l) => lang.0 == *l,
            _ => false,
        };
        let c = if pressed {
            BTN_PRESS
        } else if active {
            BTN_ACTIVE
        } else if hovered.get() {
            BTN_HOVER
        } else {
            BTN
        };
        if bg.0 != c {
            bg.0 = c;
        }
    }
}

pub(crate) const PANEL_W: f32 = 760.0;
pub(crate) const LABEL_W: f32 = 260.0;

pub(crate) fn label(id: &str) -> impl Bundle {
    (
        Text::new(text(id)),
        font(15.0),
        TextColor(INK),
        Node {
            width: px(LABEL_W),
            ..default()
        },
    )
}

pub(crate) fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(8),
        min_height: px(34),
        ..default()
    }
}

fn value_text(s: String) -> impl Bundle {
    (
        Text::new(s),
        font(15.0),
        TextColor(INK),
        TextLayout::justify(Justify::Center),
        Node {
            width: px(220),
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}

/// A quiet explanatory line under a page's rows.
pub(crate) fn note(p: &mut ChildSpawnerCommands, id: &str) {
    p.spawn((
        Text::new(text(id)),
        font(13.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::top(px(8)),
            max_width: px(PANEL_W - 48.0),
            ..default()
        },
    ));
}

/// A labelled value with step buttons either side ("-" / "+" or "<" / ">").
pub(crate) fn stepper_row(
    p: &mut ChildSpawnerCommands,
    id: &str,
    back: SettingsAction,
    forward: SettingsAction,
    arrows: (&str, &str),
    shown: String,
) {
    p.spawn(row()).with_children(|r| {
        r.spawn(label(id));
        r.spawn(settings_button(back, arrows.0.into(), 36.0));
        r.spawn(value_text(shown));
        r.spawn(settings_button(forward, arrows.1.into(), 36.0));
    });
}

/// A labelled On/Off button.
pub(crate) fn switch_row(p: &mut ChildSpawnerCommands, id: &str, action: SettingsAction, on: bool) {
    p.spawn(row()).with_children(|r| {
        r.spawn(label(id));
        let state = text(if on { "settings-on" } else { "settings-off" });
        r.spawn(settings_button(action, state, 120.0));
    });
}

/// A thin rule between groups of rows.
pub(crate) fn divider(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Node {
            height: px(1),
            margin: UiRect::vertical(px(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.55, 0.78, 1.0, 0.12)),
    ));
}

fn slider_row(p: &mut ChildSpawnerCommands, id: &str, slider: Slider, shown: String) {
    p.spawn(row()).with_children(|r| {
        r.spawn(label(id));
        r.spawn(settings_button(
            SettingsAction::Step(slider, -1),
            "-".into(),
            36.0,
        ));
        r.spawn(value_text(shown));
        r.spawn(settings_button(
            SettingsAction::Step(slider, 1),
            "+".into(),
            36.0,
        ));
    });
}

fn choice_row(p: &mut ChildSpawnerCommands, id: &str, choice: Choice, shown: String) {
    p.spawn(row()).with_children(|r| {
        r.spawn(label(id));
        r.spawn(settings_button(
            SettingsAction::Cycle(choice, -1),
            "<".into(),
            36.0,
        ));
        r.spawn(value_text(shown));
        r.spawn(settings_button(
            SettingsAction::Cycle(choice, 1),
            ">".into(),
            36.0,
        ));
    });
}

pub(crate) fn toggle_row(p: &mut ChildSpawnerCommands, id: &str, flag: Flag, on: bool) {
    p.spawn(row()).with_children(|r| {
        r.spawn(label(id));
        let state = text(if on { "settings-on" } else { "settings-off" });
        r.spawn(settings_button(SettingsAction::Toggle(flag), state, 120.0));
    });
}

/// "Off" or "Every 5 minutes".
pub fn autosave_text(minutes: u32) -> String {
    if minutes == 0 {
        text("settings-off")
    } else {
        i18n::tf(
            "settings-autosave-every",
            &crate::targs! { "minutes" => minutes as i64 },
        )
    }
}

pub(crate) fn percent_text(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

fn mult_text(v: f32) -> String {
    format!("{v:.2}x")
}

/// Rebuild the screen whenever it opens, changes page, or a setting changes.
#[allow(clippy::too_many_arguments)]
fn rebuild_screen(
    mut commands: Commands,
    screen: Res<SettingsScreen>,
    settings: Res<Settings>,
    lang: Res<CurrentLang>,
    updates: Option<Res<crate::update::Updates>>,
    roots: Query<Entity, With<SettingsRoot>>,
    telemetry: Res<crate::telemetry::Telemetry>,
    pads: Query<(&Gamepad, Option<&Name>)>,
    scrolls: Query<&ScrollPosition, With<BindingsScroll>>,
    bodies: Query<&ScrollPosition, (With<BodyScroll>, Without<BindingsScroll>)>,
    layout: Res<crate::ui::layout::Screen>,
    mut pad_count: Local<usize>,
    mut last_view: Local<(Tab, bool)>,
    mut was_short: Local<bool>,
) {
    let pads_changed = pads.iter().len() != *pad_count;
    *pad_count = pads.iter().len();
    let short = layout.short;
    let short_changed = short != *was_short;
    *was_short = short;
    if !screen.is_changed()
        && !settings.is_changed()
        && !lang.is_changed()
        && !pads_changed
        && !short_changed
    {
        return;
    }
    let pad_name = crate::gamepad::controller_name(&pads);
    // Keep the page and the bindings list where they were scrolled to, unless the page or
    // view changed (a setting changing rebuilds the whole screen).
    let view = (screen.tab, screen.pad_view);
    let (scroll, body_scroll) = if view == *last_view {
        (
            scrolls.iter().next().map(|p| p.0).unwrap_or_default(),
            bodies.iter().next().map(|p| p.0).unwrap_or_default(),
        )
    } else {
        (Vec2::ZERO, Vec2::ZERO)
    };
    *last_view = view;
    for e in &roots {
        commands.entity(e).despawn();
    }
    if !screen.open {
        return;
    }
    let s = &*settings;
    commands
        .spawn((
            SettingsRoot,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(if short { 6 } else { 16 })),
                ..default()
            },
            // Dims the game and catches clicks meant for it.
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if short { 4 } else { 10 }),
                    padding: if short {
                        UiRect::axes(px(24), px(10))
                    } else {
                        UiRect::all(px(24))
                    },
                    width: px(PANEL_W),
                    max_width: percent(100),
                    // Never taller than the screen: the page in the middle scrolls instead.
                    max_height: percent(100),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.02, 0.05, 0.1)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new(text("settings-title")),
                    font(if short { 22.0 } else { 30.0 }),
                    TextColor(INK),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                if short {
                    // One row of tabs that scrolls sideways, so the page keeps its height.
                    let row = crate::ui::hscroll::spawn(panel, PANEL_W - 48.0, 8.0);
                    panel.commands().entity(row).with_children(|tabs| {
                        for t in Tab::ALL {
                            // As wide as its name, on one line, since the row can scroll.
                            tabs.spawn(tab_button(t)).insert(Node {
                                min_width: px(112),
                                min_height: px(30),
                                flex_shrink: 0.0,
                                padding: UiRect::axes(px(10), px(3)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            });
                        }
                    });
                } else {
                    panel
                        .spawn(Node {
                            column_gap: px(8),
                            row_gap: px(6),
                            flex_wrap: FlexWrap::Wrap,
                            flex_shrink: 0.0,
                            margin: UiRect::bottom(px(6)),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for t in Tab::ALL {
                                tabs.spawn(tab_button(t));
                            }
                        });
                }
                // The page itself scrolls when it is taller than the room left for it. The
                // rows sit in an inner column that keeps its full height, so they never squash.
                let scroller = (
                    BodyScroll,
                    crate::ui::layout::scroll_y(Node {
                        flex_direction: FlexDirection::Column,
                        min_height: if short { px(0) } else { px(430) },
                        flex_shrink: 1.0,
                        ..default()
                    }),
                    ScrollPosition(body_scroll),
                );
                let body = Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    flex_shrink: 0.0,
                    padding: UiRect::right(px(6)),
                    ..default()
                };
                panel.spawn(scroller).with_children(|page| {
                    page.spawn(body).with_children(|b| match screen.tab {
                        Tab::General => general_page(b, s, updates.as_deref()),
                        Tab::Audio => {
                            slider_row(
                                b,
                                "settings-audio-master",
                                Slider::Master,
                                percent_text(s.master_volume),
                            );
                            slider_row(
                                b,
                                "settings-audio-music",
                                Slider::Music,
                                percent_text(s.music_volume),
                            );
                            slider_row(
                                b,
                                "settings-audio-ambience",
                                Slider::Ambience,
                                percent_text(s.ambience_volume),
                            );
                            slider_row(
                                b,
                                "settings-audio-life",
                                Slider::Life,
                                percent_text(s.life_volume),
                            );
                            slider_row(
                                b,
                                "settings-audio-effects",
                                Slider::Effects,
                                percent_text(s.effects_volume),
                            );
                            toggle_row(b, "settings-audio-mute", Flag::Muted, s.muted);
                            toggle_row(
                                b,
                                "settings-audio-background",
                                Flag::MuteInBackground,
                                s.mute_in_background,
                            );
                            note(b, "settings-audio-note");
                        }
                        Tab::Display => {
                            choice_row(
                                b,
                                "settings-display-mode",
                                Choice::DisplayMode,
                                text(s.display_mode.text_id()),
                            );
                            choice_row(
                                b,
                                "settings-display-resolution",
                                Choice::Resolution,
                                format!("{} x {}", s.resolution.0, s.resolution.1),
                            );
                            toggle_row(b, "settings-display-vsync", Flag::Vsync, s.vsync);
                            slider_row(
                                b,
                                "settings-display-ui-scale",
                                Slider::UiScale,
                                percent_text(s.ui_scale),
                            );
                            note(b, "settings-display-resolution-note");
                        }
                        Tab::Graphics => crate::graphics::graphics_page(b, s),
                        Tab::Controls => {
                            controls_page(b, s, &screen, pad_name.clone(), scroll, short)
                        }
                        Tab::Moments => moments_page(b, s),
                        Tab::Access => access_page(b, s),
                        Tab::Privacy => crate::telemetry::privacy_page(b, s, &telemetry.0),
                        Tab::Mods => crate::mods::mods_page(b, s),
                    });
                });
                panel
                    .spawn(Node {
                        column_gap: px(10),
                        justify_content: JustifyContent::FlexEnd,
                        flex_shrink: 0.0,
                        margin: UiRect::top(px(if short { 2 } else { 6 })),
                        ..default()
                    })
                    .with_children(|f| {
                        f.spawn(settings_button(
                            SettingsAction::ResetTab,
                            text("settings-reset-tab"),
                            170.0,
                        ));
                        f.spawn(settings_button(
                            SettingsAction::Close,
                            text("settings-done"),
                            120.0,
                        ));
                    });
            });
        });
}

fn general_page(
    b: &mut ChildSpawnerCommands,
    s: &Settings,
    updates: Option<&crate::update::Updates>,
) {
    b.spawn(row()).with_children(|r| {
        r.spawn(label("settings-general-language"));
        r.spawn((
            LanguageSlot,
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(4),
                width: px(PANEL_W - LABEL_W - 60.0),
                ..default()
            },
        ))
        .with_children(|slot| {
            // Each language named in itself.
            for l in Lang::ALL {
                slot.spawn(crate::ui::sized_button(
                    SettingsAction::Lang(l),
                    i18n::endonym(l),
                    104.0,
                    14.0,
                    28.0,
                ));
            }
        });
    });
    choice_row(
        b,
        "settings-general-autosave",
        Choice::Autosave,
        autosave_text(s.autosave_minutes),
    );
    if let Some(u) = updates {
        if crate::update::can_check(u) {
            toggle_row(
                b,
                "settings-general-updates",
                Flag::CheckUpdates,
                s.check_updates,
            );
        }
        crate::update::settings_rows(b, u);
    }
    b.spawn((
        Text::new(format!(
            "{}\n{}",
            text("settings-general-where"),
            settings_path().display()
        )),
        font(12.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::top(px(16)),
            ..default()
        },
    ));
}

fn moments_page(b: &mut ChildSpawnerCommands, s: &Settings) {
    b.spawn((
        Text::new(text("settings-moments-intro")),
        font(13.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::bottom(px(8)),
            ..default()
        },
    ));
    let m = &s.moments;
    toggle_row(b, "settings-moments-enabled", Flag::Moments, m.enabled);
    toggle_row(b, "settings-moments-zoom", Flag::MomentZoom, m.zoom);
    toggle_row(b, "settings-gazette", Flag::Gazette, m.gazette);
    b.spawn(Node {
        height: px(1),
        margin: UiRect::vertical(px(6)),
        ..default()
    })
    .insert(BackgroundColor(Color::srgba(0.55, 0.78, 1.0, 0.12)));
    for k in MomentKind::ALL {
        toggle_row(b, k.setting_id(), Flag::Moment(k), m.get(k));
    }
}

fn access_page(b: &mut ChildSpawnerCommands, s: &Settings) {
    let a = &s.access;
    choice_row(
        b,
        "access-palette",
        Choice::Palette,
        text(a.palette.text_id()),
    );
    // A preview of the map-layer ramp and the log's event colours in the chosen palette.
    b.spawn(row()).with_children(|r| {
        r.spawn(Node {
            width: px(LABEL_W),
            ..default()
        });
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        })
        .with_children(|c| {
            c.spawn(Node::default()).with_children(|ramp| {
                for i in 0..crate::light::STEPS {
                    ramp.spawn((
                        Node {
                            width: px(30),
                            height: px(14),
                            ..default()
                        },
                        BackgroundColor(crate::light::step_color(i)),
                    ));
                }
            });
            c.spawn(Node {
                column_gap: px(4),
                ..default()
            })
            .with_children(|kinds| {
                use crate::sim_plugin::LogKind as K;
                for k in [K::Life, K::Earth, K::Seasons, K::Olympus, K::Trouble] {
                    kinds.spawn((
                        Node {
                            width: px(56),
                            height: px(14),
                            border_radius: BorderRadius::all(px(7)),
                            ..default()
                        },
                        BackgroundColor(crate::ui::kind_color(k)),
                    ));
                }
            });
        });
    });
    toggle_row(b, "access-captions", Flag::Captions, a.captions);
    toggle_row(
        b,
        "access-reduce-motion",
        Flag::ReduceMotion,
        a.reduce_motion,
    );
    toggle_row(
        b,
        "access-high-contrast",
        Flag::HighContrast,
        a.high_contrast,
    );
    b.spawn((
        Text::new(text("access-note")),
        font(13.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::top(px(8)),
            ..default()
        },
    ));
}

/// The scrolling list of bindings on the Controls page; its scroll survives rebuilds.
#[derive(Component)]
struct BindingsScroll;

/// The scrolling page under the tabs; its scroll survives rebuilds.
#[derive(Component)]
struct BodyScroll;

fn tab_button(t: Tab) -> impl Bundle {
    settings_button(SettingsAction::Tab(t), text(t.text_id()), 112.0)
}

/// The Controls page: camera speeds, then keys, or controller options and buttons.
fn controls_page(
    b: &mut ChildSpawnerCommands,
    s: &Settings,
    screen: &SettingsScreen,
    pad_name: Option<String>,
    scroll: Vec2,
    short: bool,
) {
    b.spawn(Node {
        column_gap: px(8),
        margin: UiRect::bottom(px(4)),
        ..default()
    })
    .with_children(|r| {
        r.spawn(settings_button(
            SettingsAction::PadView(false),
            text("settings-controls-keyboard"),
            220.0,
        ));
        r.spawn(settings_button(
            SettingsAction::PadView(true),
            text("settings-controls-controller"),
            220.0,
        ));
    });
    if screen.pad_view {
        let status = match pad_name {
            Some(n) if !n.is_empty() => i18n::tf(
                "settings-controller-connected",
                &crate::targs! { "name" => n },
            ),
            Some(_) => i18n::tf(
                "settings-controller-connected",
                &crate::targs! { "name" => "?" },
            ),
            None => text("settings-controller-none"),
        };
        b.spawn((Text::new(status), font(14.0), TextColor(QUIET)));
        slider_row(
            b,
            "settings-controller-cursor",
            Slider::PadCursor,
            mult_text(s.controller.cursor_speed),
        );
        toggle_row(
            b,
            "settings-controller-swap",
            Flag::SwapSticks,
            s.controller.swap_sticks,
        );
        let layout = if s.controller.swap_sticks {
            "settings-controller-layout-swapped"
        } else {
            "settings-controller-layout"
        };
        b.spawn((Text::new(text(layout)), font(13.0), TextColor(INK)));
    } else {
        slider_row(
            b,
            "settings-camera-rotate",
            Slider::Rotate,
            mult_text(s.camera_rotate),
        );
        slider_row(
            b,
            "settings-camera-zoom",
            Slider::Zoom,
            mult_text(s.camera_zoom),
        );
        slider_row(
            b,
            "settings-camera-pan",
            Slider::Pan,
            mult_text(s.camera_pan),
        );
        toggle_row(b, "settings-camera-invert", Flag::Invert, s.invert_vertical);
    }
    // Bindings in two columns, scrolling. On a short screen the whole page scrolls, so the
    // list takes its full height rather than scrolling inside a scroll.
    let height = if short {
        Val::Auto
    } else if screen.pad_view {
        px(200)
    } else {
        px(236)
    };
    let mut list = b.spawn((
        BindingsScroll,
        Node {
            column_gap: px(24),
            margin: UiRect::top(px(8)),
            height,
            flex_shrink: 0.0,
            overflow: if short {
                Overflow::visible()
            } else {
                Overflow::scroll_y()
            },
            align_items: AlignItems::FlexStart,
            ..default()
        },
    ));
    if !short {
        list.insert((bevy::ui_widgets::ScrollArea, ScrollPosition(scroll)));
    }
    list.with_children(|cols| {
        // On the controller view, the actions a controller has buttons for come first.
        let mut order = Action::ALL.to_vec();
        if screen.pad_view {
            order.sort_by_key(|a| crate::gamepad::default_button(*a).is_none());
        }
        let half = order.len().div_ceil(2);
        for chunk in order.chunks(half) {
            cols.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|col| {
                for &a in chunk {
                    binding_row(col, s, screen, a);
                }
            });
        }
    });
    let help = if screen.pad_view {
        "settings-controller-help"
    } else {
        "settings-controls-help"
    };
    b.spawn((
        Text::new(text(help)),
        font(12.0),
        TextColor(QUIET),
        Node {
            margin: UiRect::top(px(8)),
            ..default()
        },
    ));
}

fn binding_row(col: &mut ChildSpawnerCommands, s: &Settings, screen: &SettingsScreen, a: Action) {
    col.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(6),
        ..default()
    })
    .with_children(|r| {
        r.spawn((
            Text::new(text(a.text_id())),
            font(13.0),
            TextColor(INK),
            Node {
                width: px(160),
                ..default()
            },
        ));
        let shown = if screen.capturing == Some(a) {
            text(if screen.pad_view {
                "settings-controller-press"
            } else {
                "settings-controls-press"
            })
        } else if screen.pad_view {
            s.controller.bindings.label(a)
        } else {
            s.bindings.label(a)
        };
        r.spawn(crate::ui::sized_button(
            SettingsAction::Rebind(a),
            shown,
            128.0,
            13.0,
            22.0,
        ));
        r.spawn(crate::ui::sized_button(
            SettingsAction::Unbind(a),
            "\u{00d7}",
            24.0,
            13.0,
            22.0,
        ));
    });
}

/// Display mode, window size and vsync as last applied to the window.
type AppliedDisplay = (DisplayMode, (u32, u32), bool);

/// Apply display settings to the window when they change.
fn apply_window(
    settings: Res<Settings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut applied: Local<Option<AppliedDisplay>>,
) {
    let now = (settings.display_mode, settings.resolution, settings.vsync);
    // The window was opened with these settings; only react to later changes.
    let Some(prev) = *applied else {
        *applied = Some(now);
        return;
    };
    if prev == now {
        return;
    }
    *applied = Some(now);
    let Ok(mut w) = windows.single_mut() else {
        return;
    };
    if prev.0 != now.0 {
        w.mode = now.0.window_mode();
    }
    // Switching back to windowed restores the chosen size too.
    if now.0 == DisplayMode::Windowed && (prev.1 != now.1 || prev.0 != now.0) {
        w.resolution.set(now.1.0 as f32, now.1.1 as f32);
    }
    if prev.2 != now.2 {
        w.present_mode = settings.present_mode();
    }
}

/// `SEA_KEEPER_WINDOW=914x411` opens the window at that size (logical pixels), below the
/// smallest size the settings allow, to check phone layouts on a desktop (see `ui/layout.rs`).
fn dev_window_size() -> Option<(u32, u32)> {
    let v = crate::appenv::var("WINDOW").ok()?;
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// The interface is laid out for a 1280 x 720 screen or larger. On a smaller window or screen it
/// shrinks to fit, down to 70%, and the player's interface size multiplies that.
pub fn fit_scale(width: f32, height: f32) -> f32 {
    if !(width > 0.0 && height > 0.0) {
        return 1.0;
    }
    (width / 1280.0).min(height / 720.0).clamp(0.7, 1.0)
}

fn apply_ui_scale(
    settings: Res<Settings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
) {
    let fit = windows
        .single()
        .map(|w| fit_scale(w.width(), w.height()))
        .unwrap_or(1.0);
    let want = settings.ui_scale * fit;
    if (scale.0 - want).abs() > 1e-3 {
        scale.0 = want;
    }
}

fn refresh_hint(settings: Res<Settings>, mut q: Query<&mut Text, With<ControlsHint>>) {
    if !settings.is_changed() {
        return;
    }
    let hint = controls_hint(&settings);
    for mut t in &mut q {
        if **t != hint {
            **t = hint.clone();
        }
    }
}

/// Write settings to disk whenever they change.
fn persist(settings: Res<Settings>) {
    if settings.is_changed()
        && !settings.is_added()
        && let Err(e) = settings.save()
    {
        warn!(
            "Could not save settings to {}: {e}",
            settings_path().display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_ron() {
        let mut s = Settings {
            master_volume: 0.35,
            display_mode: DisplayMode::Borderless,
            language: Some("pt-BR".into()),
            ..Default::default()
        };
        s.bindings.rebind(Action::Pause, KeyCode::KeyP);
        let back = Settings::from_ron(&s.to_ron()).expect("parses");
        assert_eq!(back, s);
        assert!(s.to_ron().contains("KeyP"));
    }

    #[test]
    fn old_or_partial_files_fill_in_defaults() {
        let s = Settings::from_ron(
            "(master_volume: 0.5, bindings: { Pause: \"KeyP\", Mute: \"NotAKey\" })",
        )
        .expect("parses");
        assert_eq!(s.master_volume, 0.5);
        assert_eq!(s.bindings.key(Action::Pause), Some(KeyCode::KeyP));
        assert_eq!(s.bindings.key(Action::Mute), Some(KeyCode::KeyM));
        assert_eq!(s.bindings.key(Action::PanForward), Some(KeyCode::KeyW));
        assert_eq!(s.autosave_minutes, 5);
    }

    #[test]
    fn old_autosave_off_carries_over() {
        let s = Settings::from_ron("(autosave: false)").expect("parses");
        assert_eq!(s.autosave_minutes, 0);
        assert!(
            !s.to_ron().contains("autosave:"),
            "the old field is not written back"
        );
        let s = Settings::from_ron("(autosave: true)").expect("parses");
        assert_eq!(s.autosave_minutes, 5);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let s = Settings::from_ron(
            "(master_volume: 7.0, ui_scale: 0.1, camera_pan: 99.0, resolution: (10, 10))",
        )
        .expect("parses");
        assert_eq!(s.master_volume, 1.0);
        assert_eq!(s.ui_scale, 0.75);
        assert_eq!(s.camera_pan, 3.0);
        assert_eq!(s.resolution, (800, 600));
    }

    #[test]
    fn rebinding_a_used_key_swaps() {
        let mut b = Bindings::default();
        b.rebind(Action::PanForward, KeyCode::KeyS);
        assert_eq!(b.key(Action::PanForward), Some(KeyCode::KeyS));
        assert_eq!(b.key(Action::PanBack), Some(KeyCode::KeyW));
    }

    #[test]
    fn unbound_keys_round_trip_and_new_actions_keep_clear_of_used_keys() {
        let mut b = Bindings::default();
        b.clear(Action::Mute);
        assert_eq!(b.label(Action::Mute), UNBOUND);
        let s = Settings {
            bindings: b,
            ..default()
        };
        let back = Settings::from_ron(&s.to_ron()).expect("parses");
        assert_eq!(back.bindings.key(Action::Mute), None);
        // A file from before TiltUp existed, with T already on Pause: TiltUp starts unbound,
        // and actions it doesn't collide with get their defaults.
        let s = Settings::from_ron("(bindings: { Pause: \"KeyT\" })").expect("parses");
        assert_eq!(s.bindings.key(Action::TiltUp), None);
        assert_eq!(s.bindings.key(Action::TiltDown), Some(KeyCode::KeyG));
        // Rebinding into an unbound action's slot leaves the other one unbound.
        let mut b = Bindings::default();
        b.clear(Action::Mute);
        b.rebind(Action::Mute, KeyCode::KeyW);
        assert_eq!(b.key(Action::Mute), Some(KeyCode::KeyW));
        assert_eq!(b.key(Action::PanForward), None);
    }

    #[test]
    fn default_bindings_are_unique_and_bindable() {
        let b = Bindings::default();
        let mut keys: Vec<_> = Action::ALL
            .iter()
            .map(|a| b.key(*a).expect("every action has a default key"))
            .collect();
        assert!(keys.iter().all(|k| bindable(*k)));
        keys.sort_by_key(|k| format!("{k:?}"));
        keys.dedup();
        assert_eq!(keys.len(), Action::ALL.len());
    }

    #[test]
    fn every_text_id_has_english() {
        for a in Action::ALL {
            assert_ne!(text(a.text_id()), a.text_id());
        }
        for t in Tab::ALL {
            assert_ne!(text(t.text_id()), t.text_id());
        }
        for m in DisplayMode::ALL {
            assert_ne!(text(m.text_id()), m.text_id());
        }
        for p in crate::access::Palette::ALL {
            assert_ne!(text(p.text_id()), p.text_id());
        }
    }

    #[test]
    fn music_has_its_own_volume() {
        let s = Settings::from_ron("(music_volume: 0.3)").expect("parses");
        assert_eq!(s.music_volume, 0.3);
        assert_eq!(s.ambience_volume, Settings::default().ambience_volume);
        assert!((s.music_level() - 0.3 * s.master_volume).abs() < 1e-6);
    }

    #[test]
    fn channel_levels_count_master_and_mute() {
        let mut s = Settings {
            master_volume: 0.5,
            ambience_volume: 0.4,
            life_volume: 0.8,
            ..Default::default()
        };
        assert!((s.ambience_level() - 0.2).abs() < 1e-6);
        assert!((s.life_level() - 0.4).abs() < 1e-6);
        s.muted = true;
        assert_eq!(s.life_level(), 0.0);
    }
}
