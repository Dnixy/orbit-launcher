// "Roblox Wrapped": play statistics from saved sessions, in local time.
import type { Session } from "./types";

export type Range = "week" | "month" | "year" | "all";

const DAY = 86_400_000;

export interface GameTotal {
  placeId: number;
  ms: number;
  sessions: number;
  last: number;
}

export interface Bucket {
  label: string;
  /** Tooltip, e.g. "Sat 28 Nov". */
  title: string;
  ms: number;
}

export interface PlayStats {
  totalMs: number;
  sessions: number;
  games: number;
  /** Change vs the previous period of the same length (null for "all"). */
  vsPrevious: number | null;
  top: GameTotal[];
  longest: Session | null;
  currentStreak: number;
  bestStreak: number;
  busiestWeekday: string | null;
  favouriteTime: string | null;
  chart: Bucket[];
}

const startOfDay = (t: number) => {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
};

/** Start of the range, or 0 for all time. */
export function rangeStart(range: Range, now = Date.now()): number {
  const today = startOfDay(now);
  if (range === "week") return today - 6 * DAY;
  if (range === "month") return today - 29 * DAY;
  if (range === "year") return new Date(new Date(now).getFullYear(), 0, 1).getTime();
  return 0;
}

const length = (s: Session) => Math.max(0, s.end - s.start);
const dayKey = (t: number) => new Date(t).toDateString();

export function computeStats(all: Session[], range: Range, now = Date.now()): PlayStats {
  const from = rangeStart(range, now);
  const inRange = all.filter((s) => s.start >= from);

  // Teleports continue a session rather than starting a new one.
  const sessions = inRange.filter((s) => !s.teleport).length;
  const totalMs = inRange.reduce((n, s) => n + length(s), 0);

  let vsPrevious: number | null = null;
  if (range !== "all") {
    const span = now - from;
    const prev = all.filter((s) => s.start >= from - span && s.start < from).reduce((n, s) => n + length(s), 0);
    vsPrevious = prev > 0 ? (totalMs - prev) / prev : null;
  }

  const byGame = new Map<number, GameTotal>();
  for (const s of inRange) {
    const g = byGame.get(s.placeId) ?? { placeId: s.placeId, ms: 0, sessions: 0, last: 0 };
    g.ms += length(s);
    if (!s.teleport) g.sessions++;
    g.last = Math.max(g.last, s.end);
    byGame.set(s.placeId, g);
  }
  const top = [...byGame.values()].sort((a, b) => b.ms - a.ms);

  const longest = inRange.reduce<Session | null>((best, s) => (!best || length(s) > length(best) ? s : best), null);

  // Streaks use every day played, not just this range.
  const days = new Set(all.map((s) => dayKey(s.start)));
  let currentStreak = 0;
  for (let d = startOfDay(now); days.has(dayKey(d)); d -= DAY) currentStreak++;
  if (!currentStreak) for (let d = startOfDay(now) - DAY; days.has(dayKey(d)); d -= DAY) currentStreak++; // yesterday still counts
  let bestStreak = 0;
  let run = 0;
  let prev: number | null = null;
  for (const d of [...days].map((k) => new Date(k).getTime()).sort((a, b) => a - b)) {
    run = prev !== null && Math.round((d - prev) / DAY) === 1 ? run + 1 : 1;
    bestStreak = Math.max(bestStreak, run);
    prev = d;
  }

  const weekdays = new Array(7).fill(0);
  const hours = new Array(24).fill(0);
  for (const s of inRange) {
    weekdays[new Date(s.start).getDay()] += length(s);
    hours[new Date(s.start).getHours()] += length(s);
  }
  const busiest = weekdays.indexOf(Math.max(...weekdays));
  const busiestWeekday = totalMs ? new Date(2024, 0, 7 + busiest).toLocaleDateString(undefined, { weekday: "long" }) : null;
  const parts: [string, number[]][] = [
    ["Mornings", [5, 6, 7, 8, 9, 10, 11]],
    ["Afternoons", [12, 13, 14, 15, 16]],
    ["Evenings", [17, 18, 19, 20, 21]],
    ["Late nights", [22, 23, 0, 1, 2, 3, 4]],
  ];
  const favouriteTime = totalMs ? parts.map(([n, hs]) => [n, hs.reduce((a, h) => a + hours[h], 0)] as const).sort((a, b) => b[1] - a[1])[0][0] : null;

  return {
    totalMs,
    sessions,
    games: byGame.size,
    vsPrevious,
    top,
    longest,
    currentStreak,
    bestStreak,
    busiestWeekday,
    favouriteTime,
    chart: buildChart(inRange, range, from, now, all),
  };
}

function buildChart(sessions: Session[], range: Range, from: number, now: number, all: Session[]): Bucket[] {
  if (range === "week" || range === "month") {
    const n = range === "week" ? 7 : 30;
    const buckets: Bucket[] = Array.from({ length: n }, (_, i) => {
      const d = new Date(from + i * DAY);
      return {
        label: range === "week" ? d.toLocaleDateString(undefined, { weekday: "narrow" }) : i % 5 === 0 ? String(d.getDate()) : "",
        title: d.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" }),
        ms: 0,
      };
    });
    for (const s of sessions) {
      const i = Math.floor((startOfDay(s.start) - from) / DAY);
      if (buckets[i]) buckets[i].ms += length(s);
    }
    return buckets;
  }
  // Year and all time: one bar per month.
  const first = range === "year" ? new Date(from) : new Date(all[0]?.start ?? now);
  const months: Bucket[] = [];
  const index = new Map<string, Bucket>();
  for (let d = new Date(first.getFullYear(), first.getMonth(), 1); d.getTime() <= now; d = new Date(d.getFullYear(), d.getMonth() + 1, 1)) {
    const b = { label: d.toLocaleDateString(undefined, { month: "narrow" }), title: d.toLocaleDateString(undefined, { month: "long", year: "numeric" }), ms: 0 };
    months.push(b);
    index.set(`${d.getFullYear()}-${d.getMonth()}`, b);
  }
  for (const s of sessions) {
    const d = new Date(s.start);
    const b = index.get(`${d.getFullYear()}-${d.getMonth()}`);
    if (b) b.ms += length(s);
  }
  return months;
}

/** 4h 12m · 38m · 45s */
export function formatDuration(ms: number): string {
  const m = Math.round(ms / 60_000);
  if (m < 1) return `${Math.round(ms / 1000)}s`;
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  return m % 60 ? `${h}h ${m % 60}m` : `${h}h`;
}
