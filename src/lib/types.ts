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
  /** Tint Orbit with the colours of the game you're playing. */
  matchGameTheme: boolean;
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
  universeId: number;
  name: string;
  creator: string | null;
  iconUrl: string | null;
  /** Wide 768×432 thumbnail. */
  thumbnailUrl: string | null;
}

export interface CurrentGame {
  placeId: number;
  jobId: string | null;
  startedAt: number;
}

export interface Presence {
  inGame: boolean;
  details: string;
  state: string;
  detailsUrl: string | null;
  /** Image URL, or a Discord art asset key like "orbit". Null when the game removed it. */
  largeImage: string | null;
  largeText: string;
  smallImage: string | null;
  smallText: string | null;
  startedAt: number | null;
  /** Countdown end, e.g. a game's round timer. */
  endsAt: number | null;
  buttons: { label: string; url: string }[];
}

export interface DiscordStatus {
  configured: boolean;
  enabled: boolean;
  connected: boolean;
  presence: Presence | null;
}

/** A timestamp a game controls: Orbit's default, removed, or a set time. */
export type Stamp = { kind: "default" } | { kind: "cleared" } | { kind: "at"; ms: number };

export interface LiveImage {
  cleared: boolean;
  url: string | null;
  text: string | null;
}

/** What the current game reports about itself (Bloxstrap's message format). */
export interface LiveDetails {
  details: string | null;
  state: string | null;
  timeStart: Stamp;
  timeEnd: Stamp;
  smallImage: LiveImage;
  largeImage: LiveImage;
}

export interface GameStats {
  playing: number;
  visits: number;
  favorites: number;
  upVotes: number;
  downVotes: number;
  maxPlayers: number;
  genre: string | null;
  updated: string | null;
}

export interface ServerInfo {
  playing: number;
  maxPlayers: number;
  ping: number | null;
  fps: number | null;
}

/** One stretch of play in one place, from saved history. */
export interface Session {
  placeId: number;
  jobId: string | null;
  serverIp: string | null;
  start: number;
  end: number;
  ongoing: boolean;
  /** Came from teleporting, not a fresh launch. */
  teleport: boolean;
}

/** FastFlags and mods for particular games. */
export interface Profile {
  id: string;
  name: string;
  placeIds: number[];
  /** Layered on top of your global FastFlags. */
  flags: FastFlags;
  /** Mods to use instead of the global selection; null = same as global. */
  mods: string[] | null;
}
