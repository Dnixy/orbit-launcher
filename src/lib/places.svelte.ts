import { api } from "./api";
import type { PlaceDetails } from "./types";

/** Game names and icons, keyed by place ID. Shared by every page. */
export const places = $state<Record<number, PlaceDetails>>({});
const pending = new Set<number>();

export async function loadPlaces(ids: (number | null)[]) {
  const wanted = [...new Set(ids)].filter((id): id is number => id != null && !(id in places) && !pending.has(id));
  if (wanted.length === 0) return;
  wanted.forEach((id) => pending.add(id));
  try {
    for (const d of await api.placeDetails(wanted)) places[d.placeId] = d;
  } catch (e) {
    console.warn("place lookup failed", e);
  } finally {
    wanted.forEach((id) => pending.delete(id));
  }
}

/** Deep link that joins a specific server (or any server without a job ID). */
export function joinUrl(placeId: number, jobId?: string | null) {
  const job = jobId && jobId !== "mock" ? `&gameInstanceId=${jobId}` : "";
  return `roblox://experiences/start?placeId=${placeId}${job}`;
}
