import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";

export interface Swatch {
  hex: string;
  r: number;
  g: number;
  b: number;
  hue: number;
  saturation: number;
  lightness: number;
  luminance: number;
  weight: number;
}

export interface Theme {
  swatches: Swatch[];
  dominant: string;
  accent: string;
  accentSoft: string;
  accentContrast: string;
  complement: string;
  surface: string;
  surfaceRaised: string;
  surfaceSunken: string;
  border: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  scrim: string;
  glow: string;
  imageLuminance: number;
  imageIsLight: boolean;
}

export interface BackgroundInfo {
  path: string;
  name: string;
  width: number;
  height: number;
}

const SCRIM_MIN = 0.34;
const SCRIM_MAX = 0.72;
const SIDEBAR_MIN = 0.30;
const SIDEBAR_MAX = 0.52;

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * Math.min(1, Math.max(0, t));
}

export function applyTheme(theme: Theme): void {
  const root = document.documentElement;
  const brightness = Math.min(1, theme.imageLuminance / 0.55);
  const scrim = lerp(SCRIM_MIN, SCRIM_MAX, brightness);
  const sidebar = lerp(SIDEBAR_MIN, SIDEBAR_MAX, brightness);

  root.style.setProperty("--scrim", `rgba(0, 0, 0, ${scrim.toFixed(3)})`);
  root.style.setProperty("--surface", `rgba(8, 8, 8, ${sidebar.toFixed(3)})`);
  root.dataset.imageTone = theme.imageIsLight ? "light" : "dark";
}

export async function loadDefaultBackground(): Promise<BackgroundInfo> {
  return invoke<BackgroundInfo>("default_background");
}

export async function readBackgroundInfo(path: string): Promise<BackgroundInfo> {
  return invoke<BackgroundInfo>("background_info", { path });
}

export async function extractTheme(path: string): Promise<Theme> {
  return invoke<Theme>("extract_theme", { path });
}

export function toAssetUrl(path: string): string {
  return convertFileSrc(path);
}

export function decodeImage(url: string): Promise<void> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve();
    img.onerror = () => resolve();
    img.src = url;
  });
}
