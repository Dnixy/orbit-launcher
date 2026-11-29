// Mirrors the serde types in src-tauri/src. Keep the two in sync.

export type Platform = "windows" | "macos" | "unsupported";

export interface RobloxInstall {
  /** Version folder (Windows) or Roblox.app bundle (macOS). */
  path: string;
  executable: string;
  /** Version hash like "version-abc123", when it can be determined. */
  versionHash: string | null;
  /** Installed by Orbit (so Orbit can update it). */
  managed: boolean;
}

export interface Status {
  platform: Platform;
  install: RobloxInstall | null;
  launcherVersion: string;
}

export interface VersionInfo {
  version: string;
  clientVersionUpload: string;
}

export interface Settings {
  discordRpc: boolean;
  discordAllowJoin: boolean;
  fastFlagsEnabled: boolean;
  modsEnabled: boolean;
  /** What Orbit does once Roblox has started. */
  afterLaunch: AfterLaunch;
  autoUpdate: boolean;
  disabledMods: string[];
  theme: Theme;
  /** Hex colour, e.g. "#6d8bff". */
  accent: string;
}

export type AfterLaunch = "background" | "open" | "quit";

export type Theme = "system" | "dark" | "light";

export type LaunchStep = "updating" | "flags" | "mods" | "starting" | "done";

export interface InstallProgress {
  stage: "checking" | "downloading" | "installing" | "done";
  done: number;
  total: number;
  detail: string | null;
}

export type FlagValue = string | number | boolean;
export type FastFlags = Record<string, FlagValue>;

export interface ModInfo {
  name: string;
  path: string;
  fileCount: number;
  enabled: boolean;
}

export type ActivityKind = "joining" | "joined" | "left";

export interface ActivityEvent {
  kind: ActivityKind;
  placeId: number | null;
  jobId: string | null;
  serverIp: string | null;
  /** Unix ms when the launcher saw the line. */
  at: number;
}

export interface PlaceDetails {
  placeId: number;
  name: string;
  creator: string | null;
  iconUrl: string | null;
}

export interface Presence {
  inGame: boolean;
  details: string;
  state: string;
  detailsUrl: string | null;
  /** Image URL, or a Discord art asset key like "orbit". */
  largeImage: string;
  largeText: string;
  smallImage: string | null;
  smallText: string | null;
  startedAt: number;
  buttons: { label: string; url: string }[];
}

export interface DiscordStatus {
  configured: boolean;
  enabled: boolean;
  connected: boolean;
  presence: Presence | null;
}
