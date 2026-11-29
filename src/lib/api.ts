import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActivityEvent,
  CurrentGame,
  DiscordStatus,
  GameStats,
  LiveDetails,
  Profile,
  ServerInfo,
  Session,
  FastFlags,
  InstallProgress,
  RobloxInstall,
  LaunchStep,
  PlaceDetails,
  ModInfo,
  Settings,
  Status,
  VersionInfo,
} from "./types";

/** True inside the Tauri window; false in a plain browser (`npm run dev`). */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

// ---- Browser mocks so the UI can be developed without the Rust side ----
const mock = {
  currentGame: null as CurrentGame | null,
  discord: { configured: true, enabled: true, connected: true, presence: { inGame: false, details: "In the launcher", state: "Picking a game", detailsUrl: null, largeImage: "orbit", largeText: "Orbit", smallImage: null, smallText: null, startedAt: Date.now() - 84_000, endsAt: null, buttons: [] } } as DiscordStatus,
  status: { platform: "macos", launcherVersion: "0.1.0-dev", install: { path: "/Applications/Roblox.app", executable: "/Applications/Roblox.app/Contents/MacOS/RobloxPlayer", versionHash: "version-old", managed: true } } satisfies Status,
  settings: { discordRpc: true, discordAllowJoin: false, fastFlagsEnabled: true, modsEnabled: true, afterLaunch: "background", autoUpdate: true, disabledMods: [], theme: "system", matchGameTheme: true, accent: "#6d8bff" } as Settings,
  flags: { DFIntTaskSchedulerTargetFps: 144, FFlagDebugGraphicsPreferVulkan: false } as FastFlags,
  mods: [
    { name: "Custom Font", path: "~/mods/Custom Font", fileCount: 3, enabled: true },
    { name: "Old Death Sound", path: "~/mods/Old Death Sound", fileCount: 1, enabled: false },
  ] as ModInfo[],
  activity: [
    { kind: "joining", placeId: 920587237, jobId: "mock", serverIp: "128.116.0.12", at: Date.now() - 3_600_000 },
    { kind: "left", placeId: null, jobId: null, serverIp: null, at: Date.now() - 2_400_000 },
    { kind: "joining", placeId: 2753915549, jobId: "mock", serverIp: "128.116.44.3", at: Date.now() - 600_000 },
  ] as ActivityEvent[],
};

async function call<T>(cmd: string, args?: Record<string, unknown>, fallback?: () => T | Promise<T>): Promise<T> {
  if (inTauri) return invoke<T>(cmd, args);
  console.info(`[mock] ${cmd}`, args ?? "");
  return structuredClone(fallback ? await fallback() : (undefined as T));
}

