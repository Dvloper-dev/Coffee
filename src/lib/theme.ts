import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export interface BackgroundInfo {
  path: string;
  name: string;
}

export const loadDefaultBackground = () => invoke<BackgroundInfo>("default_background");
export const loadBundledBackground = () => invoke<BackgroundInfo>("bundled_background");
export const listBundledBackgrounds = () => invoke<BackgroundInfo[]>("bundled_backgrounds");
export const readBackgroundInfo = (path: string) =>
  invoke<BackgroundInfo>("background_info", { path });

export const toAssetUrl = (path: string): string => convertFileSrc(path);

export function decodeImage(url: string): Promise<void> {
  return new Promise((resolve) => {
    const image = new Image();
    image.onload = () => resolve();
    image.onerror = () => resolve();
    image.src = url;
  });
}
