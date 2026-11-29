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
/// Roblox's own files that a mod replaced, so turning the mod off restores them.
const BACKUP: &str = ".orbit-backup";

/// Make `content_dir` match the enabled mods, in name order (later names win):
/// copy new or changed files (skipping unchanged ones), back up Roblox's
/// originals before replacing them, and undo files from mods no longer
/// enabled. Returns how many files were copied or restored.
pub fn apply(mods_dir: &Path, disabled: &[String], content_dir: &Path) -> Result<usize> {
    // relative path → source file it should come from
    let mut wanted: HashMap<PathBuf, PathBuf> = HashMap::new();
    for m in list(mods_dir, disabled)?.into_iter().filter(|m| m.enabled) {
        collect(Path::new(&m.path), Path::new(""), &mut wanted)?;
    }

    fs::create_dir_all(content_dir)?;
    let record_path = content_dir.join(RECORD);
    let backup_dir = content_dir.join(BACKUP);
    let previous: HashMap<String, String> =
        fs::read_to_string(&record_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut record = HashMap::new();
    let mut changed = 0;

    for (rel, src) in &wanted {
        let key = key(rel);
        let stamp = stamp(src)?;
        let dest = content_dir.join(rel);
        let unchanged = previous.get(&key) == Some(&stamp)
            && fs::metadata(&dest).is_ok_and(|d| d.len() == fs::metadata(src).map(|s| s.len()).unwrap_or(u64::MAX));
        if !unchanged {
            // First time a mod covers this file: if it's Roblox's, keep a copy.
            let backup = backup_dir.join(rel);
            if !previous.contains_key(&key) && dest.is_file() && !backup.exists() {
                fs::create_dir_all(backup.parent().unwrap_or(&backup_dir))?;
                fs::copy(&dest, &backup)?;
            }
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(src, &dest)?;
            changed += 1;
        }
        record.insert(key, stamp);
    }

    // Files from mods that are no longer enabled: put Roblox's back, or remove ours.
    for key in previous.keys().filter(|k| !record.contains_key(*k)) {
        let rel = PathBuf::from(key);
        let dest = content_dir.join(&rel);
        let backup = backup_dir.join(&rel);
        if backup.is_file() {
            fs::copy(&backup, &dest)?;
            fs::remove_file(&backup)?;
        } else if dest.is_file() {
            fs::remove_file(&dest)?;
        }
        changed += 1;
    }

    fs::write(&record_path, serde_json::to_string(&record)?)?;
    Ok(changed)
}

fn key(rel: &Path) -> String {
    rel.to_string_lossy().replace('\\', "/")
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

    #[test]
    fn disabling_a_mod_restores_roblox_files() {
        let root = std::env::temp_dir().join(format!("orbit-mods-restore-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (mods, content) = (root.join("Mods"), root.join("content"));
        // Roblox's own file, and a mod that replaces it plus adds a new one.
        fs::create_dir_all(content.join("sounds")).unwrap();
        fs::write(content.join("sounds/oof.ogg"), "roblox oof").unwrap();
        fs::create_dir_all(mods.join("Old Oof/sounds")).unwrap();
        fs::write(mods.join("Old Oof/sounds/oof.ogg"), "classic oof").unwrap();
        fs::write(mods.join("Old Oof/sounds/extra.ogg"), "extra").unwrap();

        apply(&mods, &[], &content).unwrap();
        assert_eq!(fs::read_to_string(content.join("sounds/oof.ogg")).unwrap(), "classic oof");

        // Turn the mod off (or launch with a profile that doesn't use it).
        let off = vec!["Old Oof".to_string()];
        assert_eq!(apply(&mods, &off, &content).unwrap(), 2);
        assert_eq!(fs::read_to_string(content.join("sounds/oof.ogg")).unwrap(), "roblox oof", "original back");
        assert!(!content.join("sounds/extra.ogg").exists(), "added file removed");
        assert!(!content.join(".orbit-backup/sounds/oof.ogg").exists(), "backup cleaned up");

        // And on again: backed up again, modded again.
        apply(&mods, &[], &content).unwrap();
        assert_eq!(fs::read_to_string(content.join("sounds/oof.ogg")).unwrap(), "classic oof");
        assert_eq!(fs::read_to_string(content.join(".orbit-backup/sounds/oof.ogg")).unwrap(), "roblox oof");
        fs::remove_dir_all(&root).unwrap();
    }
}
