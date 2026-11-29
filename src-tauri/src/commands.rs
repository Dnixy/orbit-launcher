//! Functions the frontend can call with `invoke()`. Keep them thin; the work
//! lives in `platform` and `roblox`.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    discord::{DiscordHandle, DiscordStatus, Msg},
    error::{Error, Result},
    platform::{self, Os, RobloxInstall},
    roblox::{activity::ActivityEvent, fflags, games, install, mods, version},
    state::{AppState, Settings},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    platform: Os,
    install: Option<RobloxInstall>,
    launcher_version: String,
}

#[tauri::command]
pub fn get_status(app: AppHandle) -> Status {
    let p = platform::current();
    let root = app.state::<AppState>().roblox_dir();
    Status { platform: p.os(), install: p.find_install(&root), launcher_version: app.package_info().version.to_string() }
}

#[tauri::command]
pub async fn latest_version() -> Result<version::VersionInfo> {
    version::latest(platform::current().binary_type()).await
}

/// Async so it runs off the main thread and progress events reach the UI live.
#[tauri::command]
pub async fn launch_roblox(app: AppHandle, url: Option<String>) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || launch(&app, url.as_deref())).await?
}

fn progress(app: &AppHandle, step: &str) {
    let _ = app.emit("launch://progress", step);
}

/// Install or update Roblox to the latest version.
#[tauri::command]
pub async fn install_roblox(app: AppHandle) -> Result<RobloxInstall> {
    tauri::async_runtime::spawn_blocking(move || install_latest(&app)).await?
}

/// Download the latest Roblox for this OS into Orbit's folder, reporting
/// progress as `install://progress` events.
pub fn install_latest(app: &AppHandle) -> Result<RobloxInstall> {
    let state = app.state::<AppState>();
    if state.installing.swap(true, Ordering::SeqCst) {
        return Err(Error::Other("Roblox is already being installed".into()));
    }
    // Clear the flag however this function exits.
    struct Reset<'a>(&'a std::sync::atomic::AtomicBool);
    impl Drop for Reset<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::SeqCst);
        }
    }
    let _reset = Reset(&state.installing);

    let p = platform::current();
    let client = install::client()?;
    let latest = version::latest_blocking(&client, p.binary_type())?;
    let report = |progress: install::Progress| {
        let _ = app.emit("install://progress", progress);
    };
    p.install(&client, &latest.client_version_upload, &state.roblox_dir(), &report)
}

/// Does this install need replacing with the latest version?
fn needs_update(install: Option<&RobloxInstall>, latest: &str) -> bool {
    match install {
        None => true,
        // Official installs we can't read the version of are left alone.
        Some(i) => i.version_hash.as_deref().is_some_and(|v| v != latest),
    }
}

/// Update Roblox if needed, write FastFlags, apply mods, then start it.
pub fn launch(app: &AppHandle, url: Option<&str>) -> Result<()> {
    let state = app.state::<AppState>();
    let p = platform::current();
    let settings = state.settings.lock().unwrap().clone();
    let mut install = p.find_install(&state.roblox_dir());

    if settings.auto_update || install.is_none() {
        let latest = install::client().and_then(|c| version::latest_blocking(&c, p.binary_type()));
        match latest {
            Ok(latest) if needs_update(install.as_ref(), &latest.client_version_upload) => {
                progress(app, "updating");
                install = Some(install_latest(app)?);
            }
            Ok(_) => {}
            // Offline: play what's installed rather than refusing to start.
            Err(err) if install.is_some() => eprintln!("update check failed, launching anyway: {err}"),
            Err(err) => return Err(err),
        }
    }
    let install = install.ok_or(Error::NotInstalled)?;

    progress(app, "flags");
    // Turning FastFlags off writes an empty file so old flags don't linger.
    let flags = if settings.fast_flags_enabled { fflags::read(&state.flags_path())? } else { fflags::Flags::new() };
    fflags::write(&p.fast_flags_file(&install), &flags)?;

    progress(app, "mods");
    if settings.mods_enabled {
        mods::apply(&state.mods_dir(), &settings.disabled_mods, &p.content_dir(&install))?;
    }

    progress(app, "starting");
    p.launch(&install, url)?;
    progress(app, "done");

    if settings.close_on_launch {
        app.exit(0);
    }
    Ok(())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, discord: State<'_, DiscordHandle>, settings: Settings) -> Result<()> {
    discord.send(Msg::Settings { enabled: settings.discord_rpc, allow_join: settings.discord_allow_join });
    state.save_settings(settings)
}

#[tauri::command]
pub fn get_fast_flags(state: State<'_, AppState>) -> Result<fflags::Flags> {
    fflags::read(&state.flags_path())
}

#[tauri::command]
pub fn save_fast_flags(state: State<'_, AppState>, flags: fflags::Flags) -> Result<()> {
    fflags::write(&state.flags_path(), &flags)
}

#[tauri::command]
pub fn list_mods(state: State<'_, AppState>) -> Result<Vec<mods::ModInfo>> {
    let disabled = state.settings.lock().unwrap().disabled_mods.clone();
    mods::list(&state.mods_dir(), &disabled)
}

#[tauri::command]
pub fn set_mod_enabled(state: State<'_, AppState>, name: String, enabled: bool) -> Result<()> {
    let mut settings = state.settings.lock().unwrap().clone();
    settings.disabled_mods.retain(|m| *m != name);
    if !enabled {
        settings.disabled_mods.push(name);
    }
    state.save_settings(settings)
}

#[tauri::command]
pub fn open_mods_folder(state: State<'_, AppState>) -> Result<()> {
    let dir = state.mods_dir();
    std::fs::create_dir_all(&dir)?;
    platform::current().reveal(&dir)
}

#[tauri::command]
pub fn get_activity_history(state: State<'_, AppState>) -> Vec<ActivityEvent> {
    state.activity.lock().unwrap().clone()
}

#[tauri::command]
pub fn register_protocol_handler(app: AppHandle) -> Result<()> {
    platform::current().register_protocol_handler(&app.config().identifier)
}

/// Names and icons for places, fetched once per session and cached.
#[tauri::command]
pub async fn get_place_details(app: AppHandle, place_ids: Vec<u64>) -> Result<Vec<games::PlaceDetails>> {
    games::cached(&app, place_ids).await
}

#[tauri::command]
pub fn get_discord_status(discord: State<'_, DiscordHandle>) -> DiscordStatus {
    discord.status()
}
