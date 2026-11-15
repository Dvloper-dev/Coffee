import { assetUrl, type FontEntry } from "./api";

const loaded = new Set<string>();

export async function registerFont(entry: FontEntry): Promise<string> {
  const family = `Coffee ${entry.family}`;
  if (loaded.has(family)) {
    return family;
  }

  const face = new FontFace(family, `url("${assetUrl(entry.path)}")`);
  await face.load();
  document.fonts.add(face);
  loaded.add(family);
  return family;
}

export function applyFontSlot(slot: "display" | "ui" | "mono", family: string | null): void {
  const token = slot === "display" ? "--font-display" : slot === "ui" ? "--font-ui" : "--font-mono";
  const fallback =
    slot === "mono"
      ? '"Cascadia Code", "JetBrains Mono", ui-monospace, monospace'
      : '"Segoe UI Variable Text", "Inter", system-ui, sans-serif';

  document.documentElement.style.setProperty(
    token,
    family ? `"${family}", ${fallback}` : fallback
  );
}

export async function applyFonts(
  entries: FontEntry[],
  selection: { display: string | null; ui: string | null; mono: string | null }
): Promise<void> {
  const byFamily = new Map(entries.map((entry) => [entry.family, entry]));

  for (const slot of ["display", "ui", "mono"] as const) {
    const wanted = selection[slot];
    if (!wanted) {
      applyFontSlot(slot, null);
      continue;
    }
    const entry = byFamily.get(wanted);
    if (!entry) {
      applyFontSlot(slot, null);
      continue;
    }
    try {
      const family = await registerFont(entry);
      applyFontSlot(slot, family);
    } catch {
      applyFontSlot(slot, null);
    }
  }
}
