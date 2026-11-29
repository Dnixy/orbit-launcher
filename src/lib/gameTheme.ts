// Pick an accent colour out of a game thumbnail.
//
// Averaging every pixel gives mud, so: bucket the colourful pixels by hue,
// take the hue with the most (saturation-weighted) pixels, average just
// those, then clamp saturation and lightness so it works as a button colour.

const BUCKETS = 24;

/** Returns "#rrggbb", or null when the image is too grey to have a colour. */
export function pickAccent(rgba: Uint8ClampedArray): string | null {
  const buckets = Array.from({ length: BUCKETS }, () => ({ w: 0, r: 0, g: 0, b: 0 }));
  let colourful = 0;
  const pixels = rgba.length / 4;
  for (let i = 0; i < rgba.length; i += 4) {
    if (rgba[i + 3] < 128) continue; // transparent
    const [r, g, b] = [rgba[i], rgba[i + 1], rgba[i + 2]];
    const [h, s, v] = rgbToHsv(r, g, b);
    if (s < 0.25 || v < 0.25) continue;
    colourful++;
    const w = s * s * v;
    const bucket = buckets[Math.floor(h * BUCKETS) % BUCKETS];
    bucket.w += w;
    bucket.r += r * w;
    bucket.g += g * w;
    bucket.b += b * w;
  }
  if (colourful < pixels * 0.04) return null;
  const best = buckets.reduce((a, b) => (b.w > a.w ? b : a));
  const [h, s, l] = rgbToHsl(best.r / best.w, best.g / best.w, best.b / best.w);
  return hslToHex(h, clamp(s, 0.5, 0.85), clamp(l, 0.52, 0.62));
}

/** Load an image (Roblox's CDN allows cross-origin reads) and pick its accent. */
export async function accentFromImage(url: string): Promise<string | null> {
  const img = new Image();
  img.crossOrigin = "anonymous";
  img.src = url;
  await img.decode();
  const w = 64;
  const h = Math.max(1, Math.round((w * img.naturalHeight) / img.naturalWidth));
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) return null;
  ctx.drawImage(img, 0, 0, w, h);
  return pickAccent(ctx.getImageData(0, 0, w, h).data);
}

const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, n));

function rgbToHsv(r: number, g: number, b: number): [number, number, number] {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), d = max - Math.min(r, g, b);
  let h = 0;
  if (d) h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h / 6, max ? d / max : 0, max];
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b), l = (max + min) / 2, d = max - min;
  if (!d) return [0, 0, l];
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h / 6, s, l];
}

function hslToHex(h: number, s: number, l: number): string {
  const f = (n: number) => {
    const k = (n + h * 12) % 12;
    const c = l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return Math.round(c * 255).toString(16).padStart(2, "0");
  };
  return `#${f(0)}${f(8)}${f(4)}`;
}
