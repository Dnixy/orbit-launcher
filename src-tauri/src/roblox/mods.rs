//! A mod is a folder that mirrors Roblox's `content` folder, for example
//! `Mods/My Font/fonts/arial.ttf`. Enabled mods are copied over `content`
//! before each launch, so they survive Roblox updates.

use std::{fs, io, path::Path};

use serde::Serialize;

use crate::error::Result;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub name: String,
    pub path: String,
    pub file_count: usize,
    pub enabled: bool,
}

pub fn list(mods_dir: &Path, disabled: &[String]) -> Result<Vec<ModInfo>> {
    fs::create_dir_all(mods_dir)?;
    let mut mods = Vec::new();
    for entry in fs::read_dir(mods_dir)?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        mods.push(ModInfo {
            enabled: !disabled.contains(&name),
            file_count: count_files(&path),
            path: path.display().to_string(),
            name,
        });
    }
    mods.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(mods)
}

/// Copy enabled mods into `content_dir`, in name order (later names win).
/// TODO: back up the files a mod replaces so disabling it restores them
/// without waiting for a Roblox reinstall.
pub fn apply(mods_dir: &Path, disabled: &[String], content_dir: &Path) -> Result<usize> {
    let mut copied = 0;
    for m in list(mods_dir, disabled)?.into_iter().filter(|m| m.enabled) {
        copied += copy_tree(Path::new(&m.path), content_dir)?;
    }
    Ok(copied)
}

fn count_files(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| if e.path().is_dir() { count_files(&e.path()) } else { 1 })
                .sum()
        })
        .unwrap_or(0)
}

fn copy_tree(src: &Path, dst: &Path) -> io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut copied = 0;
    for entry in fs::read_dir(src)?.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copied += copy_tree(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
            copied += 1;
        }
    }
    Ok(copied)
}
