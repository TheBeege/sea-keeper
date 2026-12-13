//! Fetching the manifest and downloading a release file, with its size and SHA-256 checked
//! before anything uses it. Runs on a background thread.
//!
//! HTTPS only (plain HTTP is allowed for a localhost test manifest), with the operating
//! system's certificate store, and the system proxy settings from `HTTPS_PROXY`.

use super::manifest::{FileEntry, Manifest};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

// The details reach the log through Debug.
#[allow(dead_code)]
#[derive(Debug)]
pub enum NetError {
    /// Couldn't reach the server, or it answered with an error.
    Network(String),
    /// The manifest or file was not what we expected.
    BadData(String),
    /// The download's checksum or size didn't match the manifest.
    Checksum,
    /// The player cancelled.
    Cancelled,
    /// Writing the download failed (disk full, no permission).
    Disk(String),
}

fn local_test_url(url: &str) -> bool {
    url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:")
}

fn agent(url: &str, timeout: Duration) -> Agent {
    Agent::config_builder()
        .https_only(!local_test_url(url))
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(timeout))
        .user_agent(format!("sea-keeper/{}", super::manifest::CURRENT))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent()
}

/// Fetch and check the manifest.
pub fn fetch_manifest(url: &str) -> Result<Manifest, NetError> {
    let mut resp = agent(url, Duration::from_secs(30))
        .get(url)
        .call()
        .map_err(|e| NetError::Network(e.to_string()))?;
    let body = resp
        .body_mut()
        .with_config()
        .limit(1 << 20)
        .read_to_string()
        .map_err(|e| NetError::Network(e.to_string()))?;
    Manifest::parse(&body).map_err(NetError::BadData)
}

/// Download `file` from `url` into `dir`, reporting bytes so far in `progress`. The file is
/// written as `<name>.part` and renamed to `<name>` only once its size and SHA-256 match.
pub fn download(
    url: &str,
    file: &FileEntry,
    dir: &Path,
    progress: &Arc<AtomicU64>,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf, NetError> {
    std::fs::create_dir_all(dir).map_err(|e| NetError::Disk(e.to_string()))?;
    let done = dir.join(&file.name);
    // Already downloaded on an earlier run? Use it if it still checks out.
    if done.is_file() && verify_file(&done, file).unwrap_or(false) {
        progress.store(file.size, Ordering::Relaxed);
        return Ok(done);
    }
    let part = dir.join(format!("{}.part", file.name));
    let result = download_to(url, file, &part, progress, cancel);
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result?;
    std::fs::rename(&part, &done).map_err(|e| NetError::Disk(e.to_string()))?;
    Ok(done)
}

fn download_to(
    url: &str,
    file: &FileEntry,
    part: &Path,
    progress: &Arc<AtomicU64>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), NetError> {
    // Generous: a 150 MB file on a slow line.
    let resp = agent(url, Duration::from_secs(60 * 60))
        .get(url)
        .call()
        .map_err(|e| NetError::Network(e.to_string()))?;
    let mut reader = resp
        .into_body()
        .into_with_config()
        .limit(file.size + 1)
        .reader();
    let mut out = std::fs::File::create(part).map_err(|e| NetError::Disk(e.to_string()))?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(NetError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| NetError::Network(e.to_string()))?;
        if n == 0 {
            break;
        }
        got += n as u64;
        if got > file.size {
            return Err(NetError::Checksum);
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n])
            .map_err(|e| NetError::Disk(e.to_string()))?;
        progress.store(got, Ordering::Relaxed);
    }
    out.sync_all().map_err(|e| NetError::Disk(e.to_string()))?;
    if got != file.size || hex(&hash.finalize()) != file.sha256 {
        return Err(NetError::Checksum);
    }
    Ok(())
}

/// Does the file on disk match the manifest entry?
pub fn verify_file(path: &Path, file: &FileEntry) -> std::io::Result<bool> {
    let mut f = std::fs::File::open(path)?;
    if f.metadata()?.len() != file.size {
        return Ok(false);
    }
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hex(&hash.finalize()) == file.sha256)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_checks_size_and_hash() {
        let dir = std::env::temp_dir().join(format!("sk-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("f.bin");
        std::fs::write(&p, b"hello").unwrap();
        let good = FileEntry {
            name: "f.bin".into(),
            size: 5,
            // sha256("hello")
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into(),
        };
        assert!(verify_file(&p, &good).unwrap());
        let wrong_size = FileEntry {
            size: 6,
            ..good.clone()
        };
        assert!(!verify_file(&p, &wrong_size).unwrap());
        let wrong_hash = FileEntry {
            sha256: "0".repeat(64),
            ..good
        };
        assert!(!verify_file(&p, &wrong_hash).unwrap());
        let _ = std::fs::remove_dir_all(dir);
    }
}
