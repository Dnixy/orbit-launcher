//! Per-game profiles: FastFlags and mods that apply only when launching
//! particular games, e.g. low graphics for Arsenal, max for showcases.
//!
//! Orbit knows the game from the launch link (website Play buttons and
//! Orbit's own Rejoin both carry the place ID). FastFlags only take effect
//! when Roblox starts, so switching games inside Roblox keeps the profile
//! that was launched.

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::{error::Result, roblox::fflags::Flags};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Games (place IDs) this profile is for.
    pub place_ids: Vec<u64>,
    /// Layered on top of your global FastFlags (these win).
    pub flags: Flags,
    /// Mods to use instead of your global selection; None = same as global.
    pub mods: Option<Vec<String>>,
}

pub fn load(path: &Path) -> Vec<Profile> {
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save(path: &Path, profiles: &[Profile]) -> Result<()> {
    fs::write(path, serde_json::to_string_pretty(profiles)?)?;
    Ok(())
}

/// The first profile that lists this game.
pub fn for_place(profiles: &[Profile], place_id: u64) -> Option<&Profile> {
    profiles.iter().find(|p| p.place_ids.contains(&place_id))
}

/// Global flags with the profile's on top.
pub fn merge_flags(global: &Flags, profile: Option<&Profile>) -> Flags {
    let mut out = global.clone();
    if let Some(p) = profile {
        for (k, v) in &p.flags {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Which installed mods to leave off for this launch.
pub fn disabled_mods(all_mods: &[String], global_disabled: &[String], profile: Option<&Profile>) -> Vec<String> {
    match profile.and_then(|p| p.mods.as_ref()) {
        Some(enabled) => all_mods.iter().filter(|m| !enabled.contains(m)).cloned().collect(),
        None => global_disabled.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn profile() -> Profile {
        Profile {
            id: "p1".into(),
            name: "Competitive".into(),
            place_ids: vec![286090429],
            flags: serde_json::from_value(json!({ "FIntFoo": 1, "FFlagBar": true })).unwrap(),
            mods: Some(vec!["Crosshair".into()]),
        }
    }

    #[test]
    fn picks_profile_by_game_and_layers_flags() {
        let profiles = vec![profile()];
        let p = for_place(&profiles, 286090429);
        assert_eq!(p.map(|p| p.name.as_str()), Some("Competitive"));
        assert!(for_place(&profiles, 189707).is_none());

        let global: Flags = serde_json::from_value(json!({ "FIntFoo": 0, "FIntBaz": 2 })).unwrap();
        let merged = merge_flags(&global, p);
        assert_eq!(merged["FIntFoo"], json!(1), "profile wins");
        assert_eq!(merged["FIntBaz"], json!(2), "global kept");
        assert_eq!(merged["FFlagBar"], json!(true));
    }

    #[test]
    fn profile_mods_replace_global_selection() {
        let all = vec!["Crosshair".to_string(), "Font".to_string(), "Oof".to_string()];
        let global_off = vec!["Oof".to_string()];
        assert_eq!(disabled_mods(&all, &global_off, Some(&profile())), vec!["Font", "Oof"]);
        let mut same = profile();
        same.mods = None;
        assert_eq!(disabled_mods(&all, &global_off, Some(&same)), vec!["Oof"]);
        assert_eq!(disabled_mods(&all, &global_off, None), vec!["Oof"]);
    }
}
