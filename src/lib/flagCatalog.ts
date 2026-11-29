// FastFlags that Roblox still honours, as plain-language settings.
//
// Since late 2025 the Roblox client only reads Fast Flags on its official
// allowlist and silently ignores the rest (no action is taken against users).
// Source: https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569
// (18 flags; checked November 2026, last edited by Roblox October 2025).
//
// Descriptions draw on community testing collected in
// github.com/Dantezz025/Roblox-Fast-Flags (MIT). Flags from that list that
// give an unfair advantage (desync, noclip, fake lag, network ownership…) are
// deliberately left out, and are ignored by Roblox anyway.

import type { FastFlags } from "./types";

export const ALLOWLIST_URL = "https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569";

export const ALLOWLIST = new Set([
  // Geometry
  "DFIntCSGLevelOfDetailSwitchingDistance",
  "DFIntCSGLevelOfDetailSwitchingDistanceL12",
  "DFIntCSGLevelOfDetailSwitchingDistanceL23",
  "DFIntCSGLevelOfDetailSwitchingDistanceL34",
  // Rendering
  "FFlagHandleAltEnterFullscreenManually",
  "DFFlagTextureQualityOverrideEnabled",
  "DFIntTextureQualityOverride",
  "FIntDebugForceMSAASamples",
  "DFFlagDisableDPIScale",
  "FFlagDebugGraphicsPreferD3D11",
  "FFlagDebugSkyGray",
  "DFFlagDebugPauseVoxelizer",
  "DFIntDebugFRMQualityLevelOverride",
  "FIntFRMMaxGrassDistance",
  "FIntFRMMinGrassDistance",
  "FFlagDebugGraphicsPreferVulkan",
  "FFlagDebugGraphicsPreferOpenGL",
  // User interface
  "FIntGrassMovementReducedMotionFactor",
]);

export const isAllowed = (name: string) => ALLOWLIST.has(name.trim());

export interface Choice {
  label: string;
  /** Flags to set; null removes all of the setting's flags (Roblox's default). */
  set: FastFlags | null;
}

export interface Setting {
  id: string;
  title: string;
  description: string;
  group: "Performance" | "Graphics" | "Display";
  /** Only does something on this OS. */
  only?: "windows";
  /** Every flag this setting controls. */
  flags: string[];
  choices: Choice[];
}

// Values are strings, the way Roblox's own settings file stores them.
const LOD = ["DFIntCSGLevelOfDetailSwitchingDistance", "DFIntCSGLevelOfDetailSwitchingDistanceL12", "DFIntCSGLevelOfDetailSwitchingDistanceL23", "DFIntCSGLevelOfDetailSwitchingDistanceL34"];
const lod = (a: number, b: number, c: number, d: number): FastFlags => Object.fromEntries(LOD.map((f, i) => [f, String([a, b, c, d][i])]));

