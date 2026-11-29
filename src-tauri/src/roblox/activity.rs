//! Follows Roblox's newest log file and turns known lines into events.
//! It only reads files on disk; it never touches the running game.

use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::LazyLock,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use regex::Regex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::{
    games,
    rpc::{self, LiveDetails, SetRichPresence},
};
use crate::{
    discord::{DiscordHandle, Msg},
    platform,
    state::{AppState, CurrentGame},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Joining,
    Joined,
    Left,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub kind: Kind,
    pub place_id: Option<u64>,
    pub job_id: Option<String>,
    pub server_ip: Option<String>,
    pub at: u64,
}

// Log formats change with Roblox updates; keep these patterns in one place.
static JOINING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"! Joining game '([0-9a-f-]{36})' place (\d+) at ([0-9.]+)").unwrap());
static JOINED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"serverId: ([0-9.]+)\|\d+").unwrap());
const LEFT: &str = "Time to disconnect replication data";

pub fn parse_line(line: &str) -> Option<ActivityEvent> {
    let event = |kind, place_id, job_id, server_ip| ActivityEvent { kind, place_id, job_id, server_ip, at: now_ms() };
    if let Some(c) = JOINING.captures(line) {
        return Some(event(Kind::Joining, c[2].parse().ok(), Some(c[1].to_string()), Some(c[3].to_string())));
    }
    if let Some(c) = JOINED.captures(line) {
        return Some(event(Kind::Joined, None, None, Some(c[1].to_string())));
    }
    if line.contains(LEFT) {
        return Some(event(Kind::Left, None, None, None));
    }
    None
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn newest_log(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".log") && name.contains("Player")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH))
        .map(|e| e.path())
}

/// Poll the logs folder once a second and emit `roblox://activity` events.
pub fn spawn_watcher(app: AppHandle) {
    let Some(dir) = platform::current().logs_dir() else { return };
    thread::spawn(move || {
        // (file, bytes already read). Start at the end of whatever log exists
        // at startup so an old session isn't replayed.
        let mut current: Option<(PathBuf, u64)> = None;
        let mut pending = String::new();
        loop {
            thread::sleep(Duration::from_secs(1));
            let Some(newest) = newest_log(&dir) else { continue };
            if current.as_ref().map_or(true, |(path, _)| *path != newest) {
                let start = match current {
                    None => fs::metadata(&newest).map(|m| m.len()).unwrap_or(0),
                    Some(_) => 0,
                };
                current = Some((newest, start));
                pending.clear();
            }
            let Some((path, offset)) = current.as_mut() else { continue };
            let Ok(mut file) = File::open(&*path) else { continue };
            let len = file.metadata().map(|m| m.len()).unwrap_or(0);
            if len < *offset {
                *offset = 0; // file was truncated
            }
            if len == *offset || file.seek(SeekFrom::Start(*offset)).is_err() {
                continue;
            }
            let mut buf = Vec::new();
            if file.read_to_end(&mut buf).is_err() {
                continue;
            }
            *offset += buf.len() as u64;
            pending.push_str(&String::from_utf8_lossy(&buf));

            while let Some(end) = pending.find('\n') {
                let line: String = pending.drain(..=end).collect();
                if let Some(update) = rpc::parse_line(&line) {
                    apply_live_details(&app, update);
                    continue;
                }
                if let Some(event) = parse_line(&line) {
                    app.state::<AppState>().activity.lock().unwrap().push(event.clone());
                    let state = app.state::<AppState>();
                    match (event.kind, event.place_id) {
                        (Kind::Joining, Some(place_id)) => {
                            app.state::<DiscordHandle>().send(Msg::Joined {
                                place_id,
                                job_id: event.job_id.clone(),
                                at: event.at,
                            });
                            state.set_current_game(
                                &app,
                                Some(CurrentGame { place_id, job_id: event.job_id.clone(), started_at: event.at }),
                            );
                            // A new server starts with nothing reported.
                            state.set_live_details(&app, LiveDetails::default());
                        }
                        (Kind::Left, _) => {
                            app.state::<DiscordHandle>().send(Msg::Left);
                            state.set_current_game(&app, None);
                            state.set_live_details(&app, LiveDetails::default());
                        }
                        _ => {}
                    }
                    let _ = app.emit("roblox://activity", event);
                }
            }
        }
    });
}

/// A game reported live details: merge them, resolve images, and pass them on.
fn apply_live_details(app: &AppHandle, update: SetRichPresence) {
    let state = app.state::<AppState>();
    let resolve = |asset_id: u64| {
        if let Some(url) = state.asset_images.lock().unwrap().get(&asset_id) {
            return Some(url.clone());
        }
        let url = tauri::async_runtime::block_on(games::asset_image(asset_id))?;
        state.asset_images.lock().unwrap().insert(asset_id, url.clone());
        Some(url)
    };
    let mut details = state.live_details();
    details.apply(update, resolve);
    state.set_live_details(app, details.clone());
    app.state::<DiscordHandle>().send(Msg::Details(details));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_join_line() {
        let line = "2026-01-01T00:00:00.000Z,0.0,abc,6 [FLog::Output] ! Joining game '0a1b2c3d-0000-4000-8000-123456789abc' place 1818 at 10.0.0.5";
        let e = parse_line(line).unwrap();
        assert_eq!(e.kind, Kind::Joining);
        assert_eq!(e.place_id, Some(1818));
        assert_eq!(e.server_ip.as_deref(), Some("10.0.0.5"));
    }

    #[test]
    fn ignores_unrelated_lines() {
        assert!(parse_line("[FLog::Output] Settings loaded").is_none());
    }
}
