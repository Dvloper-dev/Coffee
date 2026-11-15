import { convertFileSrc, invoke } from "@tauri-apps/api/core";

const SCRIM_MIN = 0.34;
const SCRIM_MAX = 0.72;
const SIDEBAR_MIN = 0.3;
const SIDEBAR_MAX = 0.52;
const BRIGHT_REFERENCE = 0.55;

export interface ImageTone {
  luminance: number;
  isLight: boolean;
}

export interface BackgroundInfo {
  path: string;
  name: string;
  width: number;
  height: number;
}

function lerp(from: number, to: number, amount: number): number {
  return from + (to - from) * Math.min(1, Math.max(0, amount));
}

export function applyTone(tone: ImageTone): void {
  const root = document.documentElement;
  const brightness = Math.min(1, tone.luminance / BRIGHT_REFERENCE);

  root.style.setProperty("--scrim", `rgba(0, 0, 0, ${lerp(SCRIM_MIN, SCRIM_MAX, brightness).toFixed(3)})`);
  root.style.setProperty("--surface", `rgba(8, 8, 8, ${lerp(SIDEBAR_MIN, SIDEBAR_MAX, brightness).toFixed(3)})`);
  root.dataset.imageTone = tone.isLight ? "light" : "dark";
}

export const loadDefaultBackground = () => invoke<BackgroundInfo>("default_background");
export const loadBundledBackground = () => invoke<BackgroundInfo>("bundled_background");
export const readBackgroundInfo = (path: string) =>
  invoke<BackgroundInfo>("background_info", { path });
export const readImageTone = (path: string) => invoke<ImageTone>("image_tone", { path });

export const toAssetUrl = (path: string): string => convertFileSrc(path);

export function decodeImage(url: string): Promise<void> {
  return new Promise((resolve) => {
    const image = new Image();
    image.onload = () => resolve();
    image.onerror = () => resolve();
    image.src = url;
  });
}
