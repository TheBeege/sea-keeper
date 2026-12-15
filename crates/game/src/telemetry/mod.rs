//! Crash reports and opt-in play statistics.
//!
//! Three parts, all of them optional for the player:
//!
//! * **Crash log** ([`crash`]): any panic writes a plain-text report to the `crashes` folder
//!   next to the saves. This always happens and never leaves the computer on its own; the
//!   player can attach the file to a bug report.
//! * **Crash reports**: if the player said yes, the same report is also sent to a crash
//!   service that speaks Sentry's protocol (Sentry, GlitchTip or Bugsink).
//! * **Play statistics** ([`analytics`]): if the player said yes, a handful of anonymous
//!   events (which start, when each tier arrives, which powers get used, where a game was
//!   left) go to PostHog or Aptabase, to answer balance questions.
//!
//! Nothing is sent unless the build has a service configured **and** the player opted in.
//! Builds get their service keys from the environment at compile time (`SEA_KEEPER_CRASH_DSN`,
//! `SEA_KEEPER_ANALYTICS_KEY`, `SEA_KEEPER_ANALYTICS_HOST`), so the source has none; the same
//! names set at run time override them, for testing. With neither, the game never asks and
//! never sends anything. `SEA_KEEPER_CRASH_TEST=<seconds>` crashes on purpose after that long,
//! to check that reports arrive.

pub mod analytics;
mod consent;
pub mod crash;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

pub(crate) use consent::open_folder;
pub use consent::privacy_page;

/// What the player chose. Saved in `settings.ron`.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Privacy {
    /// Send crash reports to the crash service.
    pub crash_reports: bool,
    /// Send anonymous play statistics.
    pub analytics: bool,
    /// The player has answered the crash question (asked once, the first time a build with a
    /// crash service runs).
    pub crash_asked: bool,
    /// The same for play statistics.
    pub analytics_asked: bool,
}

/// Where reports and statistics go, if anywhere.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Backends {
    pub crash: Option<crash::Dsn>,
    pub analytics: Option<analytics::Sink>,
}

impl Backends {
    /// Read from the run-time environment first, then from what the build baked in.
    pub fn from_env() -> Backends {
        let pick = |name: &str, built: Option<&'static str>| {
            crate::appenv::var(name)
                .ok()
                .or(built.map(str::to_string))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let dsn = pick("CRASH_DSN", option_env!("SEA_KEEPER_CRASH_DSN"));
        let key = pick("ANALYTICS_KEY", option_env!("SEA_KEEPER_ANALYTICS_KEY"));
        let host = pick("ANALYTICS_HOST", option_env!("SEA_KEEPER_ANALYTICS_HOST"));
        Backends {
            crash: dsn.and_then(|d| {
                let parsed = crash::Dsn::parse(&d);
                if parsed.is_none() {
                    eprintln!("Ignoring a crash service address that isn't a valid DSN.");
                }
                parsed
            }),
            analytics: key.and_then(|k| {
                let parsed = analytics::Sink::from_key(&k, host.as_deref());
                if parsed.is_none() {
                    eprintln!("Ignoring an analytics key of a kind the game doesn't know.");
                }
                parsed
            }),
        }
    }

    /// Questions still to put to the player.
    pub fn unasked(&self, p: &Privacy) -> (bool, bool) {
        (
            self.crash.is_some() && !p.crash_asked,
            self.analytics.is_some() && !p.analytics_asked,
        )
    }
}

/// The configured services, as a resource.
#[derive(Resource, Clone, Debug, Default)]
pub struct Telemetry(pub Backends);

pub struct TelemetryPlugin;

impl Plugin for TelemetryPlugin {
    fn build(&self, app: &mut App) {
        let backends = crash::backends().clone();
        app.insert_resource(Telemetry(backends))
            .add_plugins((consent::ConsentPlugin, analytics::AnalyticsPlugin))
            .add_systems(Startup, crash::startup)
            .add_systems(Update, (crash::sync_consent, crash::update_context));
        // `SEA_KEEPER_CRASH_TEST=<seconds>` crashes on purpose, to check a crash service.
        if let Some(secs) = crate::appenv::var("CRASH_TEST")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
        {
            app.add_systems(Update, move |time: Res<Time<Real>>| {
                if time.elapsed_secs() > secs {
                    panic!("crash test: SEA_KEEPER_CRASH_TEST asked for this crash");
                }
            });
        }
    }
}

/// Facts about this copy of the game and the computer it runs on. Nothing personal: no user
/// or computer names, no paths, no hardware serials.
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn os_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    }
}

/// One shared HTTP client: rustls with ring, a short timeout, the system proxy if set.
pub fn agent(timeout: Duration) -> ureq::Agent {
    // ring builds everywhere without CMake or NASM. rustls now prefers aws-lc-rs for its
    // post-quantum key exchange, which a crash report doesn't need.
    #[allow(deprecated)]
    let crypto = Arc::new(rustls::crypto::ring::default_provider());
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(true)
        .user_agent(format!("sea-keeper/{}", app_version()))
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::Rustls)
                .unversioned_rustls_crypto_provider(crypto)
                .build(),
        )
        .build()
        .into()
}

/// Seconds since 1970 as `2026-12-13T11:58:39Z`.
pub fn iso_time(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Seconds since 1970 as `20261213-115839`, for file names.
pub fn file_time(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// UTC calendar date and time from Unix seconds (Howard Hinnant's days-from-civil, inverted).
fn civil(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (
        y,
        m,
        d,
        (rem / 3600) as u32,
        (rem % 3600 / 60) as u32,
        (rem % 60) as u32,
    )
}

/// A random hex id of `bytes` bytes.
pub fn random_hex(bytes: usize) -> String {
    (0..bytes)
        .map(|_| format!("{:02x}", fastrand::u8(..)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_format() {
        assert_eq!(iso_time(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_time(1_797_163_119), "2026-12-13T11:58:39Z");
        assert_eq!(iso_time(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(file_time(1_797_163_119), "20261213-115839");
    }

    #[test]
    fn nothing_configured_asks_nothing() {
        let b = Backends::default();
        assert_eq!(b.unasked(&Privacy::default()), (false, false));
    }

    #[test]
    fn only_configured_services_are_asked_about() {
        let b = Backends {
            crash: crash::Dsn::parse("https://abc@o1.ingest.sentry.io/42"),
            analytics: None,
        };
        assert_eq!(b.unasked(&Privacy::default()), (true, false));
        let answered = Privacy {
            crash_asked: true,
            ..default()
        };
        assert_eq!(b.unasked(&answered), (false, false));
    }
}
