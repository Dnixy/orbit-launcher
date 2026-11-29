//! Live details that games report themselves, using the message format
//! Bloxstrap/Corestrap introduced ("BloxstrapRPC"), so games that already
//! support it work in Orbit unchanged. A game's LocalScript prints:
//!
//!   [BloxstrapRPC] {"command":"SetRichPresence","data":{"details":"Gun Game","state":"12 kills", …}}
//!
//! which Roblox writes to its log as `[FLog::CreatorOutput] [BloxstrapRPC] …`.
//! Rules (matching Bloxstrap): a missing/null field keeps its value,
//! "<reset>" restores the default, text over 128 chars is ignored,
//! timestamps are Unix seconds and 0 clears them, images take a Roblox
//! asset ID and can be `clear`ed or `reset`.

use serde::{Deserialize, Serialize};

const PREFIX: &str = "[BloxstrapRPC] ";
const MAX_TEXT: usize = 128;

#[derive(Debug, Deserialize)]
struct Message {
    command: String,
    #[serde(default)]
    data: serde_json::Value,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SetRichPresence {
    pub details: Option<String>,
    pub state: Option<String>,
    pub time_start: Option<u64>,
    pub time_end: Option<u64>,
    pub small_image: Option<ImageUpdate>,
    pub large_image: Option<ImageUpdate>,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImageUpdate {
    pub asset_id: Option<u64>,
    pub hover_text: Option<String>,
    #[serde(default)]
    pub clear: bool,
    #[serde(default)]
    pub reset: bool,
}

/// A timestamp the game controls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Stamp {
    /// Orbit's own (join time for the start, nothing for the end).
    #[default]
    Default,
    Cleared,
    At { ms: u64 },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Image {
    /// The game removed this image.
    pub cleared: bool,
    /// None = Orbit's default image.
    pub url: Option<String>,
    /// None = Orbit's default hover text.
    pub text: Option<String>,
}

/// What the current game has reported. All-default means it reported nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveDetails {
    pub details: Option<String>,
    pub state: Option<String>,
    pub time_start: Stamp,
    pub time_end: Stamp,
    pub small_image: Image,
    pub large_image: Image,
}

/// Pull a SetRichPresence message out of a log line, if it has one.
pub fn parse_line(line: &str) -> Option<SetRichPresence> {
    if !line.contains("[FLog::CreatorOutput]") && !line.contains("[FLog::Output]") {
        return None;
    }
    let json = &line[line.find(PREFIX)? + PREFIX.len()..];
    let msg: Message = serde_json::from_str(json.trim()).ok()?;
    // SetLaunchData (join-button data) isn't used by Orbit.
    if msg.command != "SetRichPresence" {
        return None;
    }
    serde_json::from_value(msg.data).ok()
}

impl LiveDetails {
    /// Apply an update. `resolve` turns an asset ID into an image URL.
    pub fn apply(&mut self, update: SetRichPresence, resolve: impl Fn(u64) -> Option<String>) {
        apply_text(&mut self.details, update.details);
        apply_text(&mut self.state, update.state);
        apply_stamp(&mut self.time_start, update.time_start);
        apply_stamp(&mut self.time_end, update.time_end);
        if let Some(img) = update.small_image {
            apply_image(&mut self.small_image, img, &resolve);
        }
        if let Some(img) = update.large_image {
            apply_image(&mut self.large_image, img, &resolve);
        }
    }
}

fn apply_text(field: &mut Option<String>, value: Option<String>) {
    match value {
        None => {}
        Some(v) if v.chars().count() > MAX_TEXT => {}
        Some(v) if v == "<reset>" => *field = None,
        Some(v) => *field = Some(v),
    }
}

fn apply_stamp(field: &mut Stamp, value: Option<u64>) {
    match value {
        None => {}
        Some(0) => *field = Stamp::Cleared,
        Some(secs) => *field = Stamp::At { ms: secs.saturating_mul(1000) },
    }
}

fn apply_image(field: &mut Image, update: ImageUpdate, resolve: &impl Fn(u64) -> Option<String>) {
    if update.clear {
        *field = Image { cleared: true, url: None, text: None };
        return;
    }
    if update.reset {
        *field = Image::default();
        return;
    }
    if let Some(id) = update.asset_id {
        if let Some(url) = resolve(id) {
            field.url = Some(url);
            field.cleared = false;
        }
    }
    if let Some(text) = update.hover_text {
        apply_text(&mut field.text, Some(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(json: &str) -> String {
        format!("2026-11-29T17:45:00.000Z,300.0,abc,6 [FLog::CreatorOutput] [BloxstrapRPC] {json}")
    }
    const NO_IMAGES: fn(u64) -> Option<String> = |_| None;

    #[test]
    fn parses_set_rich_presence() {
        let u = parse_line(&line(r#"{"command":"SetRichPresence","data":{"details":"Gun Game","state":"12 kills","timeEnd":1800000000}}"#)).unwrap();
        assert_eq!(u.details.as_deref(), Some("Gun Game"));
        assert_eq!(u.time_end, Some(1_800_000_000));
    }

    #[test]
    fn ignores_other_lines_and_commands() {
        assert!(parse_line("[FLog::CreatorOutput] Client // Weapons IN 0.3").is_none());
        assert!(parse_line(&line(r#"{"command":"SetLaunchData","data":"x"}"#)).is_none());
        assert!(parse_line(&line("not json")).is_none());
        assert!(parse_line(r#"[FLog::Network] [BloxstrapRPC] {"command":"SetRichPresence","data":{}}"#).is_none());
    }

    #[test]
    fn merge_rules() {
        let mut d = LiveDetails::default();
        d.apply(SetRichPresence { details: Some("Gun Game".into()), state: Some("Round 3".into()), ..Default::default() }, NO_IMAGES);
        // Missing fields keep their value.
        d.apply(SetRichPresence { state: Some("Round 4".into()), ..Default::default() }, NO_IMAGES);
        assert_eq!(d.details.as_deref(), Some("Gun Game"));
        assert_eq!(d.state.as_deref(), Some("Round 4"));
        // Too long is ignored; <reset> restores the default.
        d.apply(SetRichPresence { details: Some("x".repeat(129)), state: Some("<reset>".into()), ..Default::default() }, NO_IMAGES);
        assert_eq!(d.details.as_deref(), Some("Gun Game"));
        assert_eq!(d.state, None);
    }

    #[test]
    fn timestamps_are_seconds_and_zero_clears() {
        let mut d = LiveDetails::default();
        d.apply(SetRichPresence { time_end: Some(1_800_000_000), ..Default::default() }, NO_IMAGES);
        assert_eq!(d.time_end, Stamp::At { ms: 1_800_000_000_000 });
        d.apply(SetRichPresence { time_end: Some(0), time_start: Some(0), ..Default::default() }, NO_IMAGES);
        assert_eq!(d.time_end, Stamp::Cleared);
        assert_eq!(d.time_start, Stamp::Cleared);
    }

    #[test]
    fn images_resolve_clear_and_reset() {
        let resolve = |id: u64| Some(format!("https://tr.rbxcdn.com/{id}"));
        let mut d = LiveDetails::default();
        d.apply(
            SetRichPresence { large_image: Some(ImageUpdate { asset_id: Some(7), hover_text: Some("Map: Dust".into()), ..Default::default() }), ..Default::default() },
            resolve,
        );
        assert_eq!(d.large_image.url.as_deref(), Some("https://tr.rbxcdn.com/7"));
        assert_eq!(d.large_image.text.as_deref(), Some("Map: Dust"));
        d.apply(SetRichPresence { large_image: Some(ImageUpdate { clear: true, ..Default::default() }), ..Default::default() }, resolve);
        assert!(d.large_image.cleared);
        d.apply(SetRichPresence { large_image: Some(ImageUpdate { reset: true, ..Default::default() }), ..Default::default() }, resolve);
        assert_eq!(d.large_image, Image::default());
    }
}
