use std::{
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use winreg::{enums::HKEY_CURRENT_USER, RegKey};

use super::{Os, Platform, RobloxInstall};
use crate::{
    error::Result,
    roblox::install::{windows_pkg, Report},
};

pub struct Windows;

const PLAYER_EXE: &str = "RobloxPlayerBeta.exe";

/// %LOCALAPPDATA%\Roblox
fn roblox_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("Roblox"))
}

/// Roblox keeps one folder per version; the newest one with the player wins.
fn newest_version(versions: &Path) -> Option<PathBuf> {
    let mut newest: Option<(SystemTime, PathBuf)> = None;
    for entry in std::fs::read_dir(versions).ok()?.flatten() {
        let dir = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        // Skip half-finished installs ("version-….partial").
        if !name.starts_with("version-") || name.contains('.') || !dir.join(PLAYER_EXE).is_file() {
            continue;
        }
        let modified = entry.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
        if newest.as_ref().map_or(true, |(t, _)| modified > *t) {
            newest = Some((modified, dir));
        }
    }
    newest.map(|(_, dir)| dir)
}

fn to_install(dir: PathBuf, managed: bool) -> RobloxInstall {
    RobloxInstall {
        executable: dir.join(PLAYER_EXE),
        version_hash: dir.file_name().map(|n| n.to_string_lossy().into_owned()),
        path: dir,
        managed,
    }
}

impl Platform for Windows {
    fn os(&self) -> Os {
        Os::Windows
    }

    fn binary_type(&self) -> &'static str {
        "WindowsPlayer"
    }

    fn find_install(&self, managed_root: &Path) -> Option<RobloxInstall> {
        newest_version(managed_root)
            .map(|dir| to_install(dir, true))
            .or_else(|| newest_version(&roblox_dir()?.join("Versions")).map(|dir| to_install(dir, false)))
    }

    fn install(&self, client: &reqwest::blocking::Client, version: &str, managed_root: &Path, report: Report) -> Result<RobloxInstall> {
        let dir = windows_pkg::install(client, version, managed_root, report)?;
        Ok(to_install(dir, true))
    }

    fn content_dir(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("content")
    }

    fn fast_flags_file(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("ClientSettings").join("ClientAppSettings.json")
    }

    fn logs_dir(&self) -> Option<PathBuf> {
        roblox_dir().map(|d| d.join("logs"))
    }

    fn launch(&self, install: &RobloxInstall, url: Option<&str>) -> Result<()> {
        let mut cmd = Command::new(&install.executable);
        match url {
            Some(url) => cmd.arg(url),
            None => cmd.arg("--app"),
        };
        cmd.current_dir(&install.path).spawn()?;
        Ok(())
    }

    fn register_protocol_handler(&self, _bundle_id: &str) -> Result<()> {
        // HKCU needs no admin rights. Roblox re-registers itself when it updates,
        // so call this again after an update (TODO: do that automatically).
        let exe = std::env::current_exe()?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        for scheme in ["roblox-player", "roblox"] {
            let (key, _) = hkcu.create_subkey(format!(r"Software\Classes\{scheme}"))?;
            key.set_value("", &format!("URL: {scheme} Protocol"))?;
            key.set_value("URL Protocol", &"")?;
            let (command, _) = key.create_subkey(r"shell\open\command")?;
            command.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;
        }
        Ok(())
    }

    fn is_roblox_running(&self) -> bool {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000; // no console flash
        Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {PLAYER_EXE}"), "/NH", "/FO", "CSV"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(PLAYER_EXE))
            .unwrap_or(false)
    }

    fn reveal(&self, path: &Path) -> Result<()> {
        Command::new("explorer").arg(path).spawn()?;
        Ok(())
    }
}