export const api = {
  status: () => call<Status>("get_status", undefined, () => mock.status),
  latestVersion: () =>
    call<VersionInfo>("latest_version", undefined, () => ({ version: "0.000.0.0000000", clientVersionUpload: "version-mock" })),
  launch: (url?: string) => call<void>("launch_roblox", { url: url ?? null }, () => void mockLaunch()),

  getSettings: () => call<Settings>("get_settings", undefined, () => mock.settings),
  saveSettings: (settings: Settings) =>
    call<void>("save_settings", { settings }, () => void (mock.settings = settings)),

  getFastFlags: () => call<FastFlags>("get_fast_flags", undefined, () => mock.flags),
  saveFastFlags: (flags: FastFlags) =>
    call<void>("save_fast_flags", { flags }, () => void (mock.flags = flags)),

  listMods: () => call<ModInfo[]>("list_mods", undefined, () => mock.mods),
  setModEnabled: (name: string, enabled: boolean) =>
    call<void>("set_mod_enabled", { name, enabled }, () => {
      const m = mock.mods.find((m) => m.name === name);
      if (m) m.enabled = enabled;
    }),
  openModsFolder: () => call<void>("open_mods_folder"),

  activityHistory: () => call<ActivityEvent[]>("get_activity_history", undefined, () => mock.activity),
  registerHandler: () => call<void>("register_protocol_handler"),
  profiles: () => call<Profile[]>("get_profiles", undefined, () => mockProfiles),
  saveProfiles: (profiles: Profile[]) => call<void>("save_profiles", { profiles }, () => void (mockProfiles = profiles)),
  sessions: () => call<Session[]>("get_sessions", undefined, () => mockSessions()),
  liveDetails: () => call<LiveDetails>("get_live_details", undefined, () => mockLive),
  gameStats: (placeId: number) =>
    call<GameStats>("get_game_stats", { placeId }, () => ({
      playing: 3628, visits: 6_338_286_589, favorites: 11_530_549, upVotes: 5_132_101, downVotes: 666_773, maxPlayers: 16, genre: "Deathmatch Shooter", updated: "2026-11-23T00:06:06Z",
    })),
  serverInfo: (placeId: number, jobId: string) =>
    call<ServerInfo | null>("get_server_info", { placeId, jobId }, () => ({ playing: 11, maxPlayers: 16, ping: 37, fps: 59.9 })),
  currentGame: () => call<CurrentGame | null>("get_current_game", undefined, () => mock.currentGame),
  discordStatus: () => call<DiscordStatus>("get_discord_status", undefined, () => mock.discord),
  installRoblox: () => call<RobloxInstall>("install_roblox", undefined, () => mockInstall()),
  placeDetails: (placeIds: number[]) =>
    call<PlaceDetails[]>("get_place_details", { placeIds }, () =>
      placeIds.map(
        (placeId) =>
          mockGames[placeId] ?? { placeId, universeId: 0, name: mockNames[placeId] ?? `Mock game ${placeId}`, creator: "Mock Studio", iconUrl: null, thumbnailUrl: null },
      ),
    ),
};

/** Subscribe to live activity parsed from Roblox's logs. */
export async function onActivity(cb: (e: ActivityEvent) => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen<ActivityEvent>("roblox://activity", (e) => cb(e.payload));
}

const mockProgress = new Set<(s: LaunchStep) => void>();
function mockLaunch() {
  const steps: LaunchStep[] = ["flags", "mods", "starting", "done"];
  steps.forEach((step, i) => setTimeout(() => mockProgress.forEach((cb) => cb(step)), 250 * i));
}

/** Progress while Orbit prepares and starts Roblox. */
export async function onLaunchProgress(cb: (step: LaunchStep) => void): Promise<UnlistenFn> {
  if (!inTauri) {
    mockProgress.add(cb);
    return () => mockProgress.delete(cb);
  }
  return listen<LaunchStep>("launch://progress", (e) => cb(e.payload));
}

/** Errors from launches Orbit started on its own (website links). */
export async function onLaunchError(cb: (message: string) => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen<string>("launch-error", (e) => cb(e.payload));
}

const mockInstallListeners = new Set<(p: InstallProgress) => void>();
async function mockInstall(): Promise<RobloxInstall> {
  const total = 210_000_000;
  for (let done = 0; done <= total; done += 10_500_000) {
    await new Promise((r) => setTimeout(r, 80));
    mockInstallListeners.forEach((cb) => cb({ stage: "downloading", done, total, detail: "RobloxApp.zip" }));
  }
  mockInstallListeners.forEach((cb) => cb({ stage: "done", done: total, total, detail: null }));
  mock.status.install.versionHash = "version-mock";
  return mock.status.install;
}

/** Download progress while Roblox installs or updates. */
export async function onInstallProgress(cb: (p: InstallProgress) => void): Promise<UnlistenFn> {
  if (!inTauri) {
    mockInstallListeners.add(cb);
    return () => mockInstallListeners.delete(cb);
  }
  return listen<InstallProgress>("install://progress", (e) => cb(e.payload));
}

/** Connection and card updates from the Discord presence thread. */
export async function onDiscordStatus(cb: (s: DiscordStatus) => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen<DiscordStatus>("discord://status", (e) => cb(e.payload));
}

/** Fires when you join, switch or leave a game. */
export async function onCurrentGame(cb: (g: CurrentGame | null) => void): Promise<UnlistenFn> {
  if (!inTauri) {
    mockGameListeners.add(cb);
    return () => mockGameListeners.delete(cb);
  }
  return listen<CurrentGame | null>("game://current", (e) => cb(e.payload));
}

