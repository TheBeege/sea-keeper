//! The crash log, and crash reports for players who opted in.
//!
//! [`install`] runs first thing in `main`. From then on any panic, on any thread, writes one
//! plain-text report into the `crashes` folder (next to `saves`): what went wrong and where,
//! the game's version, the operating system, the graphics card and driver, what the game was
//! doing, and the last warnings it logged. The player can open the folder from
//! Settings > Privacy and attach the file to a bug report.
//!
//! If the player turned crash reports on and the build has a crash service, the report is
//! also sent, right away (with a short timeout) and again on the next launch if that failed.
//! The service only needs to understand Sentry's envelope format, which Sentry, GlitchTip and
//! Bugsink all do.

use super::{Backends, app_version, file_time, iso_time, now_secs, os_name, random_hex};
use crate::AppState;
use bevy::log::BoxedLayer;
use bevy::log::tracing::{Event, Level, Subscriber, field::Field, field::Visit};
use bevy::log::tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Warnings and errors kept for the next report.
const RECENT_LINES: usize = 40;
/// Reports older than this are not sent on a later launch.
const MAX_AGE_SECS: u64 = 30 * 86_400;
/// At most this many old reports go out per launch.
const MAX_RESEND: usize = 5;

static BACKENDS: OnceLock<Backends> = OnceLock::new();
static CONSENT: AtomicBool = AtomicBool::new(false);
static REPORTED: AtomicBool = AtomicBool::new(false);
static CONTEXT: Mutex<CrashContext> = Mutex::new(CrashContext::EMPTY);
static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// The services this build may send to, read once.
pub fn backends() -> &'static Backends {
    BACKENDS.get_or_init(Backends::from_env)
}

/// A Sentry-style DSN: `https://<public key>@<host>/<project id>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dsn {
    /// The envelope endpoint, `https://<host>/api/<project>/envelope/`.
    pub endpoint: String,
    pub key: String,
}

impl Dsn {
    pub fn parse(s: &str) -> Option<Dsn> {
        let (scheme, rest) = s.split_once("://")?;
        if scheme != "https" && scheme != "http" {
            return None;
        }
        let (key, rest) = rest.split_once('@')?;
        let key = key.split(':').next()?;
        let (host, path) = rest.split_once('/')?;
        let path = path.trim_end_matches('/');
        let (prefix, project) = match path.rsplit_once('/') {
            Some((p, id)) => (format!("/{p}"), id),
            None => (String::new(), path),
        };
        if key.is_empty() || host.is_empty() || project.is_empty() {
            return None;
        }
        Some(Dsn {
            endpoint: format!("{scheme}://{host}{prefix}/api/{project}/envelope/"),
            key: key.to_string(),
        })
    }
}

/// What the game was doing, kept fresh for a report.
#[derive(Clone, Debug, Default)]
pub struct CrashContext {
    pub gpu: Option<Gpu>,
    pub screen: &'static str,
    pub start: Option<String>,
    pub map_size: usize,
    pub year: u32,
    pub tick: u64,
    pub speed: f32,
    pub language: &'static str,
}

impl CrashContext {
    const EMPTY: CrashContext = CrashContext {
        gpu: None,
        screen: "starting",
        start: None,
        map_size: 0,
        year: 0,
        tick: 0,
        speed: 0.0,
        language: "",
    };
}

#[derive(Clone, Debug, Default)]
pub struct Gpu {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub kind: String,
    pub driver: String,
    pub driver_info: String,
    pub backend: String,
}

/// Set the panic hook. Call before anything else in `main`.
pub fn install(crash_reports: bool) {
    CONSENT.store(crash_reports, Ordering::Relaxed);
    let _ = backends();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        // Bevy re-raises a system's panic on the main thread; the first one is the real one.
        if REPORTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let message = match info.payload().downcast_ref::<&str>() {
            Some(s) => s.to_string(),
            None => match info.payload().downcast_ref::<String>() {
                Some(s) => s.clone(),
                None => "(no message)".to_string(),
            },
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let report = Report {
            id: random_hex(16),
            time: now_secs(),
            message: scrub(&message),
            location,
            thread,
            backtrace,
            context: CONTEXT.try_lock().map(|c| c.clone()).unwrap_or_default(),
            recent: RECENT
                .try_lock()
                .map(|r| r.iter().map(|l| scrub(l)).collect())
                .unwrap_or_default(),
        };
        let dir = crash_dir();
        match report.write(&dir) {
            Ok(path) => {
                eprintln!("A crash report was saved to {}", path.display());
                if CONSENT.load(Ordering::Relaxed)
                    && let Some(dsn) = &backends().crash
                    && send(dsn, &report, Duration::from_secs(5)).is_ok()
                {
                    mark_sent(&dir, &report.file_name());
                }
            }
            Err(e) => eprintln!("Could not save a crash report: {e}"),
        }
    }));
}

