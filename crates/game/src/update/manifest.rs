//! What a release offers: the update manifest (`latest.json`) that the release workflow
//! publishes with every release (see `tools/release_manifest.py`), version numbers, and which
//! download fits this copy of the game.
//!
//! Files are picked by a fixed key such as `windows-x64-msi`, never by file name, so a rename
//! (like poseidon to sea-keeper in 0.3.0) doesn't break updates.

use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

/// The releases page. Downloads come from `<RELEASES>/download/v<version>/<file>`.
pub const RELEASES: &str = "https://github.com/TheBeege/sea-keeper/releases";

/// The newest release's manifest. GitHub redirects `latest/download` to the newest
/// published (non-draft, non-prerelease) release, so this needs no API call or token.
pub const MANIFEST_URL: &str =
    "https://github.com/TheBeege/sea-keeper/releases/latest/download/latest.json";

/// Manifest format this game understands. A newer format is ignored, not misread.
pub const SCHEMA: u32 = 1;

/// The version of this copy of the game.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// A version number such as 0.3.0 or 1.0.0-beta.2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// The part after `-`, if any. A pre-release sorts before its release.
    pub pre: Option<String>,
}

impl Version {
    /// Parse `0.3.0`, `v0.3.0` or `1.0.0-beta.2`. Build metadata (`+...`) is ignored.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        let s = s.split('+').next()?;
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_string())),
            Some(_) => return None,
            None => (s, None),
        };
        let mut parts = core.split('.');
        let mut num = || -> Option<u64> {
            let p = parts.next()?;
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            p.parse().ok()
        };
        let v = Version {
            major: num()?,
            minor: num()?,
            patch: num()?,
            pre,
        };
        if parts.next().is_some() {
            return None;
        }
        Some(v)
    }

    pub fn current() -> Version {
        Version::parse(CURRENT).expect("CARGO_PKG_VERSION is a version")
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(p) = &self.pre {
            write!(f, "-{p}")?;
        }
        Ok(())
    }
}

/// One downloadable file of a release.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub size: u64,
    /// Lower-case hex SHA-256 of the whole file.
    pub sha256: String,
}

/// `latest.json`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    pub schema: u32,
    pub version: String,
    /// Keyed by platform and package, such as `windows-x64-msi` (see [`file_key`]).
    pub files: BTreeMap<String, FileEntry>,
}

/// Largest download we accept (the biggest package today is well under 200 MB).
const MAX_FILE: u64 = 2 << 30;

impl Manifest {
    /// Parse and check a manifest. Anything odd is refused rather than half-used.
    pub fn parse(json: &str) -> Result<Manifest, String> {
        let m: Manifest = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if m.schema != SCHEMA {
            return Err(format!("unknown manifest schema {}", m.schema));
        }
        if Version::parse(&m.version).is_none() {
            return Err(format!("bad version {:?}", m.version));
        }
        for (key, f) in &m.files {
            let plain = !f.name.is_empty()
                && !f.name.starts_with('.')
                && f.name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c));
            if !plain {
                return Err(format!("bad file name for {key}: {:?}", f.name));
            }
            let hex = f.sha256.len() == 64
                && f.sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if !hex {
                return Err(format!("bad checksum for {key}"));
            }
            if f.size == 0 || f.size > MAX_FILE {
                return Err(format!("bad size for {key}"));
            }
        }
        Ok(m)
    }

    pub fn version(&self) -> Version {
        Version::parse(&self.version).expect("checked in parse")
    }
}

/// How this copy of the game was installed, from the `install-kind` file the packaging
/// steps write into the assets folder. It decides what an update downloads and how it
/// installs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallKind {
    /// Windows installer: run the new MSI, which replaces the old install in place.
    Msi,
    /// macOS app from the disk image: swap the app bundle.
    Dmg,
    /// Linux packages: install with the system package tool (asks for a password).
    Deb,
    Rpm,
    /// A zip or tar.gz unpacked anywhere: swap the files in that folder.
    Archive,
    /// A store installed it (Steam). The store updates it; never check.
    Store,
    /// Built from source or unknown: say when there is a new version, link the page.
    Unknown,
}

impl InstallKind {
    pub fn from_marker(s: &str) -> InstallKind {
        match s.trim() {
            "msi" => InstallKind::Msi,
            "dmg" => InstallKind::Dmg,
            "deb" => InstallKind::Deb,
            "rpm" => InstallKind::Rpm,
            "archive" => InstallKind::Archive,
            "steam" | "store" => InstallKind::Store,
            _ => InstallKind::Unknown,
        }
    }
}