/** Live details as the current game reports them. */
export async function onLiveDetails(cb: (d: LiveDetails) => void): Promise<UnlistenFn> {
  if (!inTauri) {
    mockLiveListeners.add(cb);
    return () => mockLiveListeners.delete(cb);
  }
  return listen<LiveDetails>("game://details", (e) => cb(e.payload));
}

export const emptyLive = (): LiveDetails => ({
  details: null,
  state: null,
  timeStart: { kind: "default" },
  timeEnd: { kind: "default" },
  smallImage: { cleared: false, url: null, text: null },
  largeImage: { cleared: false, url: null, text: null },
});
let mockLive = emptyLive();
let mockProfiles: Profile[] = [
  { id: "mock-1", name: "Competitive", placeIds: [286090429], flags: { DFIntTaskSchedulerTargetFps: 240 }, mods: [] },
];

/** Which profile a launch is using (sent before FastFlags are written). */
export async function onLaunchProfile(cb: (name: string) => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen<string>("launch://profile", (e) => cb(e.payload));
}
const mockLiveListeners = new Set<(d: LiveDetails) => void>();

// Browser preview only: real Roblox image URLs (their CDN allows cross-origin reads).
const mockGames: Record<number, PlaceDetails> = {
  920587237: {
    placeId: 920587237,
    universeId: 383310974,
    name: "Adopt Me!",
    creator: "Uplift Games",
    iconUrl: "https://tr.rbxcdn.com/180DAY-1a37a7571350d45f22ae0b2f220e0e6f/512/512/Image/Png/noFilter",
    thumbnailUrl: "https://tr.rbxcdn.com/180DAY-d4ed2f3db5d82bab32013b42dd60cea8/768/432/Image/Png/noFilter",
  },
};
const mockNames: Record<number, string> = {
  286090429: "Arsenal",
  189707: "Natural Disaster Survival",
  2753915549: "Blox Fruits",
  606849621: "Jailbreak",
};
const mockGameListeners = new Set<(g: CurrentGame | null) => void>();
if (!inTauri && typeof window !== "undefined") {
  // In the browser console: __orbitMock.play() / __orbitMock.stop()
  (window as unknown as { __orbitMock: object }).__orbitMock = {
    play(placeId = 920587237) {
      mock.currentGame = { placeId, jobId: "mock-job", startedAt: Date.now() - 754_000 };
      mockGameListeners.forEach((cb) => cb(mock.currentGame));
    },
    /** Pretend the game reported live details, e.g. a round. */
    details(details = "Gun Game", state = "Round 3 · 12 kills", secondsLeft = 151) {
      mockLive = { ...emptyLive(), details, state, timeEnd: { kind: "at", ms: Date.now() + secondsLeft * 1000 } };
      mockLiveListeners.forEach((cb) => cb(mockLive));
    },
    stop() {
      mock.currentGame = null;
      mockLive = emptyLive();
      mockLiveListeners.forEach((cb) => cb(mockLive));
      mockGameListeners.forEach((cb) => cb(null));
    },
  };
}

/** Browser preview: ~60 days of plausible play, the same every reload. */
function mockSessions(): Session[] {
  const places = [920587237, 286090429, 189707, 2753915549, 606849621];
  const out: Session[] = [];
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const day = 86_400_000;
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  for (let d = 60; d >= 0; d--) {
    if (rand() < 0.3) continue; // days off
    const sessions = 1 + Math.floor(rand() * 3);
    for (let i = 0; i < sessions; i++) {
      const start = today.getTime() - d * day + (16 + rand() * 6) * 3_600_000;
      const minutes = 5 + rand() * (rand() < 0.2 ? 150 : 50);
      const placeId = places[Math.floor(Math.pow(rand(), 1.6) * places.length)];
      if (start > Date.now()) continue;
      out.push({ placeId, jobId: null, serverIp: null, start, end: Math.min(Date.now(), start + minutes * 60_000), ongoing: false, teleport: false });
    }
  }
  return out.sort((a, b) => a.start - b.start);
}
