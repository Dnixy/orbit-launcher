//! Windows: Roblox ships as separate zip packages listed in
//! `{version}-rbxPkgManifest.txt`. Each package unpacks into a known
//! sub-folder of the version folder.
//!
//! This module is plain Rust with no Windows APIs, so it is built and tested
//! on every OS.
#![cfg_attr(not(windows), allow(dead_code))]

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use super::{download, Progress, Report, Stage, CDN};
use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub name: String,
    pub md5: String,
    pub packed: u64,
    pub unpacked: u64,
}

/// The manifest is "v0" then four lines per package: name, MD5, packed size, unpacked size.
pub fn parse_manifest(text: &str) -> Result<Vec<Package>> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.first() != Some(&"v0") {
        return Err(Error::Other("Roblox's package list is in a format Orbit doesn't know yet".into()));
    }
    let bad = |what: &str| Error::Other(format!("Roblox's package list has a bad {what}"));
    lines[1..]
        .chunks(4)
        .map(|c| {
            if c.len() != 4 {
                return Err(bad("entry"));
            }
            Ok(Package {
                name: c[0].to_string(),
                md5: c[1].to_ascii_lowercase(),
                packed: c[2].parse().map_err(|_| bad("size"))?,
                unpacked: c[3].parse().map_err(|_| bad("size"))?,
            })
        })
        .collect()
}

/// Where each package goes inside the version folder. `None` = not needed by
/// the player (for example the standalone installer exe).
pub fn target_dir(package: &str) -> Option<&'static str> {
    Some(match package {
        "RobloxApp.zip" | "WebView2.zip" => "",
        "shaders.zip" => "shaders",
        "ssl.zip" => "ssl",
        "WebView2RuntimeInstaller.zip" => "WebView2RuntimeInstaller",
        "content-avatar.zip" => "content/avatar",
        "content-configs.zip" => "content/configs",
        "content-fonts.zip" => "content/fonts",
        "content-sky.zip" => "content/sky",
        "content-sounds.zip" => "content/sounds",
        "content-textures2.zip" => "content/textures",
        "content-models.zip" => "content/models",
        "content-platform-fonts.zip" => "PlatformContent/pc/fonts",
        "content-platform-dictionaries.zip" => "PlatformContent/pc/shared_compression_dictionaries",
        "content-terrain.zip" => "PlatformContent/pc/terrain",
        "content-textures3.zip" => "PlatformContent/pc/textures",
        "extracontent-luapackages.zip" => "ExtraContent/LuaPackages",
        "extracontent-translations.zip" => "ExtraContent/translations",
        "extracontent-models.zip" => "ExtraContent/models",
        "extracontent-textures.zip" => "ExtraContent/textures",
        "extracontent-places.zip" => "ExtraContent/places",
        _ => return None,
    })
}

const APP_SETTINGS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>http://www.roblox.com</BaseUrl>\r\n</Settings>\r\n";

/// Download and unpack `version` into `root/<version>`. Older versions in
/// `root` are removed afterwards. Returns the new version folder.
pub fn install(client: &reqwest::blocking::Client, version: &str, root: &Path, report: Report) -> Result<PathBuf> {
    report(Progress { stage: Stage::Checking, done: 0, total: 0, detail: None });
    let manifest = client.get(format!("{CDN}/{version}-rbxPkgManifest.txt")).send()?.error_for_status()?.text()?;
    let packages: Vec<Package> = parse_manifest(&manifest)?
        .into_iter()
        .filter(|p| {
            let known = target_dir(&p.name).is_some();
            if !known && p.name.ends_with(".zip") {
                eprintln!("skipping unknown Roblox package {}", p.name);
            }
            known
        })
        .collect();
    let total: u64 = packages.iter().map(|p| p.packed).sum();

    // Build in a staging folder so a failed install never leaves a broken version behind.
    fs::create_dir_all(root)?;
    let staging = root.join(format!("{version}.partial"));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;

    let mut done = 0u64;
    let mut last_reported = 0u64;
    for pkg in &packages {
        let zip_path = staging.join(&pkg.name);
        download(client, &format!("{CDN}/{version}-{}", pkg.name), &zip_path, Some(&pkg.md5), |n| {
            // Report every 512 KB, not every chunk.
            if done + n - last_reported >= 512 * 1024 || n == pkg.packed {
                last_reported = done + n;
                report(Progress { stage: Stage::Downloading, done: done + n, total, detail: Some(pkg.name.clone()) });
            }
        })?;
        done += pkg.packed;
        report(Progress { stage: Stage::Installing, done, total, detail: Some(pkg.name.clone()) });
        extract(&zip_path, &staging.join(target_dir(&pkg.name).unwrap_or("")))?;
        fs::remove_file(&zip_path)?;
    }
    fs::write(staging.join("AppSettings.xml"), APP_SETTINGS)?;

    let final_dir = root.join(version);
    if final_dir.exists() {
        fs::remove_dir_all(&final_dir)?;
    }
    fs::rename(&staging, &final_dir)?;

    // Old versions are no longer needed. Ignore failures: one may still be running.
    for entry in fs::read_dir(root)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("version-") && name != version && entry.path().is_dir() {
            let _ = fs::remove_dir_all(entry.path());
        }
    }

    report(Progress { stage: Stage::Done, done: total, total, detail: None });
    Ok(final_dir)
}

