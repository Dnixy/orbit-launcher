import { api, onInstallProgress } from "./api";
import type { InstallProgress } from "./types";

/** Roblox install/update state, shared by Home, Behaviour and the launch dialog. */
export const installer = $state({
  running: false,
  progress: null as InstallProgress | null,
  error: null as string | null,
  /** Bumped after every finished install so pages re-read the status. */
  generation: 0,
});

export async function installRoblox() {
  if (installer.running) return;
  Object.assign(installer, { running: true, error: null, progress: { stage: "checking", done: 0, total: 0, detail: null } });
  try {
    await api.installRoblox();
    installer.generation++;
  } catch (e) {
    installer.error = String(e);
  } finally {
    installer.running = false;
  }
}

/** Call once from the app shell. Also catches installs started by a launch. */
export function listenForInstalls() {
  const off = onInstallProgress((p) => {
    installer.progress = p;
    if (p.stage === "done") installer.generation++;
  });
  return () => void off.then((fn) => fn());
}

export function formatBytes(n: number) {
  if (n < 1e6) return `${Math.round(n / 1e3)} KB`;
  return `${(n / 1e6).toFixed(n < 1e8 ? 1 : 0)} MB`;
}

export function describe(p: InstallProgress | null) {
  if (!p || p.stage === "checking") return "Checking for the latest version…";
  if (p.stage === "downloading") return `Downloading ${formatBytes(p.done)} of ${formatBytes(p.total)}`;
  if (p.stage === "installing") return `Installing${p.detail ? ` ${p.detail}` : ""}…`;
  return "Installed";
}

export const percent = (p: InstallProgress | null) => (p && p.total ? Math.min(100, (p.done / p.total) * 100) : 0);
