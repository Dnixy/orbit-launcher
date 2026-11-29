import { api } from "./api";
import { nowPlaying } from "./nowPlaying.svelte";
import type { Settings } from "./types";

/** One shared copy of the settings for every page. */
export const store = $state<{ settings: Settings | null }>({ settings: null });

export async function loadSettings() {
  store.settings = await api.getSettings();
  applyAppearance();
}

/** Change one or more settings and persist them. */
export async function updateSettings(patch: Partial<Settings>) {
  if (!store.settings) return;
  Object.assign(store.settings, patch);
  applyAppearance();
  await api.saveSettings($state.snapshot(store.settings));
}

export function applyAppearance() {
  const s = store.settings;
  if (!s) return;
  const root = document.documentElement;
  // While you're in a game, its colour wins over the chosen accent.
  const gameAccent = s.matchGameTheme ? nowPlaying.accent : null;
  const accent = gameAccent ?? s.accent;
  root.dataset.theme = s.theme;
  root.dataset.inGame = String(Boolean(gameAccent));
  root.style.setProperty("--color-accent", accent);
  root.style.setProperty("--color-accent-fg", readableOn(accent));
}

/** Black or white text, whichever reads better on the accent colour. */
function readableOn(hex: string): string {
  const n = parseInt(hex.replace("#", ""), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance > 0.4 ? "#0b0d12" : "#ffffff";
}