/// A message can quote a file path inside the player's home folder, which names them.
/// Replace that folder with `~`.
pub fn scrub(text: &str) -> String {
    match dirs::home_dir() {
        Some(home) => {
            let home = home.display().to_string();
            if home.len() > 1 {
                text.replace(&home, "~")
            } else {
                text.to_string()
            }
        }
        None => text.to_string(),
    }
}

/// `SEA_KEEPER_CRASH_DIR`, else `crashes` in the user's data folder, next to `saves`.
pub fn crash_dir() -> PathBuf {
    if let Some(dir) = crate::appenv::var_os("CRASH_DIR") {
        return PathBuf::from(dir);
    }
    crate::sim_plugin::save_dir().with_file_name("crashes")
}

/// One crash.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub id: String,
    pub time: u64,
    pub message: String,
    pub location: String,
    pub thread: String,
    pub backtrace: String,
    pub context: CrashContext,
    pub recent: Vec<String>,
}

impl Report {
    pub fn file_name(&self) -> String {
        format!("crash-{}-{}.txt", file_time(self.time), &self.id[..8])
    }

    /// The report as the player sees it, and as it is read back for sending later.
    pub fn to_text(&self) -> String {
        let c = &self.context;
        let mut s = String::new();
        let _ = writeln!(s, "Sea Keeper crash report");
        let _ = writeln!(
            s,
            "Please attach this file to a bug report: https://github.com/TheBeege/sea-keeper/issues"
        );
        let _ = writeln!(s);
        let _ = writeln!(s, "id: {}", self.id);
        let _ = writeln!(s, "time: {}", iso_time(self.time));
        let _ = writeln!(s, "version: {}", app_version());
        let _ = writeln!(
            s,
            "build: {}",
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
        );
        let _ = writeln!(s, "os: {} {}", os_name(), std::env::consts::ARCH);
        if let Some(g) = &c.gpu {
            let _ = writeln!(s, "gpu: {}", g.name);
            let _ = writeln!(s, "gpu-ids: {:04x}:{:04x}", g.vendor, g.device);
            let _ = writeln!(s, "gpu-type: {}", g.kind);
            let _ = writeln!(s, "gpu-backend: {}", g.backend);
            let _ = writeln!(s, "gpu-driver: {} {}", g.driver, g.driver_info);
        } else {
            let _ = writeln!(s, "gpu: (not started yet)");
        }
        let _ = writeln!(s, "screen: {}", c.screen);
        if let Some(start) = &c.start {
            let _ = writeln!(s, "start: {start}");
            let _ = writeln!(s, "map-size: {}", c.map_size);
            let _ = writeln!(s, "year: {}", c.year);
            let _ = writeln!(s, "tick: {}", c.tick);
            let _ = writeln!(s, "speed: {}", c.speed);
        }
        let _ = writeln!(s, "language: {}", c.language);
        let _ = writeln!(s, "thread: {}", self.thread);
        let _ = writeln!(s, "location: {}", self.location);
        let _ = writeln!(s);
        let _ = writeln!(s, "--- message");
        let _ = writeln!(s, "{}", self.message);
        let _ = writeln!(s, "--- recent warnings");
        for line in &self.recent {
            let _ = writeln!(s, "{line}");
        }
        let _ = writeln!(s, "--- backtrace");
        let _ = write!(s, "{}", self.backtrace);
        s
    }

