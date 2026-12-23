import { invoke, convertFileSrc } from "@tauri-apps/api/core";

export interface Track {
  id: number;
  path: string;
  title: string;
  artist: string;
  album: string;
  albumArtist: string;
  genre: string;
  year: number;
  trackNo: number;
  durationMs: number;
  bitrate: number;
  sampleRate: number;
  artPath: string | null;
  addedAt: number;
  playCount: number;
  lastPlayedAt: number;
  favorite: boolean;
  fileSize: number;
  modifiedAt: number;
  sourceUrl: string | null;
  coverUrl: string | null;
  videoId?: string | null;
  kind?: "song" | "video";
}

export interface Playlist {
  id: number;
  name: string;
  createdAt: number;
  trackCount: number;
  durationMs: number;
  coverPath: string | null;
}

export interface ScanReport {
  scanned: number;
  added: number;
  updated: number;
  removed: number;
  skipped: number;
  durationMs: number;
}

export interface AudioSettings {
  bass: number;
  speed: number;
  reverb: number;
  reverbSize: number;
  preamp: number;
  volume: number;
  eq: number[];
  pitchPreserve: boolean;
  limiter: boolean;
}

export interface BackgroundSettings {
  path: string | null;
  focalX: number;
  focalY: number;
  blur: number;
  brightness: number;
}

export interface FontSettings {
  display: string | null;
  ui: string | null;
  mono: string | null;
}

export interface DiscordSettings {
  enabled: boolean;
  applicationId: string;
  showArtwork: boolean;
  showTimestamps: boolean;
}

export interface DownloadSettings {
  format: string;
  quality: string;
  embedThumbnail: boolean;
  cookiesFile: string | null;
}

export interface Settings {
  libraryPaths: string[];
  audio: AudioSettings;
  background: BackgroundSettings;
  fonts: FontSettings;
  discord: DiscordSettings;
  downloads: DownloadSettings;
  lyricsEnabled: boolean;
}

export interface Environment {
  libraryPath: string;
}

export interface ToolStatus {
  ytDlp: boolean;
  ffmpeg: boolean;
}

export interface FontEntry {
  family: string;
  path: string;
}

export interface DownloadProgress {
  id: string;
  url: string;
  title: string;
  percent: number;
  speed: string;
  eta: string;
  stage: string;
}

export interface DownloadOutcome {
  id: string;
  url: string;
  success: boolean;
  message: string;
}

export interface Presence {
  title: string;
  artist: string;
  album: string;
  artUrl: string | null;
  positionMs: number;
  durationMs: number;
  playing: boolean;
}

export const assetUrl = (path: string): string => convertFileSrc(path);

export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (value: Settings) => invoke<Settings>("save_settings", { value });
export const resetSettings = () => invoke<Settings>("reset_settings");
export const getEnvironment = () => invoke<Environment>("environment");
export const getToolStatus = () => invoke<ToolStatus>("tools_status");

export const scanLibrary = () => invoke<ScanReport>("scan_library");
export const listTracks = () => invoke<Track[]>("list_tracks");
export const listPlaylists = () => invoke<Playlist[]>("list_playlists");
export const getPlaylistTracks = (playlistId: number) =>
  invoke<Track[]>("playlist_tracks", { playlistId });

export const createPlaylist = (name: string) => invoke<number>("create_playlist", { name });
export const setPlaylistCover = (id: number, cover: string | null) =>
  invoke<void>("set_playlist_cover", { id, cover });
export const renamePlaylist = (id: number, name: string) =>
  invoke<void>("rename_playlist", { id, name });
export const deletePlaylist = (id: number) => invoke<void>("delete_playlist", { id });
export const addToPlaylist = (playlistId: number, trackIds: number[]) =>
  invoke<void>("add_to_playlist", { playlistId, trackIds });
export const removeFromPlaylist = (playlistId: number, trackId: number) =>
  invoke<void>("remove_from_playlist", { playlistId, trackId });

export const deleteTrack = (id: number, hard: boolean) =>
  invoke<void>("delete_track", { id, hard });
export const setFavorite = (id: number, value: boolean) =>
  invoke<void>("set_favorite", { id, value });
export const markPlayed = (id: number) => invoke<void>("mark_played", { id });
export const markStreamPlayed = (videoId: string, title: string, artist: string) =>
  invoke<void>("mark_stream_played", { videoId, title, artist });

export interface ImportReport {
  imported: number;
  skipped: number;
  added: number;
}

export const importAudio = (paths: string[]) => invoke<ImportReport>("import_audio", { paths });

export const startDownload = (url: string, playlist: boolean) =>
  invoke<string>("start_download", { url, playlist });

export const resolveCover = (id: number) => invoke<string | null>("resolve_cover", { id });

export const updatePresence = (presence: Presence) =>
  invoke<boolean>("update_presence", { presence });
export const clearPresence = () => invoke<void>("clear_presence");

export const listFonts = () => invoke<FontEntry[]>("list_fonts");
export const importFile = (source: string, kind: "font" | "background") =>
  invoke<string>("import_file", { source, kind });

export const readLyrics = (key: string) => invoke<string | null>("read_lyrics", { key });
export const writeLyrics = (key: string, content: string) =>
  invoke<void>("write_lyrics", { key, content });
