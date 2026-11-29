//! Functions the frontend can call with `invoke()`. Keep them thin; the work
//! lives in `platform` and `roblox`.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    background,
    discord::{DiscordHandle, DiscordStatus, Msg},
    error::{Error, Result},
    platform::{self, Os, RobloxInstall},
    roblox::{activity::ActivityEvent, fflags, games, install, mods, version},
    state::{AppState, Settings},
    updates,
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
pub async fn latest_version(app: AppHandle) -> Result<version::VersionInfo> {
    let state = app.state::<AppState>();
    if let Some(latest) = updates::cached(&state) {
        return Ok(latest);
    }
    let latest = version::latest(platform::current().binary_type()).await?;
    updates::store(&state, latest.clone());
    Ok(latest)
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
    let latest = match updates::cached(&state) {
        Some(latest) => latest,
        None => updates::check(app)?,
    };
    let report = |progress: install::Progress| {
        let _ = app.emit("install://progress", progress);
    };
    p.install(&client, &latest.client_version_upload, &state.roblox_dir(), &report)
}

/// Update Roblox if needed, write FastFlags, apply mods, then start it.
pub fn launch(app: &AppHandle, url: Option<&str>) -> Result<()> {
    let state = app.state::<AppState>();
    let p = platform::current();
    let settings = state.settings.lock().unwrap().clone();
    let mut install = p.find_install(&state.roblox_dir());

    // An update started when Orbit opened may still be running.
    if state.installing.load(Ordering::SeqCst) {
        progress(app, "updating");
        updates::wait_for_install(&state);
        install = p.find_install(&state.roblox_dir());
    }
    if install.is_none() {
        progress(app, "updating");
        install = Some(install_latest(app)?);
    } else if settings.auto_update {
        // Use the check from startup; never wait on the network here.
        match updates::cached(&state) {
            Some(latest) if updates::needs_update(install.as_ref(), &latest.client_version_upload) => {
                progress(app, "updating");
                install = Some(install_latest(app)?);
            }
            Some(_) => {}
            None => updates::check_in_background(app),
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

    background::watch_roblox(app);
    match settings.after_launch.as_str() {
        "quit" => app.exit(0),
        "background" => {
            // Let the "Roblox is starting" dialog show before the window closes.
            std::thread::sleep(std::time::Duration::from_millis(1500));
            background::enter(app)?;
        }
        // Started from a website link with no window: show it.
        _ if app.get_webview_window("main").is_none() => background::show_window(app)?,
        _ => {}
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

#[tauri::command]
pub fn get_current_game(state: State<'_, AppState>) -> Option<crate::state::CurrentGame> {
    state.current_game()
}

/// Live numbers for a game: players online, visits, votes, favourites.
#[tauri::command]
pub async fn get_game_stats(app: AppHandle, place_id: u64) -> Result<games::GameStats> {
    let place = games::cached(&app, vec![place_id]).await?.pop().ok_or(Error::Other("Unknown game".into()))?;
    games::stats(place.universe_id).await
}

/// Player count of the server you're in, if it's in the first pages of the
/// public server list (huge games have too many servers to search).
#[tauri::command]
pub async fn get_server_info(place_id: u64, job_id: String) -> Result<Option<games::ServerInfo>> {
    games::find_server(place_id, &job_id, 5).await
}

#[tauri::command]
pub fn get_live_details(state: State<'_, AppState>) -> crate::roblox::rpc::LiveDetails {
    state.live_details()
}
