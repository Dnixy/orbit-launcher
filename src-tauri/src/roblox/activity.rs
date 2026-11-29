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
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use super::{
    games,
    rpc::{self, LiveDetails, SetRichPresence},
};
use crate::{
    discord::{DiscordHandle, Msg},
    history, platform,
    state::{AppState, CurrentGame},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Joining,
    Joined,
    Left,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// Parse a log line. The time comes from the line itself
/// ("2026-11-29T17:40:56.308Z,…"), so old logs get their real times.
pub fn parse_line(line: &str) -> Option<ActivityEvent> {
    let at = line_time(line).unwrap_or_else(now_ms);
    let event = |kind, place_id, job_id, server_ip| ActivityEvent { kind, place_id, job_id, server_ip, at };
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

/// Unix ms from the ISO timestamp that starts every Roblox log line.
pub fn line_time(line: &str) -> Option<u64> {
    let t = line.get(..24)?.as_bytes();
    if t[4] != b'-' || t[10] != b'T' || t[23] != b'Z' {
        return None;
    }
    let num = |a: usize, b: usize| std::str::from_utf8(&t[a..b]).ok()?.parse::<i64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, s, ms) = (num(11, 13)?, num(14, 16)?, num(17, 19)?, num(20, 23)?);
    // Days since 1970-01-01 (Howard Hinnant's days_from_civil).
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * ((mo + 9) % 12) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from(((days * 24 + h) * 60 + mi) * 60_000 + s * 1000 + ms).ok()
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Save an event, keep it in memory, react to it, and tell the UI.
pub fn record(app: &AppHandle, event: ActivityEvent) {
    let state = app.state::<AppState>();
    state.record_event(event.clone());
    match (event.kind, event.place_id) {
        (Kind::Joining, Some(place_id)) => {
            app.state::<DiscordHandle>().send(Msg::Joined { place_id, job_id: event.job_id.clone(), at: event.at });
            state.set_current_game(app, Some(CurrentGame { place_id, job_id: event.job_id.clone(), started_at: event.at }));
            // A new server starts with nothing reported.
            state.set_live_details(app, LiveDetails::default());
        }
        (Kind::Left, _) => {
            app.state::<DiscordHandle>().send(Msg::Left);
            state.set_current_game(app, None);
            state.set_live_details(app, LiveDetails::default());
        }
        _ => {}
    }
    let _ = app.emit("roblox://activity", event);
}

/// Record a "left" if the last thing seen was a join (Roblox quit or crashed
/// without writing one).
pub fn close_open_session(app: &AppHandle, at: u64) {
    let last = app.state::<AppState>().activity.lock().unwrap().last().map(|e| e.kind);
    if last == Some(Kind::Joining) {
        record(app, ActivityEvent { kind: Kind::Left, place_id: None, job_id: None, server_ip: None, at });
    }
}

/// Import old logs, then poll the newest log once a second.
pub fn spawn_watcher(app: AppHandle) {
    let Some(dir) = platform::current().logs_dir() else { return };
    thread::spawn(move || {
        let state = app.state::<AppState>();
        let mut imported = history::Imported::load(state.imported_logs_path());
        let logs = history::player_logs(&dir);
        let newest = logs.last().cloned();
        // A log Roblox is still writing is read live, from its first line.
        let live = newest.clone().filter(|n| platform::current().is_roblox_running() && !imported.contains(n));

        let mut backfill = Vec::new();
        for log in &logs {
            if Some(log) != live.as_ref() && !imported.contains(log) {
                backfill.extend(history::read_log(log));
                imported.mark(log);
            }
        }
        state.add_history(backfill);

        // (file, bytes already read, last line time seen)
        let mut current: Option<(PathBuf, u64)> = match (&live, &newest) {
            (Some(l), _) => {
                imported.mark(l);
                Some((l.clone(), 0))
            }
            (None, Some(n)) => Some((n.clone(), fs::metadata(n).map(|m| m.len()).unwrap_or(0))),
            (None, None) => None,
        };
        let mut last_time: Option<u64> = None;
        let mut pending = String::new();
        loop {
            thread::sleep(Duration::from_secs(1));
            let Some(newest) = newest_log(&dir) else { continue };
            if current.as_ref().map_or(true, |(path, _)| *path != newest) {
                // The previous log is finished: close a session it left open.
                if let Some(t) = last_time.take() {
                    close_open_session(&app, t);
                }
                imported.mark(&newest);
                current = Some((newest, 0));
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
                if let Some(t) = line_time(&line) {
                    last_time = Some(t);
                }
                if let Some(update) = rpc::parse_line(&line) {
                    apply_live_details(&app, update);
                    continue;
                }
                if let Some(event) = parse_line(&line) {
                    record(&app, event);
                }
            }
        }
    });
}

fn newest_log(dir: &Path) -> Option<PathBuf> {
    history::player_logs(dir).pop()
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
    fn reads_time_from_line() {
        assert_eq!(line_time("1970-01-01T00:00:00.000Z,0"), Some(0));
        assert_eq!(line_time("2026-11-29T17:40:56.308Z,3.3,abc"), Some(1_795_974_056_308));
        assert_eq!(line_time("2024-02-29T12:00:00.000Z,"), Some(1_709_208_000_000)); // leap day
        assert_eq!(line_time("[FLog::Output] no time"), None);
    }

    #[test]
    fn ignores_unrelated_lines() {
        assert!(parse_line("[FLog::Output] Settings loaded").is_none());
    }
}
