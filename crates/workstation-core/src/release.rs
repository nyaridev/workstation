//! Release: finds a newer version on GitHub, checks it's one the owner made, and downloads and installs it. Each GitHub
//! release holds `release.json` (its version and each installer's SHA-512) and `release.json.sig`, the owner's Ed25519
//! signature of it (`scripts/sign-release.mjs`). GitHub alone isn't trusted: without the key nobody can pass off a
//! changed installer, or an old one under a new number. These are the app's only network calls besides git's own.

// ── Imports ───────────────────────────────
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use std::{env, fs};

use rune_update::crypto::{DigestProvider, Ed25519Verifier, ShaDigestProvider, SignatureVerifier, VerificationKey};
use rune_update::model::Checksum;
use rune_update::transport::{HttpRequest, HttpResponse, Transport, UreqTransport};
use serde::Deserialize;

// ── Constants ─────────────────────────────
/// The owner's public key. The private half is the release workflow's secret and a file the owner keeps. A build for
/// trying the updater names a key of its own; a released one never does.
const OWNER_KEY: &str = match option_env!("WORKSTATION_TEST_KEY") {
    Some(key) => key,
    None => "5cf57a56c43bc0f6f8f61eecb6cac848179dfc89477f659397bce0597db9be98",
};
const RELEASES: &str = match option_env!("WORKSTATION_TEST_RELEASES") {
    Some(releases) => releases,
    None => "https://github.com/nyaridev/workstation/releases",
};
/// How long an answer may take, and a whole installer.
const ANSWER: Duration = Duration::from_secs(30);
const DOWNLOAD: Duration = Duration::from_secs(30 * 60);
/// `release.json` is a few hundred bytes.
const LARGEST_LIST: u64 = 256 * 1024;

// ── Types ─────────────────────────────────
/// A release whose signature is the owner's.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Release {
    pub version: String,
    /// Each installer's SHA-512, in hex, by file name.
    files: HashMap<String, String>,
}

// ── Private helpers ───────────────────────
/// A version's three numbers; `None` for anything else, a pre-release included.
fn numbers(version: &str) -> Option<[u64; 3]> {
    let parts: Vec<u64> = version.split('.').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn key(hex: &str) -> Result<VerificationKey, String> {
    let byte = |i: usize| hex.get(i * 2..i * 2 + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok());
    let bytes: Option<Vec<u8>> = (0..32).map(byte).collect();
    bytes.map(VerificationKey::new).ok_or_else(|| "the owner's key can't be read".into())
}

/// The release that `body`, the text of `release.json`, describes, once `signature` proves it's by the owner of `key`.
fn open(body: &[u8], signature: &str, owner: &str) -> Result<Release, String> {
    let signed = Ed25519Verifier.verify(&[key(owner)?], body, signature.trim());
    signed.map_err(|_| "its signature isn't the owner's")?;
    let release: Release = serde_json::from_slice(body).map_err(|_| "its list of files can't be read")?;
    numbers(&release.version).ok_or("its version can't be read")?;
    Ok(release)
}

/// Asks for `url` and nothing more: no cookies, no ids. `None` when it isn't there.
fn find(url: &str, timeout: Duration) -> Result<Option<HttpResponse>, String> {
    let headers = vec![("User-Agent".to_string(), "Workstation".to_string())];
    let request = HttpRequest { url: url.into(), headers, timeout: Some(timeout) };
    let answer = UreqTransport::new().get(&request).map_err(|e| e.to_string())?;
    match answer.status {
        200 => Ok(Some(answer)),
        404 => Ok(None),
        status => Err(format!("GitHub answered {status}")),
    }
}

fn get(url: &str, timeout: Duration) -> Result<HttpResponse, String> {
    find(url, timeout)?.ok_or_else(|| "GitHub answered 404".into())
}

fn read(answer: HttpResponse) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    answer.body.take(LARGEST_LIST).read_to_end(&mut body).map_err(|e| e.to_string())?;
    Ok(body)
}

/// Copies `from` into the file `to`, reporting the share done, and gives the SHA-512 of what was written.
fn save(from: &mut dyn Read, to: &Path, size: Option<u64>, mut report: impl FnMut(f32)) -> Result<Checksum, String> {
    let mut file = fs::File::create(to).map_err(|e| e.to_string())?;
    let mut hash = ShaDigestProvider.sha512().map_err(|e| e.to_string())?;
    let (mut buffer, mut done) = (vec![0; 128 * 1024], 0);
    loop {
        let n = from.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        if let Some(size) = size.filter(|size| *size > 0) {
            report((done as f32 / size as f32).min(1.0));
        }
    }
    file.sync_all().map_err(|e| e.to_string())?;
    hash.finalize().map_err(|e| e.to_string())
}

/// The running AppImage's own file; `None` for any other way it was installed.
fn app_image() -> Option<PathBuf> {
    env::var_os("APPIMAGE").map(PathBuf::from).filter(|_| cfg!(target_os = "linux"))
}

// ── Public API ────────────────────────────
/// The page to download the newest version from by hand.
pub fn page() -> String {
    format!("{RELEASES}/latest")
}

/// Whether the user has to replace the app: macOS takes only apps signed with an Apple certificate, which this one
/// doesn't have, and a Linux package belongs to its package manager.
pub fn by_hand() -> bool {
    !cfg!(windows) && app_image().is_none()
}

impl Release {
    fn is_newer_than(&self, current: &str) -> bool {
        numbers(&self.version) > numbers(current)
    }

