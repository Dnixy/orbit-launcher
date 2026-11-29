import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActivityEvent,
  DiscordStatus,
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
  discord: { configured: true, enabled: true, connected: true, presence: { inGame: false, details: "In the launcher", state: "Picking a game", detailsUrl: null, largeImage: "orbit", largeText: "Orbit", smallImage: null, smallText: null, startedAt: Date.now() - 84_000, buttons: [] } } as DiscordStatus,
  status: { platform: "macos", launcherVersion: "0.1.0-dev", install: { path: "/Applications/Roblox.app", executable: "/Applications/Roblox.app/Contents/MacOS/RobloxPlayer", versionHash: "version-old", managed: true } } satisfies Status,
  settings: { discordRpc: true, discordAllowJoin: false, fastFlagsEnabled: true, modsEnabled: true, afterLaunch: "background", autoUpdate: true, disabledMods: [], theme: "system", accent: "#6d8bff" } as Settings,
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
  discordStatus: () => call<DiscordStatus>("get_discord_status", undefined, () => mock.discord),
  installRoblox: () => call<RobloxInstall>("install_roblox", undefined, () => mockInstall()),
  placeDetails: (placeIds: number[]) =>
    call<PlaceDetails[]>("get_place_details", { placeIds }, () =>
      placeIds.map((placeId, i) => ({ placeId, name: ["Pet Simulator", "Obby Tower", "Racing League"][i % 3], creator: "Mock Studio", iconUrl: null })),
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
