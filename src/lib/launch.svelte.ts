import { api, onLaunchError, onLaunchProfile, onLaunchProgress } from "./api";
import type { LaunchStep } from "./types";

export const launch = $state({
  open: false,
  busy: false,
  step: null as LaunchStep | null,
  error: null as string | null,
  /** True when this launch had to update Roblox first. */
  updated: false,
  /** Per-game profile this launch uses, if any. */
  profile: null as string | null,
});

// The backend finishes in milliseconds; pace the steps so people can read them.
const STEP_MS = 280;
let queue: LaunchStep[] = [];
let timer: ReturnType<typeof setTimeout> | null = null;

function show(step: LaunchStep) {
  queue.push(step);
  if (!timer) drain();
}

function drain() {
  const next = queue.shift();
  if (!next) {
    timer = null;
    return;
  }
  launch.open = true;
  launch.step = next;
  if (next === "updating") launch.updated = true;
  if (next === "done") {
    launch.busy = false;
    setTimeout(() => {
      if (launch.step === "done" && !launch.error) launch.open = false;
    }, 1800);
  }
  timer = setTimeout(drain, STEP_MS);
}

export async function play(url?: string) {
  if (launch.busy) return;
  Object.assign(launch, { open: true, busy: true, step: null, error: null, updated: false, profile: null });
  queue = [];
  try {
    await api.launch(url);
  } catch (e) {
    launch.error = String(e);
    launch.busy = false;
  }
}

/** Call once from the app shell. */
export function listenForLaunches() {
  const offs = [
    onLaunchProgress(show),
    onLaunchProfile((name) => (launch.profile = name)),
    onLaunchError((message) => Object.assign(launch, { open: true, busy: false, error: message })),
  ];
  return () => offs.forEach((p) => p.then((off) => off()));
}
