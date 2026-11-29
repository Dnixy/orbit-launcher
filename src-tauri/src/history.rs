//! Game history kept on disk, so it survives restarts.
//!
//! - `history.jsonl`: one ActivityEvent per line, appended as they happen.
//! - `imported-logs.json`: Roblox log files already read, so nothing is
//!   counted twice. On startup, logs Roblox left on the computer from before
//!   Orbit was installed are imported too.

use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::roblox::activity::{self, ActivityEvent, Kind};

pub fn load(path: &Path) -> Vec<ActivityEvent> {
    let mut events: Vec<ActivityEvent> = fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    events.sort_by_key(|e| e.at);
    events
}

pub fn append(path: &Path, events: &[ActivityEvent]) -> std::io::Result<()> {
    if events.is_empty() {
        return Ok(());
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    for e in events {
        writeln!(file, "{}", serde_json::to_string(e).unwrap_or_default())?;
    }
    Ok(())
}

/// Log file names already imported.
pub struct Imported {
    path: PathBuf,
    names: BTreeSet<String>,
}

impl Imported {
    pub fn load(path: PathBuf) -> Self {
        let names = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { path, names }
    }

    pub fn contains(&self, log: &Path) -> bool {
        self.names.contains(&file_name(log))
    }

    pub fn mark(&mut self, log: &Path) {
        if self.names.insert(file_name(log)) {
            let _ = fs::write(&self.path, serde_json::to_string(&self.names).unwrap_or_default());
        }
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Player logs in `dir`, oldest first (crash-handler logs skipped).
pub fn player_logs(dir: &Path) -> Vec<PathBuf> {
    let mut logs: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = file_name(p);
            n.ends_with(".log") && n.contains("_Player_") && !n.contains("CrashHandler")
        })
        .collect();
    logs.sort_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    logs
}

/// Events in one finished log. A session the log never closes ends at the
/// log's last timestamp (Roblox was quit or crashed).
pub fn read_log(path: &Path) -> Vec<ActivityEvent> {
    let text = String::from_utf8_lossy(&fs::read(path).unwrap_or_default()).into_owned();
    let mut events: Vec<ActivityEvent> = text.lines().filter_map(activity::parse_line).collect();
    if events.last().is_some_and(|e| e.kind == Kind::Joining) {
        if let Some(end) = text.lines().rev().find_map(activity::line_time) {
            events.push(ActivityEvent { kind: Kind::Left, place_id: None, job_id: None, server_ip: None, at: end });
        }
    }
    events
}

/// One stretch of play in one place.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub server_ip: Option<String>,
    pub start: u64,
    pub end: u64,
    /// Still playing.
    pub ongoing: bool,
    /// Started by teleporting from another place, not by launching.
    pub teleport: bool,
}

/// Turn events into sessions. A join ends at the next join (teleport) or
/// leave. An unfinished session counts up to `now` only if it's the game
/// being played right now; otherwise its end is unknown and it's dropped.
pub fn sessions(events: &[ActivityEvent], now: u64, playing: Option<u64>) -> Vec<Session> {
    let mut sorted: Vec<&ActivityEvent> = events.iter().collect();
    sorted.sort_by_key(|e| e.at);
    let mut out = Vec::new();
    let mut open: Option<Session> = None;
    for e in sorted {
        match (e.kind, e.place_id) {
            (Kind::Joining, Some(place_id)) => {
                let teleport = open.is_some();
                if let Some(mut s) = open.take() {
                    s.end = e.at;
                    out.push(s);
                }
                open = Some(Session {
                    place_id,
                    job_id: e.job_id.clone(),
                    server_ip: e.server_ip.clone(),
                    start: e.at,
                    end: e.at,
                    ongoing: false,
                    teleport,
                });
            }
            (Kind::Left, _) => {
                if let Some(mut s) = open.take() {
                    s.end = e.at;
                    out.push(s);
                }
            }
            _ => {}
        }
    }
    if let Some(mut s) = open {
        if playing == Some(s.place_id) {
            s.end = now.max(s.start);
            s.ongoing = true;
            out.push(s);
        }
    }
    out.retain(|s| s.end > s.start);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: Kind, place: Option<u64>, at: u64) -> ActivityEvent {
        ActivityEvent { kind, place_id: place, job_id: None, server_ip: None, at }
    }

    #[test]
    fn builds_sessions() {
        let events = vec![
            ev(Kind::Joining, Some(1), 1_000),
            ev(Kind::Joining, Some(2), 61_000), // teleport
            ev(Kind::Left, None, 121_000),
            ev(Kind::Joining, Some(3), 200_000), // never closed, not playing
        ];
        let s = sessions(&events, 500_000, None);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].place_id, s[0].end - s[0].start, s[0].teleport), (1, 60_000, false));
        assert_eq!((s[1].place_id, s[1].end - s[1].start, s[1].teleport), (2, 60_000, true));

        let s = sessions(&events, 500_000, Some(3));
        assert_eq!(s.len(), 3);
        assert!(s[2].ongoing && s[2].end == 500_000);
    }

    #[test]
    fn closes_unfinished_log_at_last_line() {
        let dir = std::env::temp_dir().join(format!("orbit-hist-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let log = dir.join("0.1_20261129T174051Z_Player_a1e27_last.log");
        fs::write(
            &log,
            "2026-11-29T17:40:56.308Z,0.1,a,6 [FLog::Output] ! Joining game '7d97dd2f-512c-4454-ab70-f12eb971f60c' place 286090429 at 10.37.5.159\n\
             2026-11-29T17:49:06.592Z,493.5,a,6 [FLog::Output] something else\n",
        )
        .unwrap();
        let events = read_log(&log);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].at, 1_795_974_056_308);
        assert_eq!(events[1].kind, Kind::Left);
        assert_eq!(events[1].at - events[0].at, 490_284);

        let mut imported = Imported::load(dir.join("imported.json"));
        assert!(!imported.contains(&log));
        imported.mark(&log);
        assert!(Imported::load(dir.join("imported.json")).contains(&log));
        fs::remove_dir_all(&dir).unwrap();
    }
}
