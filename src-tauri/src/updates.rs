//! Roblox update checks happen when Orbit opens, not when you press Launch,
//! so launching never waits on the network. An update found at startup is
//! installed right away in the background.

use std::{
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager};

use crate::{
    commands,
    error::Result,
    platform::{self, RobloxInstall},
    roblox::{install, version::{self, VersionInfo}},
    state::AppState,
};

/// How long a version check is trusted.
const FRESH: Duration = Duration::from_secs(30 * 60);

pub fn cached(state: &AppState) -> Option<VersionInfo> {
    state.latest.lock().unwrap().as_ref().filter(|(_, at)| at.elapsed() < FRESH).map(|(v, _)| v.clone())
}

pub fn store(state: &AppState, latest: VersionInfo) {
    *state.latest.lock().unwrap() = Some((latest, Instant::now()));
}

/// Ask Roblox for the latest version now (blocking) and remember it.
pub fn check(app: &AppHandle) -> Result<VersionInfo> {
    let latest = version::latest_blocking(&install::client()?, platform::current().binary_type())?;
    store(&app.state::<AppState>(), latest.clone());
    Ok(latest)
}

/// Does this install need replacing with `latest`?
pub fn needs_update(install: Option<&RobloxInstall>, latest: &str) -> bool {
    match install {
        None => true,
        // Official installs whose version can't be read are left alone.
        Some(i) => i.version_hash.as_deref().is_some_and(|v| v != latest),
    }
}

/// Check in the background; with auto-update on, install an update straight away.
pub fn check_in_background(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let Ok(latest) = check(&app) else { return };
        let state = app.state::<AppState>();
        let auto_update = state.settings.lock().unwrap().auto_update;
        let installed = platform::current().find_install(&state.roblox_dir());
        // Only update something that's installed; a first install is the user's call.
        if auto_update && installed.is_some() && needs_update(installed.as_ref(), &latest.client_version_upload) {
            if let Err(err) = commands::install_latest(&app) {
                eprintln!("background update failed: {err}");
            }
        }
    });
}

/// Block until a running install finishes.
pub fn wait_for_install(state: &AppState) {
    while state.installing.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn install(hash: Option<&str>) -> RobloxInstall {
        RobloxInstall { path: PathBuf::new(), executable: PathBuf::new(), version_hash: hash.map(String::from), managed: true }
    }

    #[test]
    fn update_rules() {
        assert!(needs_update(None, "version-b"));
        assert!(needs_update(Some(&install(Some("version-a"))), "version-b"));
        assert!(!needs_update(Some(&install(Some("version-b"))), "version-b"));
        assert!(!needs_update(Some(&install(None)), "version-b"), "unknown official installs are left alone");
    }
}