/// Roblox's zips use Windows separators and leading slashes ("\content\x.json").
/// Turn an entry name into a safe relative path, or `None` to skip it.
pub fn safe_relative_path(name: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    for part in name.split(['\\', '/']) {
        match part {
            "" | "." => continue,
            ".." => return None,
            p => path.push(p),
        }
    }
    (!path.as_os_str().is_empty()).then_some(path)
}

pub fn extract(zip_path: &Path, dest: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(zip_path)?)?;
    fs::create_dir_all(dest)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let Some(rel) = safe_relative_path(&name) else { continue };
        let out = dest.join(rel);
        if name.ends_with('\\') || name.ends_with('/') {
            fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        io::copy(&mut entry, &mut File::create(&out)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "v0\r\nRobloxApp.zip\r\nabcdef\r\n10\r\n20\r\nssl.zip\r\n123456\r\n3\r\n4\r\n";

    #[test]
    fn parses_manifest() {
        let p = parse_manifest(MANIFEST).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[1], Package { name: "ssl.zip".into(), md5: "123456".into(), packed: 3, unpacked: 4 });
    }

    #[test]
    fn rejects_unknown_manifest() {
        assert!(parse_manifest("v1\nfoo").is_err());
    }

    #[test]
    fn normalises_windows_paths() {
        assert_eq!(safe_relative_path(r"\Config\a.json"), Some(PathBuf::from("Config").join("a.json")));
        assert_eq!(safe_relative_path(r"\"), None);
        assert_eq!(safe_relative_path(r"..\evil.dll"), None);
    }

    /// Real download of the two smallest packages from Roblox's CDN.
    /// Run with: cargo test -- --ignored live_windows_packages
    #[test]
    #[ignore]
    fn live_windows_packages() {
        let client = super::super::client().unwrap();
        let v: serde_json::Value = client
            .get("https://clientsettingscdn.roblox.com/v2/client-version/WindowsPlayer")
            .send().unwrap().json().unwrap();
        let version = v["clientVersionUpload"].as_str().unwrap();
        let manifest = client.get(format!("{CDN}/{version}-rbxPkgManifest.txt")).send().unwrap().text().unwrap();
        let packages = parse_manifest(&manifest).unwrap();
        assert!(packages.iter().any(|p| p.name == "RobloxApp.zip"));
        for p in &packages {
            if p.name.ends_with(".zip") {
                assert!(target_dir(&p.name).is_some(), "new package needs a folder mapping: {}", p.name);
            }
        }

        let dir = std::env::temp_dir().join("orbit-live-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for name in ["ssl.zip", "content-configs.zip"] {
            let p = packages.iter().find(|p| p.name == name).unwrap();
            let zip = dir.join(name);
            download(&client, &format!("{CDN}/{version}-{name}"), &zip, Some(&p.md5), |_| {}).unwrap();
            extract(&zip, &dir.join(target_dir(name).unwrap())).unwrap();
        }
        assert!(dir.join("ssl/cacert.pem").is_file());
        assert!(fs::read_dir(dir.join("content/configs")).unwrap().count() > 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Full Windows install of the current version into a temp folder (~220 MB).
    /// Run with: cargo test -- --ignored live_full
    #[test]
    #[ignore]
    fn live_full_windows_install() {
        let client = super::super::client().unwrap();
        let latest = crate::roblox::version::latest_blocking(&client, "WindowsPlayer").unwrap();
        let root = std::env::temp_dir().join("orbit-live-win");
        let _ = fs::remove_dir_all(&root);
        let stages = std::sync::Mutex::new(Vec::new());
        let dir = install(&client, &latest.client_version_upload, &root, &|p| stages.lock().unwrap().push(p.stage)).unwrap();
        assert!(dir.join("RobloxPlayerBeta.exe").is_file());
        assert!(dir.join("AppSettings.xml").is_file());
        assert!(dir.join("content/fonts").is_dir());
        assert!(dir.join("PlatformContent/pc/textures").is_dir());
        assert!(!root.join(format!("{}.partial", latest.client_version_upload)).exists());
        assert_eq!(stages.lock().unwrap().last(), Some(&Stage::Done));
        let files = walk(&dir);
        println!("installed {files} files into {}", dir.display());
        fs::remove_dir_all(&root).unwrap();
    }

    fn walk(dir: &Path) -> usize {
        fs::read_dir(dir).unwrap().flatten().map(|e| if e.path().is_dir() { walk(&e.path()) } else { 1 }).sum()
    }
}
