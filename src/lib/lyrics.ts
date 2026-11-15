import { readLyrics, writeLyrics, type Track } from "./api";

const BASE = "https://lrclib.net/api";

const NOISE = [
  /\((?:official|lyric|lyrics|audio|video|music video|visualizer|hd|4k)[^)]*\)/gi,
  /\[(?:official|lyric|lyrics|audio|video|music video|visualizer|hd|4k)[^\]]*\]/gi,
  /\((?:remaster(?:ed)?[^)]*)\)/gi,
  /\[(?:remaster(?:ed)?[^\]]*)\]/gi,
  /\b(?:official\s+)?(?:music\s+)?video\b/gi,
  /\b4k\s+remaster\b/gi,
  /\bhq\b/gi
];

export interface LyricLine {
  timeMs: number;
  text: string;
}

export interface LyricResult {
  synced: LyricLine[];
  plain: string;
  source: "cache" | "lrclib" | "none";
}

interface LrcRecord {
  trackName?: string | null;
  artistName?: string | null;
  duration?: number | null;
  instrumental?: boolean | null;
  plainLyrics?: string | null;
  syncedLyrics?: string | null;
}

function cacheKey(track: Track): string {
  const base = `${track.artist}|${track.title}|${Math.round(track.durationMs / 1000)}`;
  let hash = 0;
  for (let i = 0; i < base.length; i += 1) {
    hash = (hash << 5) - hash + base.charCodeAt(i);
    hash |= 0;
  }
  return `lrc${(hash >>> 0).toString(16)}`;
}

function clean(value: string): string {
  let out = value;
  for (const pattern of NOISE) {
    out = out.replace(pattern, " ");
  }
  return out.replace(/\s{2,}/g, " ").replace(/\s*[-–—]\s*$/, "").trim();
}

function splitArtistTitle(title: string): { artist: string; track: string } | null {
  const match = title.match(/^(.{2,60}?)\s+[-–—]\s+(.{2,})$/);
  if (!match || !match[1] || !match[2]) {
    return null;
  }
  return { artist: match[1].trim(), track: match[2].trim() };
}

export function parseLrc(raw: string): LyricLine[] {
  const lines: LyricLine[] = [];
  const pattern = /\[(\d{1,3}):(\d{2})(?:[.:](\d{1,3}))?\]/g;

  for (const line of raw.split(/\r?\n/)) {
    pattern.lastIndex = 0;
    const stamps: number[] = [];
    let match = pattern.exec(line);
    let lastIndex = 0;

    while (match) {
      const minutes = Number(match[1]);
      const seconds = Number(match[2]);
      const fraction = match[3] ? Number(match[3].padEnd(3, "0")) : 0;
      stamps.push(minutes * 60000 + seconds * 1000 + fraction);
      lastIndex = pattern.lastIndex;
      match = pattern.exec(line);
    }

    if (stamps.length === 0) {
      continue;
    }

    const text = line.slice(lastIndex).trim();
    for (const timeMs of stamps) {
      lines.push({ timeMs, text });
    }
  }

  return lines.sort((a, b) => a.timeMs - b.timeMs);
}

export function activeLine(lines: LyricLine[], positionMs: number): number {
  if (lines.length === 0) {
    return -1;
  }
  let low = 0;
  let high = lines.length - 1;
  let found = -1;

  while (low <= high) {
    const mid = (low + high) >> 1;
    const entry = lines[mid];
    if (entry && entry.timeMs <= positionMs) {
      found = mid;
      low = mid + 1;
    } else {
      high = mid - 1;
    }
  }

  return found;
}

async function request<T>(path: string): Promise<T | null> {
  try {
    const response = await fetch(`${BASE}${path}`, { headers: { Accept: "application/json" } });
    if (!response.ok) {
      return null;
    }
    return (await response.json()) as T;
  } catch {
    return null;
  }
}