    /// Read a report back from its text. Unknown or missing lines are left empty.
    pub fn from_text(text: &str) -> Option<Report> {
        let mut r = Report::default();
        let mut gpu = Gpu::default();
        let mut have_gpu = false;
        let mut section = "";
        let mut message = Vec::new();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix("--- ") {
                section = match name {
                    "message" => "message",
                    "recent warnings" => "recent",
                    "backtrace" => "backtrace",
                    _ => "",
                };
                continue;
            }
            match section {
                "message" => message.push(line),
                "recent" => r.recent.push(line.to_string()),
                "backtrace" => {
                    r.backtrace.push_str(line);
                    r.backtrace.push('\n');
                }
                _ => {
                    let Some((k, v)) = line.split_once(": ") else {
                        continue;
                    };
                    let v = v.trim();
                    match k {
                        "id" => r.id = v.to_string(),
                        "time" => r.time = parse_iso(v).unwrap_or(0),
                        "gpu" if v != "(not started yet)" => {
                            gpu.name = v.to_string();
                            have_gpu = true;
                        }
                        "gpu-type" => gpu.kind = v.to_string(),
                        "gpu-backend" => gpu.backend = v.to_string(),
                        "gpu-driver" => gpu.driver = v.to_string(),
                        "start" => r.context.start = Some(v.to_string()),
                        "map-size" => r.context.map_size = v.parse().unwrap_or(0),
                        "year" => r.context.year = v.parse().unwrap_or(0),
                        "tick" => r.context.tick = v.parse().unwrap_or(0),
                        "speed" => r.context.speed = v.parse().unwrap_or(0.0),
                        "thread" => r.thread = v.to_string(),
                        "location" => r.location = v.to_string(),
                        _ => {}
                    }
                }
            }
        }
        r.message = message.join("\n");
        if have_gpu {
            r.context.gpu = Some(gpu);
        }
        (!r.id.is_empty()).then_some(r)
    }

    pub fn write(&self, dir: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(self.file_name());
        std::fs::write(&path, self.to_text())?;
        Ok(path)
    }

    /// The report as a Sentry event. Only what is in the report file goes out: no user, no
    /// computer name, no IP address set by us.
    pub fn to_event(&self) -> serde_json::Value {
        use serde_json::json;
        let c = &self.context;
        let mut contexts = json!({
            "os": { "name": os_name() },
            "device": { "arch": std::env::consts::ARCH },
            "app": { "app_version": app_version() },
        });
        if let Some(g) = &c.gpu {
            contexts["gpu"] = json!({
                "name": g.name,
                "vendor_id": format!("0x{:04x}", g.vendor),
                "id": format!("0x{:04x}", g.device),
                "api_type": g.backend,
                "version": format!("{} {}", g.driver, g.driver_info).trim(),
            });
        }
        let mut tags = json!({
            "screen": c.screen,
            "thread": self.thread,
        });
        if let Some(start) = &c.start {
            tags["start"] = json!(start);
            tags["map_size"] = json!(c.map_size.to_string());
        }
        if !c.language.is_empty() {
            tags["language"] = json!(c.language);
        }
        let breadcrumbs: Vec<_> = self
            .recent
            .iter()
            .map(|l| json!({ "category": "log", "message": l, "level": "warning" }))
            .collect();
        let first_line = self.message.lines().next().unwrap_or("");
        json!({
            "event_id": self.id,
            "timestamp": iso_time(self.time),
            "platform": "native",
            "level": "fatal",
            "logger": "panic",
            "release": format!("sea-keeper@{}", app_version()),
            "environment": if cfg!(debug_assertions) { "debug" } else { "release" },
            "exception": { "values": [{
                "type": "panic",
                "value": first_line,
                "module": self.location,
                "mechanism": { "type": "panic", "handled": false },
                "stacktrace": { "frames": frames(&self.backtrace) },
            }]},
            "contexts": contexts,
            "tags": tags,
            "extra": {
                "message": self.message,
                "location": self.location,
                "year": c.year,
                "tick": c.tick,
                "speed": c.speed,
            },
            "breadcrumbs": { "values": breadcrumbs },
        })
    }
}

