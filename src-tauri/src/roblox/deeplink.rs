pub fn is_roblox_url(s: &str) -> bool {
    s.starts_with("roblox-player:") || s.starts_with("roblox:")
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
}
