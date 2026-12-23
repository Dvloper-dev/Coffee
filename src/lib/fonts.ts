import proximaUrl from "../assets/ProximaNova-Medium.otf?url";
import { assetUrl, type FontEntry } from "./api";

const loaded = new Set<string>();

const HOUSE_FAMILY = "Proxima Nova";
let houseFace: Promise<string | null> | null = null;

/// Proxima Nova is the house font. It ships with Coffee, so the app uses it
/// even when the font is not installed on the computer.
function loadHouseFace(): Promise<string | null> {
  houseFace ??= (async () => {
    try {
      const face = new FontFace(HOUSE_FAMILY, `url("${proximaUrl}")`, { weight: "500" });
      await face.load();
      document.fonts.add(face);
      return HOUSE_FAMILY;
    } catch {
      return null;
    }
  })();
  return houseFace;
}

async function registerFont(entry: FontEntry): Promise<string> {
  const family = `Coffee ${entry.family}`;
  if (loaded.has(family)) {
    return family;
  }

  const face = new FontFace(family, `url("${assetUrl(entry.path)}")`, { weight: "100 900" });
  await face.load();
  document.fonts.add(face);
  loaded.add(family);
  return family;
}

function applyFontSlot(slot: "display" | "ui" | "mono", family: string | null): void {
  const token = slot === "display" ? "--font-display" : slot === "ui" ? "--font-ui" : "--font-mono";
  const fallback =
    slot === "mono"
      ? '"Cascadia Code", "JetBrains Mono", ui-monospace, monospace'
      : '"Proxima Nova", "Proxima Nova Soft", "Segoe UI Variable Text", "Inter", system-ui, sans-serif';

  document.documentElement.style.setProperty(
    token,
    family ? `"${family}", ${fallback}` : fallback
  );
}

/// A copy of Proxima Nova that the user dropped into the fonts folder wins
/// over the bundled one, because it may have more weights.
function folderFace(entries: FontEntry[]): FontEntry | null {
  const exact = entries.find((entry) => /^proxima\s*nova$/i.test(entry.family.trim()));
  if (exact) {
    return exact;
  }
  return entries.find((entry) => /proxima/i.test(entry.family)) ?? null;
}

export async function applyFonts(
  entries: FontEntry[],
  selection: { display: string | null; ui: string | null; mono: string | null }
): Promise<void> {
  const byFamily = new Map(entries.map((entry) => [entry.family, entry]));
  const house = folderFace(entries);

  for (const slot of ["display", "ui", "mono"] as const) {
    if (slot === "mono") {
      const wanted = selection.mono ? byFamily.get(selection.mono) : undefined;
      if (wanted) {
        try {
          applyFontSlot("mono", await registerFont(wanted));
          continue;
        } catch {
          /* fall through to the system stack */
        }
      }
      applyFontSlot("mono", null);
      continue;
    }

    const chosen = selection[slot] ? byFamily.get(selection[slot]) : undefined;
    if (chosen) {
      try {
        applyFontSlot(slot, await registerFont(chosen));
        continue;
      } catch {
        /* fall through to Proxima Nova */
      }
    }

    if (house) {
      try {
        applyFontSlot(slot, await registerFont(house));
        continue;
      } catch {
        /* fall through to the bundled file */
      }
    }

    applyFontSlot(slot, await loadHouseFace());
  }
}
