import { api } from "./api";
import type { Profile } from "./types";

/** Shared list of profiles; edits save themselves shortly after. */
export const profileStore = $state<{ list: Profile[]; loaded: boolean }>({ list: [], loaded: false });

let timer: ReturnType<typeof setTimeout> | null = null;

export async function loadProfiles() {
  profileStore.list = await api.profiles();
  profileStore.loaded = true;
}

export function saveSoon() {
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => void api.saveProfiles($state.snapshot(profileStore.list)), 400);
}

export const profileFor = (placeId: number) => profileStore.list.find((p) => p.placeIds.includes(placeId));

/** Accepts a game link (roblox.com/games/123/…), a launch link, or a bare ID. */
export function parseGameId(input: string): number | null {
  const t = input.trim();
  const m = t.match(/^(\d{3,})$/) ?? t.match(/games\/(\d+)/i) ?? t.match(/placeId(?:=|%3D)(\d+)/i);
  return m ? Number(m[1]) : null;
}
