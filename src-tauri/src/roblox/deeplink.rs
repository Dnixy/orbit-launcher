pub fn is_roblox_url(s: &str) -> bool {
    s.starts_with("roblox-player:") || s.starts_with("roblox:")
}

/// The game a launch link is for. Website links look like
/// `roblox-player:1+launchmode:play+…+placelauncherurl:https%3A%2F%2F…%26placeId%3D286090429…`
/// and Orbit's own like `roblox://experiences/start?placeId=286090429`.
pub fn place_id(url: &str) -> Option<u64> {
    static RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)placeId(?:=|%3D)(\d+)").unwrap());
    RE.captures(url)?[1].parse().ok()
}

/// Find a roblox-player:// link among command-line arguments.
pub fn find_url(args: &[String]) -> Option<String> {
    args.iter().find(|a| is_roblox_url(a)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_link_and_ignores_exe_path() {
        let args = vec![r"C:\Orbit\orbit.exe".to_string(), "roblox-player:1+launchmode:play".to_string()];
        assert_eq!(find_url(&args).as_deref(), Some("roblox-player:1+launchmode:play"));
        assert_eq!(find_url(&args[..1]), None);
    }

    #[test]
    fn reads_place_id_from_links() {
        let website = "roblox-player:1+launchmode:play+gameinfo:abc+launchtime:1795974056308+placelauncherurl:https%3A%2F%2Fwww.roblox.com%2FGame%2FPlaceLauncher.ashx%3Frequest%3DRequestGame%26browserTrackerId%3D1%26placeId%3D286090429%26isPlayTogetherGame%3Dfalse+browsertrackerid:1";
        assert_eq!(place_id(website), Some(286090429));
        assert_eq!(place_id("roblox://experiences/start?placeId=189707&gameInstanceId=x"), Some(189707));
        assert_eq!(place_id("roblox-player:1+launchmode:app"), None);
    }
}
