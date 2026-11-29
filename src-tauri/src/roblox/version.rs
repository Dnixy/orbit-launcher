use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub version: String,
    pub client_version_upload: String,
}

fn url(binary_type: &str) -> String {
    format!("https://clientsettingscdn.roblox.com/v2/client-version/{binary_type}")
}

/// Ask Roblox which client version is current for this platform.
pub async fn latest(binary_type: &str) -> Result<VersionInfo> {
    Ok(reqwest::get(url(binary_type)).await?.error_for_status()?.json().await?)
}

/// Same, for the installer thread.
pub fn latest_blocking(client: &reqwest::blocking::Client, binary_type: &str) -> Result<VersionInfo> {
    Ok(client.get(url(binary_type)).send()?.error_for_status()?.json()?)
}
