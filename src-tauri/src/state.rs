use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{atomic::AtomicBool, Mutex},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{
    error::Result,
    roblox::{activity::ActivityEvent, games::PlaceDetails},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub discord_rpc: bool,
    /// Add a "Join server" button to the Discord card.
    pub discord_allow_join: bool,
    pub fast_flags_enabled: bool,
    pub mods_enabled: bool,
    pub close_on_launch: bool,
    /// Update Roblox before launching when a new version is out.
    pub auto_update: bool,
    pub disabled_mods: Vec<String>,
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
            close_on_launch: false,
            auto_update: true,
            disabled_mods: Vec::new(),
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
        Ok(Self {
            config_dir,
            roblox_dir,
            installing: AtomicBool::new(false),
            settings: Mutex::new(settings), activity: Mutex::new(Vec::new()), places: Mutex::new(HashMap::new()),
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

    pub fn roblox_dir(&self) -> PathBuf {
        self.roblox_dir.clone()
    }

    pub fn mods_dir(&self) -> PathBuf {
        self.config_dir.join("Mods")
    }
}
