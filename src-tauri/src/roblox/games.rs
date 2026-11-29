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
    pub name: String,
    pub creator: Option<String>,
    pub icon_url: Option<String>,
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

    let games: HashMap<u64, Game> = games.data.into_iter().map(|g| (g.id, g)).collect();
    Ok(universe_of
        .into_iter()
        .filter_map(|(place_id, universe_id)| {
            let game = games.get(&universe_id)?;
            Some(PlaceDetails {
                place_id,
                name: game.name.clone(),
                creator: game.creator.as_ref().map(|c| c.name.clone()),
                icon_url: icons.get(&universe_id).cloned(),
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