/// `2026-12-13T11:58:39Z` back to Unix seconds.
fn parse_iso(s: &str) -> Option<u64> {
    let s = s.strip_suffix('Z')?;
    let (date, time) = s.split_once('T')?;
    let mut d = date.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.split(':').map(|p| p.parse::<u64>().ok());
    let (h, mi, sec) = (t.next()??, t.next()??, t.next()??);
    // Days from civil (Howard Hinnant).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days)
        .ok()
        .map(|d| d * 86_400 + h * 3600 + mi * 60 + sec)
}

/// Stack frames from a std backtrace, oldest first as Sentry wants them. Frames inside the
/// panic machinery are dropped.
fn frames(backtrace: &str) -> Vec<serde_json::Value> {
    let mut out: Vec<serde_json::Value> = Vec::new();
    for line in backtrace.lines() {
        let t = line.trim();
        if let Some(at) = t.strip_prefix("at ") {
            if let Some(last) = out.last_mut() {
                let mut parts = at.rsplitn(3, ':');
                let _col = parts.next();
                let lineno = parts.next().and_then(|l| l.parse::<u64>().ok());
                let file = parts.next().unwrap_or(at);
                // Only the file's place in the source tree, never a builder's home folder.
                let short = ["/src/", "\\src\\"]
                    .iter()
                    .filter_map(|m| file.rfind(m).map(|i| &file[i + 1..]))
                    .next()
                    .unwrap_or(file);
                last["filename"] = serde_json::json!(short);
                if let Some(n) = lineno {
                    last["lineno"] = serde_json::json!(n);
                }
            }
            continue;
        }
        let Some((num, func)) = t.split_once(": ") else {
            continue;
        };
        if num.parse::<u32>().is_err() {
            continue;
        }
        let in_app =
            func.contains("sea_keeper::") || func.starts_with("sim::") || func.contains("<sim::");
        out.push(serde_json::json!({ "function": func, "in_app": in_app }));
    }
    // Drop the hook and panic plumbing above the first frame of the code that panicked.
    let plumbing = |f: &serde_json::Value| {
        let name = f["function"].as_str().unwrap_or("");
        name.starts_with("std::")
            || name.starts_with("core::")
            || name.starts_with("std_")
            || name.contains("rust_begin_unwind")
            || name.starts_with("__rustc")
            || name.contains("backtrace")
            || name.contains("telemetry::crash")
            || name.starts_with("<alloc::boxed::Box")
    };
    let skip = out.iter().take_while(|f| plumbing(f)).count();
    let mut kept: Vec<_> = out.into_iter().skip(skip).collect();
    kept.reverse();
    kept
}

