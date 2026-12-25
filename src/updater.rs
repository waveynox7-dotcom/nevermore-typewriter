use eframe::egui;
use serde::Deserialize;
use std::fs::{self, File};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/waveynox7-dotcom/nevermore-typewriter/releases/latest";
const APP_ASSET_NAME: &str = "nevermore-typewriter.exe";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub html_url: String,
    pub exe_download_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading,
    ReadyToRestart(PathBuf),
    Error(String),
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    body: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

pub struct UpdaterHandle {
    state: Arc<Mutex<UpdateStatus>>,
}

impl UpdaterHandle {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(UpdateStatus::Idle)),
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.state
            .lock()
            .map(|g| g.clone())
            .unwrap_or(UpdateStatus::Idle)
    }

    pub fn set_idle(&self) {
        if let Ok(mut g) = self.state.lock() {
            *g = UpdateStatus::Idle;
        }
    }

    /// Triggers an asynchronous check against GitHub Releases (`silent` suppresses error/up-to-date noise).
    pub fn check_for_updates(&self, ctx: egui::Context, silent: bool) {
        {
            let Ok(mut g) = self.state.lock() else {
                return;
            };
            if matches!(
                *g,
                UpdateStatus::Checking | UpdateStatus::Downloading | UpdateStatus::ReadyToRestart(_)
            ) {
                return;
            }
            *g = UpdateStatus::Checking;
        }
        ctx.request_repaint();

        let state = Arc::clone(&self.state);
        std::thread::spawn(move || {
            let next = match fetch_latest_release() {
                Ok(Some(info)) => UpdateStatus::Available(info),
                Ok(None) => {
                    if silent {
                        UpdateStatus::Idle
                    } else {
                        UpdateStatus::UpToDate
                    }
                }
                Err(err) => {
                    if silent {
                        UpdateStatus::Idle
                    } else {
                        UpdateStatus::Error(err)
                    }
                }
            };
            if let Ok(mut g) = state.lock() {
                *g = next;
            }
            ctx.request_repaint();
        });
    }

    /// Downloads the new binary in the background and stages it beside the running executable.
    pub fn download_update(&self, info: ReleaseInfo, ctx: egui::Context) {
        let Some(url) = info.exe_download_url.clone() else {
            if let Ok(mut g) = self.state.lock() {
                *g = UpdateStatus::Error("Release does not contain a portable app binary.".into());
            }
            ctx.request_repaint();
            return;
        };

        {
            let Ok(mut g) = self.state.lock() else {
                return;
            };
            *g = UpdateStatus::Downloading;
        }
        ctx.request_repaint();

        let state = Arc::clone(&self.state);
        std::thread::spawn(move || {
            let next = match download_staged_exe(&url) {
                Ok(path) => UpdateStatus::ReadyToRestart(path),
                Err(err) => UpdateStatus::Error(err),
            };
            if let Ok(mut g) = state.lock() {
                *g = next;
            }
            ctx.request_repaint();
        });
    }
}

/// Removes any `.exe.old` left behind by a previous in-place self-update.
pub fn cleanup_old_binary() {
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    let backup = backup_exe_path(&current);
    if backup.exists() {
        let _ = fs::remove_file(backup);
    }
}

/// Swaps the running executable with `staged_path` (Windows allows renaming a running `.exe`)
/// and launches the updated binary.
pub fn apply_update_and_relaunch(staged_path: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| format!("Locate current exe failed: {e}"))?;
    let backup = backup_exe_path(&current);

    if backup.exists() {
        fs::remove_file(&backup).map_err(|e| format!("Remove old backup failed: {e}"))?;
    }

    fs::rename(&current, &backup).map_err(|e| format!("Stage rename failed: {e}"))?;
    if let Err(err) = fs::rename(staged_path, &current) {
        let _ = fs::rename(&backup, &current);
        return Err(format!("Install new exe failed: {err}"));
    }

    Command::new(&current)
        .spawn()
        .map_err(|e| format!("Relaunch failed: {e}"))?;
    Ok(())
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Parses semver tags like `v0.2.0` or `0.2.1-rc1` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    match (parse_semver(candidate), parse_semver(current)) {
        (Some(next), Some(cur)) => next > cur,
        _ => false,
    }
}

fn backup_exe_path(current: &Path) -> PathBuf {
    let mut name = current
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(".old");
    current.with_file_name(name)
}

fn staged_exe_path(current: &Path) -> PathBuf {
    let mut name = current
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(".new");
    current.with_file_name(name)
}

fn curl_executable() -> PathBuf {
    let sys_root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let win_curl = sys_root.join("System32").join("curl.exe");
    if win_curl.is_file() {
        win_curl
    } else {
        PathBuf::from("curl.exe")
    }
}

fn fetch_latest_release() -> Result<Option<ReleaseInfo>, String> {
    let ua = format!("NevermoreTypewriter/{}", current_version());
    let output = Command::new(curl_executable())
        .args([
            "-fsSL",
            "--connect-timeout",
            "6",
            "--max-time",
            "15",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {ua}"),
            RELEASES_LATEST_URL,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Update check failed: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.lines().next().unwrap_or("Network error");
        return Err(format!("Update check failed: {msg}"));
    }

    let release: GithubRelease =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("Invalid release JSON: {e}"))?;

    if !is_newer_version(&release.tag_name, current_version()) {
        return Ok(None);
    }

    let exe_download_url = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(APP_ASSET_NAME))
        .map(|a| a.browser_download_url.clone());

    Ok(Some(ReleaseInfo {
        version: release.tag_name,
        notes: release.body,
        html_url: release.html_url,
        exe_download_url,
    }))
}

fn download_staged_exe(url: &str) -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|e| format!("Locate current exe failed: {e}"))?;
    let staged = staged_exe_path(&current);
    if staged.exists() {
        let _ = fs::remove_file(&staged);
    }

    let ua = format!("NevermoreTypewriter/{}", current_version());
    let output = Command::new(curl_executable())
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "180",
            "-H",
            &format!("User-Agent: {ua}"),
            "-o",
        ])
        .arg(&staged)
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Download failed: {e}"))?;

    if !output.status.success() {
        let _ = fs::remove_file(&staged);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.lines().next().unwrap_or("Download error");
        return Err(format!("Download failed: {msg}"));
    }

    // Validate Windows PE signature ("MZ") and reasonable size before swapping.
    let mut header = [0u8; 2];
    let len = {
        let mut f = File::open(&staged).map_err(|e| format!("Verify download failed: {e}"))?;
        let meta_len = f.metadata().map(|m| m.len()).unwrap_or(0);
        f.read_exact(&mut header)
            .map_err(|e| format!("Corrupt download: {e}"))?;
        meta_len
    };
    if &header != b"MZ" || len < 512 * 1024 {
        let _ = fs::remove_file(&staged);
        return Err("Downloaded file is not a valid Windows executable.".into());
    }

    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_tags_and_pre_releases() {
        assert_eq!(parse_semver("v0.2.0"), Some((0, 2, 0)));
        assert_eq!(parse_semver("0.2.1-beta"), Some((0, 2, 1)));
        assert!(is_newer_version("v0.2.1", "0.2.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.2.0", "0.2.0"));
        assert!(!is_newer_version("v0.1.9", "0.2.0"));
    }
}
