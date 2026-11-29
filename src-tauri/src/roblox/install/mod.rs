//! Installing and updating Roblox. Each OS gets Roblox in a different shape:
//! Windows as ~20 zip packages listed in a manifest, macOS as one app zip per
//! CPU type. Both go into Orbit's own folder so they never fight Roblox's own
//! installer.

pub mod windows_pkg;
#[cfg(target_os = "macos")]
pub mod macos_app;

use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    time::Duration,
};

use md5::{Digest, Md5};
use serde::Serialize;

use crate::error::{Error, Result};

pub const CDN: &str = "https://setup.rbxcdn.com";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Checking,
    Downloading,
    Installing,
    Done,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub stage: Stage,
    /// Bytes downloaded so far (compressed).
    pub done: u64,
    pub total: u64,
    /// What's being worked on, e.g. "RobloxApp.zip".
    pub detail: Option<String>,
}

/// Progress callback. Called often; keep it cheap.
pub type Report<'a> = &'a (dyn Fn(Progress) + Sync);

pub fn client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30 * 60))
        .build()?)
}

/// Stream `url` into `dest`, calling `on_bytes` with the running byte count,
/// and check the MD5 when one is given.
pub fn download(
    client: &reqwest::blocking::Client,
    url: &str,
    dest: &Path,
    expected_md5: Option<&str>,
    mut on_bytes: impl FnMut(u64),
) -> Result<u64> {
    let mut response = client.get(url).send()?.error_for_status()?;
    let mut file = File::create(dest)?;
    let mut hasher = Md5::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut written = 0u64;
    loop {
        let n = response.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        written += n as u64;
        on_bytes(written);
    }
    file.flush()?;
    if let Some(expected) = expected_md5 {
        let actual = format!("{:x}", hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(Error::Other(format!("Download of {url} was corrupted (checksum mismatch). Try again.")));
        }
    }
    Ok(written)
}