/// Send one report as a Sentry envelope.
pub fn send(dsn: &Dsn, report: &Report, timeout: Duration) -> Result<(), String> {
    let header = serde_json::json!({
        "event_id": report.id,
        "sent_at": iso_time(now_secs()),
    });
    let body = format!(
        "{header}\n{}\n{}\n",
        serde_json::json!({ "type": "event" }),
        report.to_event()
    );
    let auth = format!(
        "Sentry sentry_version=7, sentry_client=sea-keeper/{}, sentry_key={}",
        app_version(),
        dsn.key
    );
    super::agent(timeout)
        .post(&dsn.endpoint)
        .header("Content-Type", "application/x-sentry-envelope")
        .header("X-Sentry-Auth", &auth)
        .send(body.as_bytes())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Which reports the player has been told about, and which were sent.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Index {
    seen: Vec<String>,
    sent: Vec<String>,
}

impl Index {
    fn load(dir: &Path) -> Index {
        std::fs::read_to_string(dir.join("reports.ron"))
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save(&self, dir: &Path) {
        let _ = std::fs::create_dir_all(dir);
        if let Ok(text) = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()) {
            let _ = std::fs::write(dir.join("reports.ron"), text);
        }
    }

    /// Forget names whose files are gone, so the index doesn't grow forever.
    fn prune(&mut self, files: &[String]) {
        self.seen.retain(|n| files.contains(n));
        self.sent.retain(|n| files.contains(n));
    }
}

fn mark_sent(dir: &Path, name: &str) {
    let mut index = Index::load(dir);
    if !index.sent.iter().any(|n| n == name) {
        index.sent.push(name.to_string());
        index.save(dir);
    }
}

/// Crash files in the folder, oldest first.
pub fn report_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("crash-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    names
}

/// On launch: tell the player about crashes since last time, and send any unsent reports if
/// they opted in.
pub fn startup(
    mut notice: ResMut<crate::sim_plugin::MenuNotice>,
    settings: Res<crate::settings::Settings>,
) {
    let dir = crash_dir();
    let files = report_files(&dir);
    if files.is_empty() {
        return;
    }
    let mut index = Index::load(&dir);
    index.prune(&files);
    let new: Vec<&String> = files.iter().filter(|n| !index.seen.contains(n)).collect();
    if let Some(latest) = new.last() {
        notice.0 = Some(crate::i18n::tf(
            "crash-notice",
            &crate::targs! { "path" => dir.join(latest).display().to_string() },
        ));
    }
    index.seen = files.clone();
    index.save(&dir);

    let Some(dsn) = backends().crash.clone() else {
        return;
    };
    if !settings.privacy.crash_reports {
        return;
    }
    let now = now_secs();
    let unsent: Vec<String> = files
        .into_iter()
        .filter(|n| !index.sent.contains(n))
        .rev()
        .take(MAX_RESEND)
        .collect();
    if unsent.is_empty() {
        return;
    }
    // Off the main thread: a slow network must not hold up the title screen.
    let _ = std::thread::Builder::new()
        .name("crash-upload".into())
        .spawn(move || {
            for name in unsent {
                let Ok(text) = std::fs::read_to_string(dir.join(&name)) else {
                    continue;
                };
                let Some(report) = Report::from_text(&text) else {
                    continue;
                };
                if now.saturating_sub(report.time) > MAX_AGE_SECS {
                    continue;
                }
                match send(&dsn, &report, Duration::from_secs(10)) {
                    Ok(()) => mark_sent(&dir, &name),
                    Err(e) => {
                        warn!("could not send crash report {name}: {e}");
                        break;
                    }
                }
            }
        });
}

/// Keep the panic hook's copy of the player's choice current.
pub fn sync_consent(settings: Res<crate::settings::Settings>) {
    if settings.is_changed() {
        CONSENT.store(settings.privacy.crash_reports, Ordering::Relaxed);
    }
}

/// Keep what a report says about the game current. Cheap: a few copies, twice a second.
#[allow(clippy::too_many_arguments)]
pub fn update_context(
    time: Res<Time>,
    mut timer: Local<f32>,
    adapter: Option<Res<bevy::render::renderer::RenderAdapterInfo>>,
    state: Res<State<AppState>>,
    sim: Option<Res<crate::sim_plugin::SimRes>>,
    speed: Res<crate::sim_plugin::Speed>,
) {
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = 0.5;
    let Ok(mut c) = CONTEXT.lock() else {
        return;
    };
    if c.gpu.is_none()
        && let Some(a) = adapter
    {
        c.gpu = Some(Gpu {
            name: a.name.clone(),
            vendor: a.vendor,
            device: a.device,
            kind: format!("{:?}", a.device_type),
            driver: a.driver.clone(),
            driver_info: a.driver_info.clone(),
            backend: format!("{:?}", a.backend),
        });
    }
    c.language = crate::i18n::current().code();
    match (state.get(), sim) {
        (AppState::Playing, Some(sim)) => {
            let s = &sim.0;
            c.screen = "playing";
            c.start = Some(format!("{:?}", s.start));
            c.map_size = s.world.width;
            c.year = s.year();
            c.tick = s.tick;
            c.speed = speed.multiplier;
        }
        _ => {
            c.screen = "menu";
            c.start = None;
        }
    }
}

/// A log layer that keeps the last warnings and errors for the next crash report.
pub fn log_layer(_app: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(RecentLayer))
}

struct RecentLayer;

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for RecentLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let level = *event.metadata().level();
        if level > Level::WARN {
            return;
        }
        let mut msg = MessageVisitor(String::new());
        event.record(&mut msg);
        let line = format!(
            "{} {} {}: {}",
            iso_time(now_secs()),
            level,
            event.metadata().target(),
            msg.0
        );
        if let Ok(mut recent) = RECENT.lock() {
            if recent.len() >= RECENT_LINES {
                recent.pop_front();
            }
            recent.push_back(line);
        }
    }
}

