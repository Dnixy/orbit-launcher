//! A mod is a folder that mirrors Roblox's `content` folder, for example
//! `Mods/My Font/fonts/arial.ttf`. Enabled mods are copied over `content`
//! before each launch, so they survive Roblox updates.

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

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

/// Record of what Orbit copied, kept inside Roblox's content folder. A Roblox
/// update replaces that folder, record included, so everything is re-copied.
const RECORD: &str = ".orbit-mods.json";

/// Copy enabled mods into `content_dir`, in name order (later names win).
/// Files already copied and unchanged since are skipped. Returns how many
/// files were copied.
/// TODO: back up the files a mod replaces so disabling it restores them
/// without waiting for a Roblox reinstall.
pub fn apply(mods_dir: &Path, disabled: &[String], content_dir: &Path) -> Result<usize> {
    // relative path → source file it should come from (later mods override earlier ones)
    let mut wanted: HashMap<PathBuf, PathBuf> = HashMap::new();
    for m in list(mods_dir, disabled)?.into_iter().filter(|m| m.enabled) {
        collect(Path::new(&m.path), Path::new(""), &mut wanted)?;
    }

    let record_path = content_dir.join(RECORD);
    let previous: HashMap<String, String> =
        fs::read_to_string(&record_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut record = HashMap::new();
    let mut copied = 0;
    for (rel, src) in &wanted {
        let key = rel.to_string_lossy().replace('\\', "/");
        let stamp = stamp(src)?;
        let dest = content_dir.join(rel);
        let unchanged = previous.get(&key) == Some(&stamp)
            && fs::metadata(&dest).is_ok_and(|d| d.len() == fs::metadata(src).map(|s| s.len()).unwrap_or(u64::MAX));
        if !unchanged {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(src, &dest)?;
            copied += 1;
        }
        record.insert(key, stamp);
    }
    fs::create_dir_all(content_dir)?;
    fs::write(&record_path, serde_json::to_string(&record)?)?;
    Ok(copied)
}

/// Identifies a version of a source file: its source path, size and modified time.
fn stamp(src: &Path) -> io::Result<String> {
    let meta = fs::metadata(src)?;
    let modified = meta.modified()?.duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    Ok(format!("{}|{}|{}", src.display(), meta.len(), modified))
}

fn collect(dir: &Path, rel: &Path, out: &mut HashMap<PathBuf, PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        let rel = rel.join(entry.file_name());
        if path.is_dir() {
            collect(&path, &rel, out)?;
        } else {
            out.insert(rel, path);
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_only_what_changed() {
        let root = std::env::temp_dir().join(format!("orbit-mods-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (mods, content) = (root.join("Mods"), root.join("content"));
        fs::create_dir_all(mods.join("Font/fonts")).unwrap();
        fs::create_dir_all(mods.join("Sound/sounds")).unwrap();
        fs::write(mods.join("Font/fonts/a.ttf"), "font").unwrap();
        fs::write(mods.join("Sound/sounds/oof.ogg"), "oof").unwrap();

        assert_eq!(apply(&mods, &[], &content).unwrap(), 2, "first launch copies everything");
        assert_eq!(apply(&mods, &[], &content).unwrap(), 0, "nothing changed");

        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(mods.join("Sound/sounds/oof.ogg"), "new oof").unwrap();
        assert_eq!(apply(&mods, &[], &content).unwrap(), 1, "only the edited file");
        assert_eq!(fs::read_to_string(content.join("sounds/oof.ogg")).unwrap(), "new oof");

        // Roblox update: fresh content folder without the record.
        fs::remove_dir_all(&content).unwrap();
        assert_eq!(apply(&mods, &[], &content).unwrap(), 2, "re-copied after a Roblox update");

        // Someone replaced a modded file (e.g. Roblox repaired itself).
        fs::write(content.join("fonts/a.ttf"), "original roblox font").unwrap();
        assert_eq!(apply(&mods, &[], &content).unwrap(), 1, "restored");
        fs::remove_dir_all(&root).unwrap();
    }
}
