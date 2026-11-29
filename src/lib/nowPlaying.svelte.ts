import { api, emptyLive, onCurrentGame, onLiveDetails } from "./api";
import { accentFromImage } from "./gameTheme";
import { loadPlaces, places } from "./places.svelte";
import { applyAppearance } from "./settings.svelte";
import type { CurrentGame, GameStats, LiveDetails, ServerInfo } from "./types";

/** The game you're in, and the accent colour taken from its thumbnail. */
export const nowPlaying = $state({
  game: null as CurrentGame | null,
  accent: null as string | null,
  /** What the game itself reports (round, mode…), if it supports that. */
  live: emptyLive() as LiveDetails,
  stats: null as GameStats | null,
  /** Your server, from the public server list. */
  server: null as ServerInfo | null,
  /** found · not-found (not in the first pages) · unavailable (Roblox refused, e.g. rate limit) */
  serverStatus: "unknown" as "unknown" | "found" | "not-found" | "unavailable",
});

/** True when the game reported anything at all. */
export const hasLive = () => {
  const l = nowPlaying.live;
  return Boolean(l.details || l.state || l.timeEnd.kind === "at");
};

let statsTimer: ReturnType<typeof setInterval> | null = null;
let lastServerCheck = 0;
// The server list is rate limited and a search is up to 5 requests, so it
// runs on join and then every 3 minutes; stats (2 requests) every minute.
const SERVER_EVERY_MS = 3 * 60_000;

async function refreshStats(forceServer = false) {
  const game = nowPlaying.game;
  if (!game) return;
  const checkServer = Boolean(game.jobId) && (forceServer || Date.now() - lastServerCheck > SERVER_EVERY_MS);
  const [stats, server] = await Promise.all([
    api.gameStats(game.placeId).catch(() => null),
    checkServer ? api.serverInfo(game.placeId, game.jobId!).then((s) => ({ ok: true as const, s }), () => ({ ok: false as const })) : null,
  ]);
  if (nowPlaying.game?.placeId !== game.placeId) return;
  if (stats) nowPlaying.stats = stats;
  if (server) {
    lastServerCheck = Date.now();
    if (!server.ok) nowPlaying.serverStatus = nowPlaying.server ? "found" : "unavailable"; // keep the last number
    else if (server.s) Object.assign(nowPlaying, { server: server.s, serverStatus: "found" });
    else Object.assign(nowPlaying, { server: null, serverStatus: "not-found" });
  }
}

export const currentPlace = () => (nowPlaying.game ? places[nowPlaying.game.placeId] : undefined);

/** Backdrop image for the in-game theme. */
export const currentBackdrop = () => {
  const p = currentPlace();
  return p?.thumbnailUrl ?? p?.iconUrl ?? null;
};

async function update(game: CurrentGame | null) {
  const changed = game?.placeId !== nowPlaying.game?.placeId;
  const serverChanged = game?.jobId !== nowPlaying.game?.jobId;
  nowPlaying.game = game;
  if (serverChanged && !changed) void refreshStats(true); // teleport inside the same game
  if (!changed) return;
  nowPlaying.accent = null;
  nowPlaying.stats = null;
  nowPlaying.server = null;
  nowPlaying.serverStatus = "unknown";
  applyAppearance();
  if (statsTimer) clearInterval(statsTimer);
  statsTimer = null;
  if (!game) return;
  void refreshStats(true);
  statsTimer = setInterval(() => refreshStats(), 60_000);

  await loadPlaces([game.placeId]);
  const p = places[game.placeId];
  for (const url of [p?.thumbnailUrl, p?.iconUrl]) {
    if (!url) continue;
    const accent = await accentFromImage(url).catch(() => null);
    if (nowPlaying.game?.placeId !== game.placeId) return; // left meanwhile
    if (accent) {
      nowPlaying.accent = accent;
      applyAppearance();
      return;
    }
  }
}

/** Call once from the app shell. */
export function listenForGame() {
  api.currentGame().then(update);
  api.liveDetails().then((d) => (nowPlaying.live = d));
  const offs = [onCurrentGame(update), onLiveDetails((d) => (nowPlaying.live = d))];
  return () => {
    offs.forEach((p) => p.then((fn) => fn()));
    if (statsTimer) clearInterval(statsTimer);
  };
}
