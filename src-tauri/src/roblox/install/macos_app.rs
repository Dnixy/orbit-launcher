//! macOS: Roblox ships as one zip containing RobloxPlayer.app, with separate
//! builds for Apple Silicon and Intel.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{download, Progress, Report, Stage, CDN};
use crate::error::{Error, Result};

pub const APP_NAME: &str = "Roblox.app";
pub const VERSION_FILE: &str = "version.txt";

pub fn zip_url(version: &str) -> String {
    if cfg!(target_arch = "aarch64") {
        format!("{CDN}/mac/arm64/{version}-RobloxPlayer.zip")
    } else {
        format!("{CDN}/mac/{version}-RobloxPlayer.zip")
    }
}

/// Download and install `version` as `root/Roblox.app`. Returns the app path.
pub fn install(client: &reqwest::blocking::Client, version: &str, root: &Path, report: Report) -> Result<PathBuf> {
    report(Progress { stage: Stage::Checking, done: 0, total: 0, detail: None });
    fs::create_dir_all(root)?;
    let url = zip_url(version);

    // Size for the progress bar (the zip has no checksum to check against).
    let total = client.head(&url).send()?.error_for_status()?.content_length().unwrap_or(0);

    let zip_path = root.join("download.zip");
    let mut last = 0u64;
    download(client, &url, &zip_path, None, |n| {
        if n - last >= 512 * 1024 || n == total {
            last = n;
            report(Progress { stage: Stage::Downloading, done: n, total, detail: Some("RobloxPlayer.zip".into()) });
        }
    })?;

    report(Progress { stage: Stage::Installing, done: total, total, detail: Some("Unpacking".into()) });
    let staging = root.join("staging");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    // ditto keeps symlinks, permissions and extended attributes, which an
    // app bundle needs for its code signature to stay valid.
    let status = Command::new("/usr/bin/ditto").arg("-x").arg("-k").arg(&zip_path).arg(&staging).status()?;
    if !status.success() {
        return Err(Error::Other("Couldn't unpack Roblox (ditto failed)".into()));
    }
    fs::remove_file(&zip_path)?;

    let unpacked = fs::read_dir(&staging)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|ext| ext == "app"))
        .ok_or_else(|| Error::Other("The Roblox download didn't contain an app".into()))?;

    let app = root.join(APP_NAME);
    if app.exists() {
        fs::remove_dir_all(&app)?;
    }
    fs::rename(&unpacked, &app)?;
    fs::remove_dir_all(&staging)?;
    fs::write(root.join(VERSION_FILE), version)?;

    report(Progress { stage: Stage::Done, done: total, total, detail: None });
    Ok(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Full macOS install into a temp folder (~150 MB), then check the app's
    /// code signature survived. Run with: cargo test -- --ignored live_full
    #[test]
    #[ignore]
    fn live_full_macos_install() {
        let client = super::super::client().unwrap();
        let latest = crate::roblox::version::latest_blocking(&client, "MacPlayer").unwrap();
        let root = std::env::temp_dir().join("orbit-live-mac");
        let _ = fs::remove_dir_all(&root);
        let app = install(&client, &latest.client_version_upload, &root, &|_| {}).unwrap();
        assert!(app.join("Contents/MacOS/RobloxPlayer").is_file());
        assert_eq!(fs::read_to_string(root.join(VERSION_FILE)).unwrap(), latest.client_version_upload);
        let verify = Command::new("codesign").args(["--verify", "--deep", "--strict"]).arg(&app).output().unwrap();
        assert!(verify.status.success(), "signature broken: {}", String::from_utf8_lossy(&verify.stderr));
        fs::remove_dir_all(&root).unwrap();
    }
}
