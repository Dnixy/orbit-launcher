//! Lets the project compile on Linux (for CI and contributors) without
//! pretending Roblox runs there.

use std::path::{Path, PathBuf};

use super::{Os, Platform, RobloxInstall};
use crate::{
    error::{Error, Result},
    roblox::install::Report,
};

pub struct Unsupported;

impl Platform for Unsupported {
    fn os(&self) -> Os {
        Os::Unsupported
    }
    fn binary_type(&self) -> &'static str {
        "WindowsPlayer"
    }
    fn find_install(&self, _: &Path) -> Option<RobloxInstall> {
        None
    }
    fn install(&self, _: &reqwest::blocking::Client, _: &str, _: &Path, _: Report) -> Result<RobloxInstall> {
        Err(Error::Unsupported)
    }
    fn content_dir(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("content")
    }
    fn fast_flags_file(&self, install: &RobloxInstall) -> PathBuf {
        install.path.join("ClientSettings/ClientAppSettings.json")
    }
    fn logs_dir(&self) -> Option<PathBuf> {
        None
    }
    fn launch(&self, _: &RobloxInstall, _: Option<&str>) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn register_protocol_handler(&self, _: &str) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn is_roblox_running(&self) -> bool {
        false
    }
    fn reveal(&self, _: &Path) -> Result<()> {
        Err(Error::Unsupported)
    }
}
