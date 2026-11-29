//! Discord Rich Presence over Discord's local IPC socket (no network, no
//! token). A background thread owns the connection: it reconnects when
//! Discord restarts and turns game activity into a presence card.

use std::{
    sync::{
        mpsc::{self, RecvTimeoutError, Sender},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use discord_rich_presence::{
    activity::{Activity, ActivityType, Assets, Button, StatusDisplayType, Timestamps},
    DiscordIpc, DiscordIpcClient,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::roblox::{
    activity::now_ms,
    games,
    rpc::{LiveDetails, Stamp},
};

/// Your Discord application's ID (discord.com/developers → Applications).
/// The application's name is the "Playing …" title on the card, so name it
/// "Roblox". Upload the Orbit logo as a Rich Presence art asset named "orbit".
/// Override at build time with ORBIT_DISCORD_CLIENT_ID=… (application IDs are public).
pub const CLIENT_ID: &str = match option_env!("ORBIT_DISCORD_CLIENT_ID") {
    Some(id) => id,
    None => "1576650720323698698",
};

/// Art asset key of the Orbit logo in the Discord application.
const LOGO: &str = "orbit";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PresenceButton {
    pub label: String,
    pub url: String,
}

/// What the card shows. Also sent to the UI for the live preview.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Presence {
    pub in_game: bool,
    pub details: String,
    pub state: String,
    pub details_url: Option<String>,
    /// An image URL or an art asset key; None when the game removed it.
    pub large_image: Option<String>,
    pub large_text: String,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
    pub started_at: Option<u64>,
    /// Countdown end (a game's round timer).
    pub ends_at: Option<u64>,
    pub buttons: Vec<PresenceButton>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordStatus {
    /// False when no Discord application ID was built in.
    pub configured: bool,
    pub enabled: bool,
    pub connected: bool,
    pub presence: Option<Presence>,
}

pub enum Msg {
    Settings { enabled: bool, allow_join: bool },
    Joined { place_id: u64, job_id: Option<String>, at: u64 },
    Left,
    /// Live details the game reported (roblox::rpc).
    Details(LiveDetails),
}

pub struct DiscordHandle {
    tx: Sender<Msg>,
    status: Mutex<DiscordStatus>,
}

impl DiscordHandle {
    pub fn send(&self, msg: Msg) {
        let _ = self.tx.send(msg);
    }

    pub fn status(&self) -> DiscordStatus {
        self.status.lock().unwrap().clone()
    }
}

struct Game {
    place_id: u64,
    job_id: Option<String>,
    at: u64,
    details: Option<games::PlaceDetails>,
    live: LiveDetails,
}

/// Start the presence thread. Returns the handle to manage in Tauri state.
pub fn spawn(app: AppHandle, enabled: bool, allow_join: bool) -> DiscordHandle {
    let (tx, rx) = mpsc::channel::<Msg>();
    let thread_app = app.clone();
    thread::spawn(move || {
        let app = thread_app;
        let mut enabled = enabled;
        let mut allow_join = allow_join;
        let mut game: Option<Game> = None;
        let launcher_opened = now_ms();
        let mut client: Option<DiscordIpcClient> = None;
        // What Discord is showing, and when we last told it.
        let mut sent: Option<Option<Presence>> = None;
        let mut sent_at = Instant::now();

        loop {
            match rx.recv_timeout(Duration::from_secs(10)) {
                Ok(Msg::Settings { enabled: e, allow_join: j }) => (enabled, allow_join) = (e, j),
                Ok(Msg::Joined { place_id, job_id, at }) => {
                    // Teleports inside the same game keep the timer running.
                    let at = match &game {
                        Some(g) if g.place_id == place_id => g.at,
                        _ => at,
                    };
                    let details = tauri::async_runtime::block_on(games::cached(&app, vec![place_id]))
                        .ok()
                        .and_then(|mut d| d.pop());
                    game = Some(Game { place_id, job_id, at, details, live: LiveDetails::default() });
                }
                Ok(Msg::Left) => game = None,
                Ok(Msg::Details(live)) => {
                    if let Some(g) = game.as_mut() {
                        g.live = live;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }

            let wanted = (enabled && !CLIENT_ID.is_empty()).then(|| build(game.as_ref(), allow_join, launcher_opened));

            if wanted.is_some() && client.is_none() {
                let mut c = DiscordIpcClient::new(CLIENT_ID);
                if c.connect().is_ok() {
                    client = Some(c);
                    sent = None;
                }
            }
            if let Some(c) = client.as_mut() {
                // Re-send once a minute too: that's how a closed Discord is noticed.
                let stale = sent_at.elapsed() > Duration::from_secs(60);
                if sent.as_ref() != Some(&wanted) || stale {
                    let result = match &wanted {
                        Some(p) => c.set_activity(to_activity(p)),
                        None => c.clear_activity(),
                    };
                    match result {
                        Ok(()) => {
                            sent = Some(wanted.clone());
                            sent_at = Instant::now();
                        }
                        Err(_) => {
                            let _ = c.close();
                            client = None;
                            sent = None;
                        }
                    }
                }
                if wanted.is_none() {
                    if let Some(mut c) = client.take() {
                        let _ = c.close();
                    }
                }
            }

            let status = DiscordStatus {
                configured: !CLIENT_ID.is_empty(),
                enabled,
                connected: client.is_some(),
                presence: wanted,
            };
            if let Some(handle) = tauri::Manager::try_state::<DiscordHandle>(&app) {
                *handle.status.lock().unwrap() = status.clone();
            }
            let _ = app.emit("discord://status", status);
        }
    });

    DiscordHandle {
        tx,
        status: Mutex::new(DiscordStatus { configured: !CLIENT_ID.is_empty(), enabled, connected: false, presence: None }),
    }
}

/// Discord rejects fields over 128 characters.
fn clip(s: &str) -> String {
    s.chars().take(128).collect()
}

fn build(game: Option<&Game>, allow_join: bool, launcher_opened: u64) -> Presence {
    let Some(g) = game else {
        return Presence {
            in_game: false,
            details: "In the launcher".into(),
            state: "Picking a game".into(),
            details_url: None,
            large_image: Some(LOGO.into()),
            large_text: "Orbit".into(),
            small_image: None,
            small_text: None,
            started_at: Some(launcher_opened),
            ends_at: None,
            buttons: Vec::new(),
        };
    };

    let page = format!("https://www.roblox.com/games/{}", g.place_id);
    let name = g.details.as_ref().map(|d| d.name.clone()).unwrap_or_else(|| "a Roblox game".into());
    let mut buttons = vec![PresenceButton { label: "View game".into(), url: page.clone() }];
    if allow_join {
        if let Some(job) = &g.job_id {
            buttons.push(PresenceButton {
                label: "Join server".into(),
                url: format!("https://www.roblox.com/games/start?placeId={}&gameInstanceId={job}", g.place_id),
            });
        }
    }
    let default_state = match g.details.as_ref().and_then(|d| d.creator.as_deref()) {
        Some(creator) => format!("by {creator}"),
        None => "In a game".into(),
    };
    let live = &g.live;
    // The game's own details win; Discord needs at least 2 characters.
    let text = |value: &Option<String>, fallback: &str| {
        clip(value.as_deref().filter(|v| v.trim().chars().count() >= 2).unwrap_or(fallback))
    };
    let stamp = |s: Stamp, default: Option<u64>| match s {
        Stamp::Default => default,
        Stamp::Cleared => None,
        Stamp::At { ms } => Some(ms),
    };
    let game_icon = g.details.as_ref().and_then(|d| d.icon_url.clone()).unwrap_or_else(|| LOGO.into());
    let (large_image, large_text) = if live.large_image.cleared {
        (None, clip(&name))
    } else {
        (Some(live.large_image.url.clone().unwrap_or(game_icon)), text(&live.large_image.text, &name))
    };
    let (small_image, small_text) = if live.small_image.cleared {
        (None, None)
    } else {
        (
            Some(live.small_image.url.clone().unwrap_or_else(|| LOGO.into())),
            Some(text(&live.small_image.text, "Launched with Orbit")),
        )
    };
    Presence {
        in_game: true,
        // With live details, the game name moves to the image hover text.
        details: text(&live.details, &name),
        state: text(&live.state, &default_state),
        details_url: Some(page),
        large_image,
        large_text,
        small_image,
        small_text,
        started_at: stamp(live.time_start, Some(g.at)),
        ends_at: stamp(live.time_end, None),
        buttons,
    }
}

fn to_activity(p: &Presence) -> Activity<'_> {
    let mut activity = Activity::new()
        .activity_type(ActivityType::Playing)
        // In a game the member list reads "Playing Adopt Me!", not "Playing Roblox".
        .status_display_type(if p.in_game { StatusDisplayType::Details } else { StatusDisplayType::Name })
        .details(p.details.as_str())
        .state(p.state.as_str());
    if let Some(large) = &p.large_image {
        let mut assets = Assets::new().large_image(large.as_str()).large_text(p.large_text.as_str());
        if let Some(url) = &p.details_url {
            assets = assets.large_url(url.as_str());
        }
        if let (Some(image), Some(text)) = (&p.small_image, &p.small_text) {
            assets = assets.small_image(image.as_str()).small_text(text.as_str());
        }
        activity = activity.assets(assets);
    }
    let mut stamps = Timestamps::new();
    if let Some(start) = p.started_at {
        stamps = stamps.start(start as i64);
    }
    if let Some(end) = p.ends_at {
        stamps = stamps.end(end as i64);
    }
    if p.started_at.is_some() || p.ends_at.is_some() {
        activity = activity.timestamps(stamps);
    }
    if let Some(url) = &p.details_url {
        activity = activity.details_url(url.as_str());
    }
    if !p.buttons.is_empty() {
        activity = activity.buttons(p.buttons.iter().map(|b| Button::new(b.label.as_str(), b.url.as_str())).collect());
    }
    activity
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(job: Option<&str>) -> Game {
        Game {
            place_id: 920587237,
            job_id: job.map(String::from),
            at: 1_000,
            live: LiveDetails::default(),
            details: Some(games::PlaceDetails {
                place_id: 920587237,
                universe_id: 383310974,
                name: "Adopt Me!".into(),
                creator: Some("Uplift Games".into()),
                icon_url: Some("https://tr.rbxcdn.com/icon.png".into()),
                thumbnail_url: None,
            }),
        }
    }

    #[test]
    fn in_game_card() {
        let p = build(Some(&game(Some("abc"))), false, 0);
        assert_eq!(p.details, "Adopt Me!");
        assert_eq!(p.state, "by Uplift Games");
        assert_eq!(p.large_image.as_deref(), Some("https://tr.rbxcdn.com/icon.png"));
        assert_eq!(p.started_at, Some(1_000));
        assert_eq!(p.buttons.len(), 1, "no join button unless allowed");
    }

    #[test]
    fn join_button_when_allowed() {
        let p = build(Some(&game(Some("abc"))), true, 0);
        assert_eq!(p.buttons[1].url, "https://www.roblox.com/games/start?placeId=920587237&gameInstanceId=abc");
    }

    #[test]
    fn game_reported_details_win() {
        let mut g = game(None);
        g.live = LiveDetails {
            details: Some("Gun Game".into()),
            state: Some("12 kills".into()),
            time_end: Stamp::At { ms: 9_000 },
            ..Default::default()
        };
        let p = build(Some(&g), false, 0);
        assert_eq!(p.details, "Gun Game");
        assert_eq!(p.state, "12 kills");
        assert_eq!(p.large_text, "Adopt Me!", "game name moves to the image hover text");
        assert_eq!(p.ends_at, Some(9_000));
        assert_eq!(p.started_at, Some(1_000));

        g.live.large_image.cleared = true;
        g.live.state = Some("x".into()); // too short for Discord: falls back
        let p = build(Some(&g), false, 0);
        assert_eq!(p.large_image, None);
        assert_eq!(p.state, "by Uplift Games");
    }

    #[test]
    fn idle_card_uses_logo() {
        let p = build(None, true, 5);
        assert!(!p.in_game);
        assert_eq!(p.large_image.as_deref(), Some("orbit"));
        assert!(p.buttons.is_empty());
    }

    /// Shows a sample in-game card on your real Discord profile for 20 seconds.
    /// ORBIT_DISCORD_CLIENT_ID=… cargo test -- --ignored manual_discord --nocapture
    #[test]
    #[ignore]
    fn manual_discord() {
        let id = std::env::var("ORBIT_DISCORD_CLIENT_ID").unwrap_or_else(|_| CLIENT_ID.to_string());
        let mut client = DiscordIpcClient::new(&id);
        client.connect().expect("couldn't reach Discord; is it running?");
        let mut g = game(Some("abc"));
        g.at = now_ms();
        // Real name, creator and icon from Roblox's API.
        g.details = tauri::async_runtime::block_on(games::fetch(&[g.place_id])).unwrap().pop();
        println!("showing {:?}", g.details);
        let presence = build(Some(&g), true, 0);
        client.set_activity(to_activity(&presence)).unwrap();
        println!("check your Discord profile now");
        let secs = std::env::var("ORBIT_DISCORD_TEST_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
        std::thread::sleep(Duration::from_secs(secs));
        client.clear_activity().unwrap();
        client.close().unwrap();
    }
}
