import { invoke } from "@tauri-apps/api/core";

export interface YtMusicStatus {
  library: boolean;
  version: string;
  message: string;
}

export interface YtMusicItem {
  kind: string;
  title: string;
  subtitle: string;
  thumbnail: string | null;
  browseId: string | null;
  playlistId: string | null;
  videoId: string | null;
  year: string | null;
  durationSeconds: number;
  artist: string;
  album: string;
  explicit: boolean;
}

export interface YtMusicTrack {
  index: number;
  title: string;
  artist: string;
  album: string;
  durationSeconds: number;
  videoId: string | null;
  thumbnail: string | null;
  explicit: boolean;
}

export interface YtMusicDetail {
  kind: string;
  title: string;
  subtitle: string;
  thumbnail: string | null;
  playlistId: string | null;
  tracks: YtMusicTrack[];
  albums: YtMusicItem[];
}

export const ytmusicStatus = () => invoke<YtMusicStatus>("ytmusic_status");

export const ytmusicSearch = (query: string, filter: string, limit = 24) =>
  invoke<{ results: YtMusicItem[] }>("ytmusic_search", { query, filter, limit });

export const ytmusicAlbum = (browseId: string) =>
  invoke<YtMusicDetail>("ytmusic_album", { browseId });

export const ytmusicPlaylist = (playlistId: string) =>
  invoke<YtMusicDetail>("ytmusic_playlist", { playlistId });

export const ytmusicArtist = (browseId: string) =>
  invoke<YtMusicDetail>("ytmusic_artist", { browseId });

export const ytmusicStream = (videoId: string) =>
  invoke<string>("ytmusic_stream", { videoId });

export interface YtMusicVideo {
  videoId: string | null;
  title?: string;
  durationSeconds?: number;
}

export interface YtMusicShelf {
  title: string;
  subtitle: string;
  items: YtMusicItem[];
}

export interface YtMusicHome {
  seeds: string[];
  rows: YtMusicShelf[];
}

export const ytmusicHome = () => invoke<YtMusicHome>("ytmusic_recommendations");

export const ytmusicVideoAlt = (videoId: string, title: string, artist: string) =>
  invoke<YtMusicVideo>("ytmusic_video_alt", { videoId, title, artist });
