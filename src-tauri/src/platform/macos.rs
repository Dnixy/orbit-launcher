use std::{
    path::{Path, PathBuf},
    process::Command,
};

use core_foundation::{
    base::TCFType,
    string::{CFString, CFStringRef},
};

use super::{Os, Platform, RobloxInstall};
use crate::{
    error::{Error, Result},
    roblox::install::{macos_app, Report},
};

pub struct MacOs;

#[link(name = "CoreServices", kind = "framework")]
extern "C" {
    // Deprecated by Apple but still the only way to pick a default URL handler
    // without user interaction.
    fn LSSetDefaultHandlerForURLScheme(scheme: CFStringRef, handler: CFStringRef) -> i32;
}

fn app_candidates() -> Vec<PathBuf> {
    let mut paths = vec![PathBuf::from("/Applications/Roblox.app")];
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join("Applications/Roblox.app"));
    }
    paths
}

fn to_install(app: PathBuf, version_hash: Option<String>, managed: bool) -> RobloxInstall {
    RobloxInstall { executable: app.join("Contents/MacOS/RobloxPlayer"), version_hash, path: app, managed }
}

impl Platform for MacOs {
    fn os(&self) -> Os {
        Os::Macos
    }

    fn binary_type(&self) -> &'static str {
        "MacPlayer"
    }

    fn find_install(&self, managed_root: &Path) -> Option<RobloxInstall> {
        let managed = managed_root.join(macos_app::APP_NAME);
        if managed.is_dir() {
            let version = std::fs::read_to_string(managed_root.join(macos_app::VERSION_FILE)).ok();
            return Some(to_install(managed, version.map(|v| v.trim().to_string()), true));
        }
        // TODO: read the official app's version so it can be compared too.
        let official = app_candidates().into_iter().find(|p| p.is_dir())?;
        Some(to_install(official, None, false))
    }

    fn install(&self, client: &reqwest::blocking::Client, version: &str, managed_root: &Path, report: Report) -> Result<RobloxInstall> {
        let app = macos_app::install(client, version, managed_root, report)?;
        Ok(to_install(app, Some(version.to_string()), true))
    }

    fn content_dir(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("Contents/Resources/content")
    }

    fn fast_flags_file(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("Contents/MacOS/ClientSettings/ClientAppSettings.json")
    }

    fn logs_dir(&self) -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join("Library/Logs/Roblox"))
    }

    fn launch(&self, install: &RobloxInstall, url: Option<&str>) -> Result<()> {
        // `open -a` sends the link straight to Roblox, even while Orbit is the
        // default handler for roblox-player://.
        let mut cmd = Command::new("open");
        cmd.arg("-a").arg(&install.path);
        if let Some(url) = url {
            cmd.arg(url);
        }
        cmd.spawn()?;
        Ok(())
    }

    fn register_protocol_handler(&self, bundle_id: &str) -> Result<()> {
        // Only works from the bundled .app, whose Info.plist declares these schemes.
        let handler = CFString::new(bundle_id);
        for scheme in ["roblox-player", "roblox"] {
            let scheme_ref = CFString::new(scheme);
            let status = unsafe {
                LSSetDefaultHandlerForURLScheme(scheme_ref.as_concrete_TypeRef(), handler.as_concrete_TypeRef())
            };
            if status != 0 {
                return Err(Error::Other(format!("macOS refused to set the {scheme}:// handler (error {status})")));
            }
        }
        Ok(())
    }

    fn is_roblox_running(&self) -> bool {
        Command::new("/usr/bin/pgrep").args(["-x", "RobloxPlayer"]).output().map(|o| o.status.success()).unwrap_or(false)
    }

    fn reveal(&self, path: &Path) -> Result<()> {
        Command::new("open").arg(path).spawn()?;
        Ok(())
    }
}
