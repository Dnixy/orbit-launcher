//! Everything that differs between Windows and macOS lives behind `Platform`.
//! Features (launching, FastFlags, mods, activity) only talk to this trait.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{error::Result, roblox::install::Report};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(windows, target_os = "macos")))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    #[allow(dead_code)]
    Windows,
    #[allow(dead_code)]
    Macos,
    #[allow(dead_code)]
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RobloxInstall {
    /// The version folder (Windows) or the Roblox.app bundle (macOS).
    pub path: PathBuf,
    pub executable: PathBuf,
    /// e.g. "version-abc123". Matches `clientVersionUpload` from Roblox's version API.
    pub version_hash: Option<String>,
    /// True when Orbit installed it (and can update it).
    pub managed: bool,
}

pub trait Platform: Send + Sync {
    fn os(&self) -> Os;

    /// Binary type for Roblox's version API: "WindowsPlayer" or "MacPlayer".
    fn binary_type(&self) -> &'static str;

    /// Orbit's own install in `managed_root` wins; otherwise Roblox's official one.
    fn find_install(&self, managed_root: &Path) -> Option<RobloxInstall>;

    /// Download `version` (a "version-…" hash) into `managed_root`.
    fn install(&self, client: &reqwest::blocking::Client, version: &str, managed_root: &Path, report: Report) -> Result<RobloxInstall>;

    /// Roblox's `content` folder, where mods are copied.
    fn content_dir(&self, install: &RobloxInstall) -> PathBuf;

    /// ClientAppSettings.json inside the install.
    fn fast_flags_file(&self, install: &RobloxInstall) -> PathBuf;

    fn logs_dir(&self) -> Option<PathBuf>;

    /// Start Roblox, optionally with a roblox-player:// link to join a game.
    fn launch(&self, install: &RobloxInstall, url: Option<&str>) -> Result<()>;

    /// Make Orbit the handler for roblox-player:// links.
    fn register_protocol_handler(&self, bundle_id: &str) -> Result<()>;

    /// Whether the Roblox player is running right now.
    fn is_roblox_running(&self) -> bool;

    /// Show a folder in Explorer / Finder.
    fn reveal(&self, path: &Path) -> Result<()>;
}

pub fn current() -> &'static dyn Platform {
    #[cfg(windows)]
    return &windows::Windows;
    #[cfg(target_os = "macos")]
    return &macos::MacOs;
    #[cfg(not(any(windows, target_os = "macos")))]
    return &unsupported::Unsupported;
}
