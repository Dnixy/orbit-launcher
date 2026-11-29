use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{atomic::AtomicBool, Mutex},
    time::Instant,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{
    error::Result,
    roblox::{activity::ActivityEvent, games::PlaceDetails, rpc::LiveDetails, version::VersionInfo},
};

/// The game you're in right now.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentGame {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub started_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub discord_rpc: bool,
    /// Add a "Join server" button to the Discord card.
    pub discord_allow_join: bool,
    pub fast_flags_enabled: bool,
    pub mods_enabled: bool,
    /// "background" (close the window, keep Discord + history running),
    /// "open" (keep the window) or "quit".
    pub after_launch: String,
    /// Update Roblox before launching when a new version is out.
    pub auto_update: bool,
    pub disabled_mods: Vec<String>,
    /// Tint Orbit with the colours of the game you're playing.
    pub match_game_theme: bool,
    /// "system", "dark" or "light".
    pub theme: String,
    /// Accent colour as a hex string.
    pub accent: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            discord_rpc: true,
            discord_allow_join: false,
            fast_flags_enabled: true,
            mods_enabled: true,
            after_launch: "background".into(),
            auto_update: true,
            disabled_mods: Vec::new(),
            match_game_theme: true,
            theme: "system".into(),
            accent: "#6d8bff".into(),
        }
    }
}

/// Everything Orbit keeps lives in the per-user config folder, never inside
/// the Roblox install (Roblox replaces that folder on every update).
pub struct AppState {
    config_dir: PathBuf,
    /// Where Orbit installs Roblox (per-user local data, not roaming).
    roblox_dir: PathBuf,
    pub installing: AtomicBool,
    /// Window closed while Roblox runs.
    pub background: AtomicBool,
    pub watching_roblox: AtomicBool,
    current_game: Mutex<Option<CurrentGame>>,
    /// What the current game reported about itself (see roblox::rpc).
    live_details: Mutex<LiveDetails>,
    /// Asset ID → image URL, for games' live-details images.
    pub asset_images: Mutex<HashMap<u64, String>>,
    /// Latest Roblox version and when it was checked.
    pub latest: Mutex<Option<(VersionInfo, Instant)>>,
    pub settings: Mutex<Settings>,
    pub activity: Mutex<Vec<ActivityEvent>>,
    /// Game names/icons already looked up this session.
    pub places: Mutex<HashMap<u64, PlaceDetails>>,
}

impl AppState {
    pub fn load(app: &AppHandle) -> Result<Self> {
        let config_dir = app.path().app_config_dir()?;
        fs::create_dir_all(&config_dir)?;
        let settings = fs::read_to_string(config_dir.join("settings.json"))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let roblox_dir = app.path().app_local_data_dir()?.join("Roblox");
        let activity = crate::history::load(&config_dir.join("history.jsonl"));
        Ok(Self {
            config_dir,
            roblox_dir,
            installing: AtomicBool::new(false),
            background: AtomicBool::new(false),
            watching_roblox: AtomicBool::new(false),
            current_game: Mutex::new(None),
            live_details: Mutex::new(LiveDetails::default()),
            asset_images: Mutex::new(HashMap::new()),
            latest: Mutex::new(None),
            settings: Mutex::new(settings), activity: Mutex::new(activity), places: Mutex::new(HashMap::new()),
        })
    }

    pub fn save_settings(&self, settings: Settings) -> Result<()> {
        fs::write(self.config_dir.join("settings.json"), serde_json::to_string_pretty(&settings)?)?;
        *self.settings.lock().unwrap() = settings;
        Ok(())
    }

    /// The user's FastFlags (source of truth, copied into Roblox on launch).
    pub fn flags_path(&self) -> PathBuf {
        self.config_dir.join("fastflags.json")
    }

    pub fn current_game(&self) -> Option<CurrentGame> {
        self.current_game.lock().unwrap().clone()
    }

    /// Change the current game and tell the UI (`game://current`).
    pub fn set_current_game(&self, app: &AppHandle, game: Option<CurrentGame>) {
        // Teleporting within the same game keeps its start time.
        let game = game.map(|mut g| {
            if let Some(old) = self.current_game.lock().unwrap().as_ref().filter(|o| o.place_id == g.place_id) {
                g.started_at = old.started_at;
            }
            g
        });
        *self.current_game.lock().unwrap() = game.clone();
        let _ = tauri::Emitter::emit(app, "game://current", game);
    }

    pub fn live_details(&self) -> LiveDetails {
        self.live_details.lock().unwrap().clone()
    }

    /// Replace the live details and tell the UI (`game://details`).
    pub fn set_live_details(&self, app: &AppHandle, details: LiveDetails) {
        *self.live_details.lock().unwrap() = details.clone();
        let _ = tauri::Emitter::emit(app, "game://details", details);
    }

    pub fn profiles_path(&self) -> PathBuf {
        self.config_dir.join("profiles.json")
    }

    pub fn history_path(&self) -> PathBuf {
        self.config_dir.join("history.jsonl")
    }

    pub fn imported_logs_path(&self) -> PathBuf {
        self.config_dir.join("imported-logs.json")
    }

    /// Keep an event in memory and append it to history.jsonl.
    pub fn record_event(&self, event: ActivityEvent) {
        let _ = crate::history::append(&self.history_path(), std::slice::from_ref(&event));
        self.activity.lock().unwrap().push(event);
    }

    /// Add events imported from old logs (kept in time order).
    pub fn add_history(&self, events: Vec<ActivityEvent>) {
        if events.is_empty() {
            return;
        }
        let _ = crate::history::append(&self.history_path(), &events);
        let mut all = self.activity.lock().unwrap();
        all.extend(events);
        all.sort_by_key(|e| e.at);
    }

    pub fn roblox_dir(&self) -> PathBuf {
        self.roblox_dir.clone()
    }

    pub fn mods_dir(&self) -> PathBuf {
        self.config_dir.join("Mods")
    }
}