function score(record: LrcRecord, seconds: number): number {
  let value = 0;
  if (record.syncedLyrics && record.syncedLyrics.trim().length > 0) {
    value += 100;
  } else if (record.plainLyrics && record.plainLyrics.trim().length > 0) {
    value += 30;
  } else {
    return -1000;
  }
  if (record.instrumental) {
    value -= 60;
  }
  if (typeof record.duration === "number" && seconds > 0) {
    const drift = Math.abs(record.duration - seconds);
    value -= Math.min(60, drift * 2);
  }
  return value;
}

function best(records: LrcRecord[], seconds: number): LrcRecord | null {
  let winner: LrcRecord | null = null;
  let winnerScore = -Infinity;
  for (const record of records) {
    const value = score(record, seconds);
    if (value > winnerScore) {
      winnerScore = value;
      winner = record;
    }
  }
  return winnerScore > -500 ? winner : null;
}

function toResult(record: LrcRecord): { raw: string; result: LyricResult } | null {
  const synced = record.syncedLyrics ?? "";
  if (synced.trim().length > 0) {
    return { raw: synced, result: { synced: parseLrc(synced), plain: "", source: "lrclib" } };
  }
  const plain = record.plainLyrics ?? "";
  if (plain.trim().length > 0) {
    return { raw: plain, result: { synced: [], plain, source: "lrclib" } };
  }
  return null;
}

export async function fetchLyrics(track: Track): Promise<LyricResult> {
  const key = cacheKey(track);
  const seconds = Math.round(track.durationMs / 1000);

  const cached = await readLyrics(key).catch(() => null);
  if (cached) {
    const synced = parseLrc(cached);
    return { synced, plain: synced.length > 0 ? "" : cached, source: "cache" };
  }

  const rawTitle = track.title || "";
  const cleanedTitle = clean(rawTitle);
  const cleanedArtist = clean(track.artist || "");
  const split = splitArtistTitle(cleanedTitle);

  const candidates: Array<{ artist: string; title: string }> = [];
  const push = (artist: string, title: string) => {
    if (title.length === 0) {
      return;
    }
    if (!candidates.some((item) => item.artist === artist && item.title === title)) {
      candidates.push({ artist, title });
    }
  };

  push(cleanedArtist, cleanedTitle);
  if (split) {
    push(split.artist, split.track);
    push(cleanedArtist, split.track);
  }
  push("", cleanedTitle);

  for (const candidate of candidates) {
    if (candidate.artist.length === 0) {
      continue;
    }
    const params = new URLSearchParams({
      artist_name: candidate.artist,
      track_name: candidate.title,
      duration: String(seconds)
    });
    const exact = await request<LrcRecord>(`/get?${params.toString()}`);
    if (exact) {
      const mapped = toResult(exact);
      if (mapped) {
        await writeLyrics(key, mapped.raw).catch(() => undefined);
        return mapped.result;
      }
    }
  }

  for (const candidate of candidates) {
    const params = new URLSearchParams({ track_name: candidate.title });
    if (candidate.artist.length > 0) {
      params.set("artist_name", candidate.artist);
    }
    const found = await request<LrcRecord[]>(`/search?${params.toString()}`);
    if (Array.isArray(found) && found.length > 0) {
      const pick = best(found, seconds);
      if (pick) {
        const mapped = toResult(pick);
        if (mapped) {
          await writeLyrics(key, mapped.raw).catch(() => undefined);
          return mapped.result;
        }
      }
    }
  }

  const loose = await request<LrcRecord[]>(
    `/search?q=${encodeURIComponent(`${cleanedArtist} ${cleanedTitle}`.trim())}`
  );
  if (Array.isArray(loose) && loose.length > 0) {
    const pick = best(loose, seconds);
    if (pick) {
      const mapped = toResult(pick);
      if (mapped) {
        await writeLyrics(key, mapped.raw).catch(() => undefined);
        return mapped.result;
      }
    }
  }

  return { synced: [], plain: "", source: "none" };
}
