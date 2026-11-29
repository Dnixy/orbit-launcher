//! Background mode: while Roblox runs, Orbit closes its window (freeing the
//! WebView's memory) and keeps only the Rust process alive for Discord
//! presence and game history. A tray icon brings the window back.

use std::{
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, WebviewWindowBuilder,
};

use crate::{
    discord::{DiscordHandle, Msg},
    error::Result,
    platform,
    state::AppState,
};

const TRAY: &str = "orbit-tray";

/// Close the window and keep running in the tray.
pub fn enter(app: &AppHandle) -> Result<()> {
    app.state::<AppState>().background.store(true, Ordering::SeqCst);
    add_tray(app)?;
    if let Some(window) = app.get_webview_window("main") {
        // destroy, not hide: a hidden window keeps its WebView processes alive.
        window.destroy()?;
    }
    Ok(())
}

/// Show the window (creating it if it was closed) and leave background mode.
pub fn show_window(app: &AppHandle) -> Result<()> {
    app.state::<AppState>().background.store(false, Ordering::SeqCst);
    app.remove_tray_by_id(TRAY);
    let window = match app.get_webview_window("main") {
        Some(w) => w,
        None => {
            let config = app.config().app.windows.first().cloned().unwrap_or_default();
            WebviewWindowBuilder::from_config(app, &config)?.build()?
        }
    };
    let _ = window.unminimize();
    window.show()?;
    window.set_focus()?;
    Ok(())
}

pub fn in_background(app: &AppHandle) -> bool {
    app.state::<AppState>().background.load(Ordering::SeqCst)
}

fn add_tray(app: &AppHandle) -> Result<()> {
    if app.tray_by_id(TRAY).is_some() {
        return Ok(());
    }
    let open = MenuItem::with_id(app, "open", "Open Orbit", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Orbit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("Orbit is running in the background")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => {
                let _ = show_window(app);
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Watch for Roblox to close after a launch: clear the Discord card, and
/// quit Orbit if it was only running in the background for this game.
pub fn watch_roblox(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.watching_roblox.swap(true, Ordering::SeqCst) {
        return; // already watching
    }
    let app = app.clone();
    thread::spawn(move || {
        let started = Instant::now();
        let mut seen = false;
        let mut missing = 0;
        loop {
            thread::sleep(Duration::from_secs(3));
            if platform::current().is_roblox_running() {
                seen = true;
                missing = 0;
                continue;
            }
            // Give Roblox up to 90 s to appear, then two misses in a row to count as closed.
            if !seen && started.elapsed() < Duration::from_secs(90) {
                continue;
            }
            missing += 1;
            if missing < 2 {
                continue;
            }
            // Roblox quit or crashed without logging a leave.
            crate::roblox::activity::close_open_session(&app, crate::roblox::activity::now_ms());
            app.state::<DiscordHandle>().send(Msg::Left);
            app.state::<AppState>().set_current_game(&app, None);
            app.state::<AppState>().watching_roblox.store(false, Ordering::SeqCst);
            if in_background(&app) {
                app.exit(0);
            }
            return;
        }
    });
}
