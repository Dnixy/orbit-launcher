//! Game names and icons from Roblox's public web APIs, so the UI can show
//! "Adopt Me!" with its icon instead of a bare place ID.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use tauri::{AppHandle, Manager};

use crate::{error::Result, state::AppState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceDetails {
    pub place_id: u64,
    pub universe_id: u64,
    pub name: String,
    pub creator: Option<String>,
    pub icon_url: Option<String>,
    /// Wide 768×432 game thumbnail, used for the in-game theme.
    pub thumbnail_url: Option<String>,
}

#[derive(Deserialize)]
struct List<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Universe {
    universe_id: Option<u64>,
}

#[derive(Deserialize)]
struct Game {
    id: u64,
    name: String,
    creator: Option<Creator>,
}

#[derive(Deserialize)]
struct Creator {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UniverseThumbnails {
    universe_id: u64,
    thumbnails: Vec<Thumbnail>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Thumbnail {
    target_id: u64,
    image_url: Option<String>,
}

pub async fn fetch(place_ids: &[u64]) -> Result<Vec<PlaceDetails>> {
    let client = reqwest::Client::new();

    // place → universe (one request each; there is no batch endpoint).
    let mut universe_of = HashMap::new();
    for &place_id in place_ids {
        let url = format!("https://apis.roblox.com/universes/v1/places/{place_id}/universe");
        let universe: Universe = client.get(url).send().await?.error_for_status()?.json().await?;
        if let Some(id) = universe.universe_id {
            universe_of.insert(place_id, id);
        }
    }
    if universe_of.is_empty() {
        return Ok(Vec::new());
    }
    let ids = universe_of.values().map(u64::to_string).collect::<Vec<_>>().join(",");

    let games: List<Game> = client
        .get(format!("https://games.roblox.com/v1/games?universeIds={ids}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    // Icons are nice to have; don't fail the whole lookup without them.
    let icons: HashMap<u64, String> = async {
        let url = format!("https://thumbnails.roblox.com/v1/games/icons?universeIds={ids}&size=512x512&format=Png&isCircular=false");
        let list: List<Thumbnail> = client.get(url).send().await?.error_for_status()?.json().await?;
        Ok::<_, reqwest::Error>(list.data.into_iter().filter_map(|t| Some((t.target_id, t.image_url?))).collect())
    }
    .await
    .unwrap_or_default();

    let thumbnails: HashMap<u64, String> = async {
        let url = format!("https://thumbnails.roblox.com/v1/games/multiget/thumbnails?universeIds={ids}&countPerUniverse=1&defaults=true&size=768x432&format=Png&isCircular=false");
        let list: List<UniverseThumbnails> = client.get(url).send().await?.error_for_status()?.json().await?;
        Ok::<_, reqwest::Error>(
            list.data
                .into_iter()
                .filter_map(|u| Some((u.universe_id, u.thumbnails.into_iter().next()?.image_url?)))
                .collect(),
        )
    }
    .await
    .unwrap_or_default();

    let games: HashMap<u64, Game> = games.data.into_iter().map(|g| (g.id, g)).collect();
    Ok(universe_of
        .into_iter()
        .filter_map(|(place_id, universe_id)| {
            let game = games.get(&universe_id)?;
            Some(PlaceDetails {
                place_id,
                universe_id,
                name: game.name.clone(),
                creator: game.creator.as_ref().map(|c| c.name.clone()),
                icon_url: icons.get(&universe_id).cloned(),
                thumbnail_url: thumbnails.get(&universe_id).cloned(),
            })
        })
        .collect())
}

/// Like `fetch`, but remembers results for the rest of the session.
pub async fn cached(app: &AppHandle, place_ids: Vec<u64>) -> Result<Vec<PlaceDetails>> {
    let state = app.state::<AppState>();
    let missing: Vec<u64> = {
        let cache = state.places.lock().unwrap();
        place_ids.iter().copied().filter(|id| !cache.contains_key(id)).collect()
    };
    if !missing.is_empty() {
        let fetched = fetch(&missing).await?;
        let mut cache = state.places.lock().unwrap();
        for details in fetched {
            cache.insert(details.place_id, details);
        }
    }
    let cache = state.places.lock().unwrap();
    Ok(place_ids.iter().filter_map(|id| cache.get(id).cloned()).collect())
}

/// Live numbers for a game, from Roblox's public APIs.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStats {
    pub playing: u64,
    pub visits: u64,
    pub favorites: u64,
    pub up_votes: u64,
    pub down_votes: u64,
    pub max_players: u64,
    pub genre: Option<String>,
    /// ISO date of the game's last update.
    pub updated: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GameStatsRaw {
    playing: Option<u64>,
    visits: Option<u64>,
    favorited_count: Option<u64>,
    max_players: Option<u64>,
    genre: Option<String>,
    // Roblox writes these two in snake_case, unlike its other fields.
    #[serde(rename = "genre_l2")]
    genre_l2: Option<String>,
    #[serde(rename = "genre_l1")]
    genre_l1: Option<String>,
    updated: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Votes {
    up_votes: u64,
    down_votes: u64,
}

pub async fn stats(universe_id: u64) -> Result<GameStats> {
    let client = reqwest::Client::new();
    let games: List<GameStatsRaw> = client
        .get(format!("https://games.roblox.com/v1/games?universeIds={universe_id}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let g = games.data.into_iter().next().ok_or_else(|| crate::error::Error::Other("Roblox didn't return this game".into()))?;
    let votes: Option<Votes> = async {
        let list: List<Votes> = client
            .get(format!("https://games.roblox.com/v1/games/votes?universeIds={universe_id}"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok::<_, reqwest::Error>(list.data.into_iter().next())
    }
    .await
    .ok()
    .flatten();
    Ok(GameStats {
        playing: g.playing.unwrap_or(0),
        visits: g.visits.unwrap_or(0),
        favorites: g.favorited_count.unwrap_or(0),
        up_votes: votes.as_ref().map_or(0, |v| v.up_votes),
        down_votes: votes.as_ref().map_or(0, |v| v.down_votes),
        max_players: g.max_players.unwrap_or(0),
        // Most specific genre Roblox gives.
        genre: g.genre_l2.or(g.genre_l1).or(g.genre).filter(|s| !s.is_empty() && s != "All"),
        updated: g.updated,
    })
}

/// Your server, from the public server list.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    pub playing: u64,
    pub max_players: u64,
    pub ping: Option<u64>,
    pub fps: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerPage {
    data: Vec<ServerRaw>,
    next_page_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerRaw {
    id: String,
    playing: Option<u64>,
    max_players: Option<u64>,
    ping: Option<u64>,
    fps: Option<f64>,
}

/// Look for `job_id` in the first few pages of public servers. Huge games
/// have thousands of servers, so this gives up after `max_pages` (None).
pub async fn find_server(place_id: u64, job_id: &str, max_pages: usize) -> Result<Option<ServerInfo>> {
    let client = reqwest::Client::new();
    let mut cursor: Option<String> = None;
    for _ in 0..max_pages {
        let mut url = format!("https://games.roblox.com/v1/games/{place_id}/servers/Public?limit=100");
        if let Some(c) = &cursor {
            url.push_str("&cursor=");
            url.push_str(c);
        }
        let page: ServerPage = client.get(url).send().await?.error_for_status()?.json().await?;
        if let Some(s) = page.data.into_iter().find(|s| s.id.eq_ignore_ascii_case(job_id)) {
            return Ok(Some(ServerInfo {
                playing: s.playing.unwrap_or(0),
                max_players: s.max_players.unwrap_or(0),
                ping: s.ping,
                fps: s.fps,
            }));
        }
        match page.next_page_cursor {
            Some(c) => cursor = Some(c),
            None => break,
        }
    }
    Ok(None)
}

/// Image URL for a Roblox asset (used by games' live-details messages).
pub async fn asset_image(asset_id: u64) -> Option<String> {
    let url = format!("https://thumbnails.roblox.com/v1/assets?assetIds={asset_id}&returnPolicy=PlaceHolder&size=512x512&format=Png&isCircular=false");
    let list: List<Thumbnail> = reqwest::get(url).await.ok()?.error_for_status().ok()?.json().await.ok()?;
    list.data.into_iter().next()?.image_url
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real Roblox APIs. Run with: cargo test -- --ignored manual_game_stats --nocapture
    #[test]
    #[ignore]
    fn manual_game_stats() {
        tauri::async_runtime::block_on(async {
            // Arsenal
            let details = fetch(&[286090429]).await.unwrap().pop().unwrap();
            assert_eq!(details.universe_id, 111958650);
            assert!(details.thumbnail_url.is_some());
            let stats = stats(details.universe_id).await.unwrap();
            println!("{stats:?}");
            assert!(stats.visits > 1_000_000_000 && stats.max_players > 0 && stats.up_votes > 0);
            assert_ne!(stats.genre.as_deref(), Some("Fighting"), "should use the specific genre");

            // Take a real server from the first page, then find it again.
            #[derive(Deserialize)]
            struct Page {
                data: Vec<ServerRaw>,
            }
            let page: Page = reqwest::get("https://games.roblox.com/v1/games/286090429/servers/Public?limit=100")
                .await.unwrap().json().await.unwrap();
            let id = page.data[0].id.clone();
            let found = find_server(286090429, &id, 5).await.unwrap();
            println!("server {id}: {found:?}");
            assert!(found.is_some_and(|s| s.max_players > 0));
            assert!(find_server(286090429, "00000000-0000-0000-0000-000000000000", 1).await.unwrap().is_none());

            assert!(asset_image(1818).await.is_some_and(|u| u.starts_with("https://")));
        });
    }
}
