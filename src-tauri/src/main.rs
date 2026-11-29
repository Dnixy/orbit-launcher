// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod background;
mod commands;
mod discord;
mod history;
mod error;
mod platform;
mod profiles;
mod roblox;
mod state;
mod updates;

use tauri::{AppHandle, Emitter, Manager};

fn main() {
    let app = tauri::Builder::default()
        // Must be the first plugin. On Windows a roblox-player:// click starts a
        // second copy of Orbit; this forwards its arguments to the running one.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            match roblox::deeplink::find_url(&argv) {
                Some(url) => handle_link(app, url),
                None => {
                    let _ = background::show_window(app);
                }
            }
        }))
        .setup(|app| {
            let state = state::AppState::load(app.handle())?;
            let settings = state.settings.lock().unwrap().clone();
            app.manage(state);
            app.manage(discord::spawn(app.handle().clone(), settings.discord_rpc, settings.discord_allow_join));
            roblox::activity::spawn_watcher(app.handle().clone());

            updates::check_in_background(app.handle());

            // Started by a roblox-player:// link (Windows passes it as an argument):
            // launch straight away without opening the window.
            let args: Vec<String> = std::env::args().collect();
            match roblox::deeplink::find_url(&args) {
                Some(url) => handle_link(app.handle(), url),
                None => background::show_window(app.handle())?,
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::latest_version,
            commands::launch_roblox,
            commands::get_settings,
            commands::save_settings,
            commands::get_fast_flags,
            commands::save_fast_flags,
            commands::list_mods,
            commands::set_mod_enabled,
            commands::open_mods_folder,
            commands::get_activity_history,
            commands::register_protocol_handler,
            commands::get_place_details,
            commands::install_roblox,
            commands::get_discord_status,
            commands::get_current_game,
            commands::get_game_stats,
            commands::get_server_info,
            commands::get_live_details,
            commands::get_sessions,
            commands::get_profiles,
            commands::save_profiles,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build Orbit");

    app.run(|handle, event| match event {
        // macOS delivers roblox-player:// links as an Apple Event, not an argument.
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Opened { urls } => {
            for url in urls {
                if roblox::deeplink::is_roblox_url(url.as_str()) {
                    handle_link(handle, url.to_string());
                }
            }
        }
        // Dock icon clicked while running in the background.
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => {
            let _ = background::show_window(handle);
        }
        // Closing the last window normally quits, except in background mode.
        tauri::RunEvent::ExitRequested { api, code, .. } => {
            if code.is_none() && background::in_background(handle) {
                api.prevent_exit();
            }
        }
        _ => {}
    });
}

/// Launch Roblox for a website link, off the main thread.
fn handle_link(app: &AppHandle, url: String) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(err) = commands::launch(&app, Some(&url)) {
            eprintln!("launch from link failed: {err}");
            let _ = app.emit("launch-error", err.to_string());
        }
    });
}