export const SETTINGS: Setting[] = [
  {
    id: "quality",
    group: "Performance",
    title: "Graphics quality level",
    description: "Locks Roblox's graphics quality instead of letting it adjust. Lower numbers run faster.",
    flags: ["DFIntDebugFRMQualityLevelOverride"],
    choices: [
      { label: "Roblox decides", set: null },
      ...[1, 3, 6, 10].map((n) => ({ label: n === 1 ? "Level 1 (lowest)" : `Level ${n}`, set: { DFIntDebugFRMQualityLevelOverride: String(n) } })),
    ],
  },
  {
    id: "meshes",
    group: "Performance",
    title: "Mesh detail",
    description: "How far away meshes switch to simpler versions. Lower detail means more FPS in big maps.",
    flags: LOD,
    choices: [
      { label: "Roblox default", set: null },
      { label: "Reduced", set: lod(250, 500, 750, 1000) },
      { label: "Lowest", set: lod(0, 0, 0, 0) },
    ],
  },
  {
    id: "lighting",
    group: "Performance",
    title: "Lighting updates",
    description: "Pausing stops baked shadows and lighting from updating. Faster, but lighting can look flat or stale.",
    flags: ["DFFlagDebugPauseVoxelizer"],
    choices: [
      { label: "Normal", set: null },
      { label: "Paused", set: { DFFlagDebugPauseVoxelizer: "True" } },
    ],
  },
  {
    id: "grass",
    group: "Performance",
    title: "Grass",
    description: "Removing grass saves a little performance on terrain-heavy maps.",
    flags: ["FIntFRMMinGrassDistance", "FIntFRMMaxGrassDistance"],
    choices: [
      { label: "Shown", set: null },
      { label: "Removed", set: { FIntFRMMinGrassDistance: "0", FIntFRMMaxGrassDistance: "0" } },
    ],
  },
  {
    id: "textures",
    group: "Graphics",
    title: "Texture quality",
    description: "Overrides texture resolution. Lowest helps on low-memory PCs; highest is sharpest.",
    flags: ["DFFlagTextureQualityOverrideEnabled", "DFIntTextureQualityOverride"],
    choices: [
      { label: "Roblox decides", set: null },
      ...["Lowest", "Low", "Medium", "Highest"].map((label, i) => ({
        label,
        set: { DFFlagTextureQualityOverrideEnabled: "True", DFIntTextureQualityOverride: String(i) },
      })),
    ],
  },
  {
    id: "msaa",
    group: "Graphics",
    title: "Anti-aliasing (MSAA)",
    description: "Smooths jagged edges. Higher costs more GPU.",
    flags: ["FIntDebugForceMSAASamples"],
    choices: [
      { label: "Roblox decides", set: null },
      { label: "Off (1×)", set: { FIntDebugForceMSAASamples: "1" } },
      { label: "2×", set: { FIntDebugForceMSAASamples: "2" } },
      { label: "4×", set: { FIntDebugForceMSAASamples: "4" } },
    ],
  },
  {
    id: "sky",
    group: "Graphics",
    title: "Gray sky",
    description: "Replaces the default skybox with flat gray. Games with their own sky aren't affected.",
    flags: ["FFlagDebugSkyGray"],
    choices: [
      { label: "Normal", set: null },
      { label: "Gray", set: { FFlagDebugSkyGray: "True" } },
    ],
  },
  {
    id: "stillGrass",
    group: "Graphics",
    title: "Grass movement",
    description: "Stops grass swaying (reduced motion).",
    flags: ["FIntGrassMovementReducedMotionFactor"],
    choices: [
      { label: "Normal", set: null },
      { label: "Still", set: { FIntGrassMovementReducedMotionFactor: "0" } },
    ],
  },
  {
    id: "api",
    group: "Display",
    only: "windows",
    title: "Graphics API",
    description: "Which graphics system Roblox uses. Try another if you see crashes or stutter. Macs always use Metal.",
    flags: ["FFlagDebugGraphicsPreferD3D11", "FFlagDebugGraphicsPreferVulkan", "FFlagDebugGraphicsPreferOpenGL"],
    choices: [
      { label: "Roblox decides", set: null },
      { label: "Direct3D 11", set: { FFlagDebugGraphicsPreferD3D11: "True" } },
      { label: "Vulkan", set: { FFlagDebugGraphicsPreferVulkan: "True" } },
      { label: "OpenGL", set: { FFlagDebugGraphicsPreferOpenGL: "True" } },
    ],
  },
  {
    id: "dpi",
    group: "Display",
    title: "Full resolution on high-DPI screens",
    description: "On Retina and scaled displays, renders at the screen's real resolution. Sharper, but slower.",
    flags: ["DFFlagDisableDPIScale"],
    choices: [
      { label: "Off", set: null },
      { label: "On", set: { DFFlagDisableDPIScale: "True" } },
    ],
  },
  {
    id: "fullscreen",
    group: "Display",
    only: "windows",
    title: "Exclusive fullscreen",
    description: "Alt+Enter switches to exclusive fullscreen, which can lower input lag.",
    flags: ["FFlagHandleAltEnterFullscreenManually"],
    choices: [
      { label: "Off", set: null },
      { label: "On", set: { FFlagHandleAltEnterFullscreenManually: "False" } },
    ],
  },
];

export interface Preset {
  id: string;
  title: string;
  description: string;
  /** Setting id → choice label. Settings not listed go back to default. */
  choices: Record<string, string>;
}

export const PRESETS: Preset[] = [
  {
    id: "performance",
    title: "Performance",
    description: "Most FPS, for low-end PCs and competitive games.",
    choices: { quality: "Level 1 (lowest)", meshes: "Lowest", lighting: "Paused", grass: "Removed", textures: "Low", msaa: "Off (1×)", stillGrass: "Still" },
  },
  {
    id: "balanced",
    title: "Balanced",
    description: "Lighter on big maps without looking bad.",
    choices: { meshes: "Reduced", textures: "Medium", msaa: "2×" },
  },
  {
    id: "quality",
    title: "Quality",
    description: "Sharpest image, for strong PCs.",
    choices: { textures: "Highest", msaa: "4×", dpi: "On" },
  },
];

/** Which choice of `setting` the flags match, or null for a custom value. */
export function currentChoice(setting: Setting, flags: FastFlags): Choice | null {
  return (
    setting.choices.find((c) =>
      setting.flags.every((f) => {
        const want = c.set?.[f];
        const have = flags[f];
        return want === undefined ? have === undefined : have !== undefined && String(have).toLowerCase() === String(want).toLowerCase();
      }),
    ) ?? null
  );
}

/** Flags with `setting` switched to `choice`; other flags are untouched. */
export function applyChoice(flags: FastFlags, setting: Setting, choice: Choice): FastFlags {
  const out = { ...flags };
  for (const f of setting.flags) delete out[f];
  return { ...out, ...(choice.set ?? {}) };
}

export function applyPreset(flags: FastFlags, preset: Preset): FastFlags {
  let out = { ...flags };
  for (const s of SETTINGS) {
    const label = preset.choices[s.id];
    const choice = s.choices.find((c) => c.label === label) ?? s.choices[0];
    out = applyChoice(out, s, choice);
  }
  return out;
}

/** Which preset the flags match exactly (for its "active" highlight). */
export function currentPreset(flags: FastFlags): Preset | null {
  return PRESETS.find((p) => SETTINGS.every((s) => currentChoice(s, flags)?.label === (p.choices[s.id] ?? s.choices[0].label))) ?? null;
}