/// The manifest key of the download that updates `kind` on this OS and CPU, if the game can
/// install it itself. `os` and `arch` are `std::env::consts` values.
pub fn file_key(kind: InstallKind, os: &str, arch: &str) -> Option<&'static str> {
    Some(match (kind, os, arch) {
        (InstallKind::Msi, "windows", "x86_64") => "windows-x64-msi",
        (InstallKind::Archive, "windows", "x86_64") => "windows-x64-zip",
        (InstallKind::Dmg, "macos", _) => "macos-dmg",
        (InstallKind::Archive, "macos", "aarch64") => "macos-arm64-tar",
        (InstallKind::Archive, "macos", "x86_64") => "macos-x64-tar",
        (InstallKind::Deb, "linux", "x86_64") => "linux-x64-deb",
        (InstallKind::Rpm, "linux", "x86_64") => "linux-x64-rpm",
        (InstallKind::Archive, "linux", "x86_64") => "linux-x64-tar",
        _ => return None,
    })
}

/// The release page for a version, for "What's new" and manual downloads.
pub fn release_page(v: &Version) -> String {
    format!("{RELEASES}/tag/v{v}")
}

/// Where a release file downloads from. For a test manifest (`SEA_KEEPER_UPDATE_URL`) the
/// files sit next to it.
pub fn download_url(manifest_url: &str, v: &Version, name: &str) -> String {
    if manifest_url == MANIFEST_URL {
        format!("{RELEASES}/download/v{v}/{name}")
    } else {
        let dir = manifest_url
            .rsplit_once('/')
            .map(|(d, _)| d)
            .unwrap_or(manifest_url);
        format!("{dir}/{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn versions() {
        assert!(v("0.3.0") > v("0.2.0"));
        assert!(v("v0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("1.0.0-beta.2"));
        assert!(v("1.0.0-beta.2") > v("1.0.0-beta.1"));
        assert_eq!(v("0.3.0+build5"), v("0.3.0"));
        assert_eq!(v("1.2.3-rc.1").to_string(), "1.2.3-rc.1");
        for bad in [
            "", "1", "1.2", "1.2.3.4", "1.x.3", "1.2.3-", "-1.2.3", "1..3",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
        Version::current();
    }

    const GOOD: &str = r#"{
        "schema": 1,
        "version": "0.4.0",
        "files": {
            "windows-x64-msi": {"name": "sea-keeper-0.4.0-windows-x64.msi", "size": 1234,
              "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"},
            "linux-x64-deb": {"name": "sea-keeper_0.4.0-1_amd64.deb", "size": 99,
              "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}
        },
        "extra": "ignored"
    }"#;

    #[test]
    fn manifest_parses_and_checks() {
        let m = Manifest::parse(GOOD).unwrap();
        assert_eq!(m.version(), v("0.4.0"));
        assert_eq!(m.files["linux-x64-deb"].size, 99);
        let bad = [
            GOOD.replace("\"schema\": 1", "\"schema\": 2"),
            GOOD.replace("\"0.4.0\"", "\"four\""),
            GOOD.replace("sea-keeper_0.4.0-1_amd64.deb", "../../evil"),
            GOOD.replace("sea-keeper_0.4.0-1_amd64.deb", "a/b.deb"),
            GOOD.replace("sea-keeper_0.4.0-1_amd64.deb", ".hidden"),
            GOOD.replacen("0123456789abcdef", "0123456789ABCDEF", 1),
            GOOD.replacen("0123456789abcdef", "0123", 1),
            GOOD.replace("\"size\": 99", "\"size\": 0"),
            "not json".to_string(),
        ];
        for b in bad {
            assert!(Manifest::parse(&b).is_err(), "{b}");
        }
    }

    #[test]
    fn picks_the_right_file() {
        use InstallKind::*;
        assert_eq!(file_key(Msi, "windows", "x86_64"), Some("windows-x64-msi"));
        assert_eq!(
            file_key(Archive, "macos", "aarch64"),
            Some("macos-arm64-tar")
        );
        assert_eq!(file_key(Dmg, "macos", "aarch64"), Some("macos-dmg"));
        assert_eq!(file_key(Rpm, "linux", "x86_64"), Some("linux-x64-rpm"));
        assert_eq!(file_key(Deb, "linux", "aarch64"), None);
        assert_eq!(file_key(Unknown, "linux", "x86_64"), None);
        assert_eq!(file_key(Store, "windows", "x86_64"), None);
        assert_eq!(InstallKind::from_marker("msi\n"), Msi);
        assert_eq!(InstallKind::from_marker("steam"), Store);
        assert_eq!(InstallKind::from_marker("?"), Unknown);
    }

    #[test]
    fn download_urls() {
        let ver = v("0.4.0");
        assert_eq!(
            download_url(MANIFEST_URL, &ver, "a.msi"),
            "https://github.com/TheBeege/sea-keeper/releases/download/v0.4.0/a.msi"
        );
        assert_eq!(
            download_url("http://127.0.0.1:8000/x/latest.json", &ver, "a.msi"),
            "http://127.0.0.1:8000/x/a.msi"
        );
        assert_eq!(
            release_page(&ver),
            "https://github.com/TheBeege/sea-keeper/releases/tag/v0.4.0"
        );
    }
}