    /// The installer for this system.
    fn file(&self) -> Option<(&str, &str)> {
        let ending = if cfg!(windows) { "-setup.exe" } else { ".AppImage" };
        let file = self.files.iter().find(|(name, _)| name.ends_with(ending) && name.contains(&self.version))?;
        Some((file.0, file.1))
    }
}

/// Looks for a release newer than `current`. A latest release without a `release.json` is older than this way of updating
/// (1.0.1 and before), so there's nothing newer.
pub fn check(current: &str) -> Result<Option<Release>, String> {
    let list = format!("{RELEASES}/latest/download/release.json");
    let latest = || {
        let Some(answer) = find(&list, ANSWER)? else { return Ok(None) };
        let body = read(answer)?;
        let signature = read(get(&format!("{list}.sig"), ANSWER)?)?;
        open(&body, &String::from_utf8_lossy(&signature), OWNER_KEY).map(Some)
    };
    let release = latest().map_err(|e: String| format!("Couldn't check for updates: {e}"))?;
    Ok(release.filter(|release| release.is_newer_than(current)))
}

/// Downloads the release's installer into `folder`, reporting the share done. A file that isn't the one that was signed
/// is refused.
pub fn download(release: &Release, folder: &Path, report: impl FnMut(f32)) -> Result<PathBuf, String> {
    let run = || {
        let (name, hash) = release.file().ok_or("it has no installer for this system")?;
        let expected = Checksum::from_hex_sha512(hash).map_err(|e| e.to_string())?;
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let mut answer = get(&format!("{RELEASES}/download/v{}/{name}", release.version), DOWNLOAD)?;
        let size = answer.header("content-length").and_then(|size| size.parse().ok());
        // Under its own name only once it's known to be the right one.
        let (part, whole) = (folder.join("download.part"), folder.join(name));
        if save(&mut answer.body, &part, size, report)? != expected {
            let _ = fs::remove_file(&part);
            return Err("the download isn't the installer that was signed".to_string());
        }
        fs::rename(&part, &whole).map_err(|e| e.to_string())?;
        Ok(whole)
    };
    run().map_err(|e| format!("Couldn't update: {e}"))
}

/// Starts putting the downloaded version in place of this one. The caller quits right after: the installer waits for
/// that, then opens the new version.
pub fn install(file: &Path) -> Result<(), String> {
    let run = || -> std::io::Result<()> {
        let Some(app) = app_image() else {
            return Command::new(file).args(["/S", "/UPDATE"]).spawn().map(drop);
        };
        // Beside the old one first: a rename in the same folder swaps them in one step.
        let fresh = app.with_extension("new");
        fs::copy(file, &fresh)?;
        fs::set_permissions(&fresh, fs::metadata(&app)?.permissions())?;
        fs::rename(&fresh, &app)
    };
    run().map_err(|e| format!("Couldn't update: {e}"))
}

/// Removes what an earlier update downloaded.
pub fn clean(folder: &Path) {
    // Only files this module makes; one still in use goes at the next start.
    for file in fs::read_dir(folder).into_iter().flatten().flatten() {
        let _ = fs::remove_file(file.path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    // A made-up owner's key and signature: seven repeated 32 times as the seed.
    const KEY: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
    const SIGNATURE: &str = "UMI7i79AXI+JMHfN91Q2nw9+DGFy4/WDpeP3S/ANY9xQlPjpBdks+YLkpYtFgoPqfNCG7DmA94UjJvv2VgvFAQ==";

    fn body() -> String {
        format!(r#"{{"version":"9.1.0","files":{{"Workstation-9.1.0-setup.exe":"{}"}}}}"#, "ab".repeat(64))
    }

    #[test]
    fn only_the_owners_signature_opens_a_release() {
        let release = open(body().as_bytes(), &format!("{SIGNATURE}\n"), KEY).unwrap();
        assert_eq!(release.version, "9.1.0");
        let changed = body().replace("9.1.0", "9.2.0");
        for (body, signature, key) in [
            (changed.as_str(), SIGNATURE, KEY),
            (&body(), "bm90IGEgc2lnbmF0dXJl", KEY),
            (&body(), "", KEY),
            (&body(), SIGNATURE, OWNER_KEY),
        ] {
            assert!(open(body.as_bytes(), signature, key).is_err());
        }
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        let release = |version: &str| Release { version: version.into(), files: HashMap::new() };
        for (version, newer) in [("2.0.1", true), ("2.1.0", true), ("10.0.0", true), ("2.0.0", false), ("1.9.9", false)]
        {
            assert_eq!(release(version).is_newer_than("2.0.0"), newer, "{version}");
        }
        assert_eq!(numbers("2.1"), None);
        assert_eq!(numbers("2.1.0-beta"), None);
    }

    #[test]
    fn a_saved_file_is_hashed_and_its_progress_told() {
        let temp = Temp::new();
        let (file, mut told) = (temp.0.join("saved"), Vec::new());
        let hash = save(&mut "abc".as_bytes(), &file, Some(6), |done| told.push(done)).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"abc");
        assert_eq!(told, [0.5]);
        let abc = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
                   2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";
        assert_eq!(hash, Checksum::from_hex_sha512(abc).unwrap());
    }

    #[test]
    fn cleaning_leaves_an_empty_folder() {
        let temp = Temp::new();
        temp.file("Workstation-9.1.0-setup.exe", "old");
        clean(&temp.0);
        assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
        clean(&temp.0.join("never made"));
    }
}