struct MessageVisitor(String);

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            let _ = write!(self.0, "{value:?}");
        } else {
            let _ = write!(self.0, " {}={value:?}", field.name());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsn_parses() {
        let d = Dsn::parse("https://abc123@o42.ingest.de.sentry.io/4506").unwrap();
        assert_eq!(
            d.endpoint,
            "https://o42.ingest.de.sentry.io/api/4506/envelope/"
        );
        assert_eq!(d.key, "abc123");
        // Self-hosted under a path, with an old-style secret.
        let d = Dsn::parse("https://k:secret@errors.example.org/glitchtip/7").unwrap();
        assert_eq!(
            d.endpoint,
            "https://errors.example.org/glitchtip/api/7/envelope/"
        );
        assert_eq!(d.key, "k");
        assert!(Dsn::parse("not a dsn").is_none());
        assert!(Dsn::parse("https://host/1").is_none());
        assert!(Dsn::parse("ftp://k@host/1").is_none());
    }

    fn sample() -> Report {
        Report {
            id: "0123456789abcdef0123456789abcdef".into(),
            time: 1_797_163_119,
            message: "index out of bounds\nsecond line".into(),
            location: "crates/game/src/view.rs:10:5".into(),
            thread: "main".into(),
            backtrace: "   0: std::backtrace::Backtrace::force_capture\n             at /rustc/abc/library/std/src/backtrace.rs:331:13\n   1: sea_keeper::telemetry::crash::install::{{closure}}\n   2: sea_keeper::view::draw\n             at /home/someone/sea-keeper/crates/game/src/view.rs:10:5\n   3: main\n".into(),
            context: CrashContext {
                gpu: Some(Gpu {
                    name: "Test GPU".into(),
                    kind: "DiscreteGpu".into(),
                    backend: "Vulkan".into(),
                    driver: "test".into(),
                    ..default()
                }),
                screen: "playing",
                start: Some("Vents".into()),
                map_size: 96,
                year: 3,
                tick: 400,
                speed: 3.0,
                language: "en",
            },
            recent: vec!["WARN wgpu: something".into()],
        }
    }

    #[test]
    fn report_round_trips_through_text() {
        let r = sample();
        let back = Report::from_text(&r.to_text()).unwrap();
        assert_eq!(back.id, r.id);
        assert_eq!(back.time, r.time);
        assert_eq!(back.message, r.message);
        assert_eq!(back.location, r.location);
        assert_eq!(back.context.start.as_deref(), Some("Vents"));
        assert_eq!(back.context.year, 3);
        assert_eq!(back.context.gpu.unwrap().name, "Test GPU");
        assert_eq!(back.recent, r.recent);
        assert!(back.backtrace.contains("sea_keeper::view::draw"));
    }

    #[test]
    fn event_has_frames_without_home_folders() {
        let ev = sample().to_event();
        let frames = ev["exception"]["values"][0]["stacktrace"]["frames"]
            .as_array()
            .unwrap();
        // Oldest first, hook frames dropped.
        assert_eq!(frames[0]["function"], "main");
        let draw = &frames[1];
        assert_eq!(draw["function"], "sea_keeper::view::draw");
        assert_eq!(draw["filename"], "src/view.rs");
        assert_eq!(draw["lineno"], 10);
        assert_eq!(draw["in_app"], true);
        assert_eq!(frames.len(), 2);
        assert!(!ev.to_string().contains("someone"));
        assert_eq!(ev["contexts"]["gpu"]["name"], "Test GPU");
        assert_eq!(ev["level"], "fatal");
    }

    #[test]
    fn iso_parses_back() {
        for t in [0, 951_782_400, 1_797_163_119] {
            assert_eq!(parse_iso(&iso_time(t)), Some(t));
        }
    }

    #[test]
    fn index_tracks_sent() {
        let dir = std::env::temp_dir().join(format!("sk-crash-{}", fastrand::u64(..)));
        let r = sample();
        r.write(&dir).unwrap();
        let files = report_files(&dir);
        assert_eq!(files, vec![r.file_name()]);
        mark_sent(&dir, &r.file_name());
        assert_eq!(Index::load(&dir).sent, vec![r.file_name()]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
