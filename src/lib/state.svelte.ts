import { listen } from "@tauri-apps/api/event";
import {
  addToPlaylist,
  assetUrl,
  clearPresence,
  createPlaylist,
  deletePlaylist,
  deleteTrack,
  getEnvironment,
  getPlaylistTracks,
  getSettings,
  getToolStatus,
  importAudio,
  listPlaylists,
  listTracks,
  markPlayed,
  markStreamPlayed,
  removeFromPlaylist,
  resolveCover,
  renamePlaylist,
  resetSettings,
  saveSettings,
  scanLibrary,
  setFavorite,
  setPlaylistCover,
  startDownload,
  updatePresence,
  type DownloadOutcome,
  type DownloadProgress,
  type Environment,
  type Playlist,
  type ScanReport,
  type Settings,
  type ToolStatus,
  type Track
} from "./api";
import { engine } from "./audio";
import { activeLine, fetchLyrics, type LyricLine } from "./lyrics";
import { ytmusicStream, ytmusicVideoAlt } from "./ytmusic";

export type RepeatMode = "off" | "all" | "one";

export interface Toast {
  id: number;
  message: string;
  tone: "info" | "error" | "success";
}

export interface DownloadJob {
  id: string;
  url: string;
  title: string;
  percent: number;
  speed: string;
  eta: string;
  stage: string;
  done: boolean;
  success: boolean;
  message: string;
}

let toastSeed = 0;

function shuffled(items: Track[], first: Track | null): Track[] {
  const lead = first ? items.find((item) => item.id === first.id) : undefined;
  const pool = items.filter((item) => item.id !== lead?.id);
  for (let i = pool.length - 1; i > 0; i -= 1) {
    const j = Math.floor(Math.random() * (i + 1));
    [pool[i], pool[j]] = [pool[j] as Track, pool[i] as Track];
  }
  return lead ? [lead, ...pool] : pool;
}

class CoffeeState {
  settings = $state<Settings | null>(null);
  environment = $state<Environment | null>(null);
  tools = $state<ToolStatus>({ ytDlp: false, ffmpeg: false });

  tracks = $state<Track[]>([]);
  playlists = $state<Playlist[]>([]);
  playlistTracks = $state<Track[]>([]);
  activePlaylistId = $state<number | null>(null);

  query = $state("");
  scanning = $state(false);
  importing = $state(false);
  lastScan = $state<ScanReport | null>(null);

  view = $state("home");

  current = $state<Track | null>(null);
  streaming = $state(false);
  trackKind = $state<"song" | "video">("song");
  sourceTrack = $state<Track | null>(null);
  videoAlt = $state<{ videoId: string; title: string; durationSeconds: number } | null>(null);
  queue = $state<Track[]>([]);
  private baseQueue: Track[] = [];
  queueIndex = $state(-1);
  playing = $state(false);
  positionMs = $state(0);
  durationMs = $state(0);
  shuffle = $state(false);
  repeat = $state<RepeatMode>("off");

  lyricsLines = $state<LyricLine[]>([]);
  lyricsPlain = $state("");
  lyricsIndex = $state(-1);
  lyricsOpen = $state(false);

  downloads = $state<DownloadJob[]>([]);
  toasts = $state<Toast[]>([]);

  private frame = 0;
  private presenceTimer = 0;
  private saveTimer = 0;
  private pendingSeekMs = 0;

  get filtered(): Track[] {
    const needle = this.query.trim().toLowerCase();
    const source = this.activePlaylistId === null ? this.tracks : this.playlistTracks;
    if (needle.length === 0) {
      return source;
    }
    return source.filter((track) =>
      `${track.title} ${track.artist} ${track.album} ${track.genre}`.toLowerCase().includes(needle)
    );
  }

  get audio() {
    return this.settings?.audio ?? null;
  }

  toast(message: string, tone: Toast["tone"] = "info"): void {
    toastSeed += 1;
    const id = toastSeed;
    this.toasts = [...this.toasts, { id, message, tone }];
    setTimeout(() => {
      this.toasts = this.toasts.filter((item) => item.id !== id);
    }, 4200);
  }

  async init(): Promise<void> {
    const [settings, environment, tools] = await Promise.all([
      getSettings(),
      getEnvironment(),
      getToolStatus()
    ]);

    this.settings = settings;
    this.environment = environment;
    this.tools = tools;

    this.applyAudioSettings();
    this.bindElement();

    await this.refreshLibrary();
    await this.refreshPlaylists();

    await listen<ScanReport>("library:changed", async (event) => {
      this.lastScan = event.payload;
      await this.refreshLibrary();
    });

    await listen<DownloadProgress>("download:progress", (event) => {
      const payload = event.payload;
      const existing = this.downloads.find((job) => job.id === payload.id);
      if (existing) {
        this.downloads = this.downloads.map((job) =>
          job.id === payload.id
            ? {
                ...job,
                title: payload.title || job.title,
                percent: payload.percent,
                speed: payload.speed,
                eta: payload.eta,
                stage: payload.stage
              }
            : job
        );
      } else {
        this.downloads = [
          {
            id: payload.id,
            url: payload.url,
            title: payload.title,
            percent: payload.percent,
            speed: payload.speed,
            eta: payload.eta,
            stage: payload.stage,
            done: false,
            success: false,
            message: ""
          },
          ...this.downloads
        ];
      }
    });

    await listen<DownloadOutcome>("download:finished", (event) => {
      const payload = event.payload;
      const finish = (job: DownloadJob): DownloadJob => ({
        ...job,
        done: true,
        success: payload.success,
        percent: payload.success ? 100 : job.percent,
        stage: payload.success ? "done" : "failed",
        message: payload.message
      });
      const known = this.downloads.some((job) => job.id === payload.id);
      this.downloads = known
        ? this.downloads.map((job) => (job.id === payload.id ? finish(job) : job))
        : [
            finish({
              id: payload.id,
              url: payload.url,
              title: "",
              percent: 0,
              speed: "",
              eta: "",
              stage: "",
              done: false,
              success: false,
              message: ""
            }),
            ...this.downloads
          ];
      this.toast(
        payload.success ? `Saved ${payload.message}` : payload.message,
        payload.success ? "success" : "error"
      );
    });

    this.startLoop();
  }

  private bindElement(): void {
    const element = engine.element;

    element.addEventListener("loadedmetadata", () => {
      this.durationMs = Number.isFinite(element.duration)
        ? element.duration * 1000
        : this.durationMs;
      if (this.pendingSeekMs > 0) {
        engine.seek(this.pendingSeekMs / 1000);
        this.positionMs = this.pendingSeekMs;
        this.pendingSeekMs = 0;
      }
    });

    element.addEventListener("ended", () => {
      void this.next(true);
    });

    element.addEventListener("play", () => {
      this.playing = true;
      void this.pushPresence();
    });

    element.addEventListener("pause", () => {
      this.playing = false;
      void this.pushPresence();
    });

    element.addEventListener("error", () => {
      if (this.current) {
        this.toast(`Could not play ${this.current.title}`, "error");
      }
    });
  }

  private startLoop(): void {
    const tick = () => {
      const element = engine.element;
      if (!element.paused) {
        this.positionMs = element.currentTime * 1000;
        if (this.lyricsLines.length > 0) {
          this.lyricsIndex = activeLine(this.lyricsLines, this.positionMs + 180);
        }
      }
      this.frame = requestAnimationFrame(tick);
    };
    cancelAnimationFrame(this.frame);
    this.frame = requestAnimationFrame(tick);

    clearInterval(this.presenceTimer);
    this.presenceTimer = window.setInterval(() => {
      if (this.current) {
        void this.pushPresence();
      }
    }, 8000);
  }

  applyAudioSettings(): void {
    const audio = this.settings?.audio;
    if (!audio) {
      return;
    }
    engine.setBass(audio.bass);
    engine.setPreamp(audio.preamp);
    engine.setVolume(audio.volume);
    engine.setEq(audio.eq);
    engine.setReverb(audio.reverb);
    engine.setReverbSize(audio.reverbSize);
    engine.applyLimiter(audio.limiter);
    engine.setSpeed(audio.speed, audio.pitchPreserve);
  }

  patchAudio(patch: Partial<Settings["audio"]>): void {
    if (!this.settings) {
      return;
    }
    this.settings = { ...this.settings, audio: { ...this.settings.audio, ...patch } };
    this.applyAudioSettings();
    this.queueSave();
  }

  patchSettings(patch: Partial<Settings>): void {
    if (!this.settings) {
      return;
    }
    this.settings = { ...this.settings, ...patch };
    this.queueSave();
  }

  queueSave(): void {
    clearTimeout(this.saveTimer);
    this.saveTimer = window.setTimeout(() => {
      void this.persist();
    }, 400);
  }

  async persist(): Promise<void> {
    if (!this.settings) {
      return;
    }
    clearTimeout(this.saveTimer);
    try {
      await saveSettings($state.snapshot(this.settings) as Settings);
    } catch (error) {
      this.toast(String(error), "error");
    }
  }

  async importFiles(paths: string[]): Promise<void> {
    if (paths.length === 0) {
      return;
    }
    this.importing = true;
    try {
      const report = await importAudio(paths);
      await this.refreshLibrary();
      if (report.imported === 0) {
        this.toast("Those files are not audio Coffee can read", "error");
      } else {
        const skipped = report.skipped > 0 ? `, ${report.skipped} skipped` : "";
        this.toast(
          `Added ${report.imported} ${report.imported === 1 ? "file" : "files"}${skipped}`,
          "success"
        );
      }
    } catch (error) {
      this.toast(String(error), "error");
    } finally {
      this.importing = false;
    }
  }

  async resetAll(): Promise<Settings | null> {
    try {
      const fresh = await resetSettings();
      this.settings = fresh;
      this.applyAudioSettings();
      this.toast("Settings reset to defaults", "success");
      return fresh;
    } catch (error) {
      this.toast(String(error), "error");
      return null;
    }
  }

  async refreshLibrary(): Promise<void> {
    this.tracks = await listTracks();
    if (this.activePlaylistId !== null) {
      this.playlistTracks = await getPlaylistTracks(this.activePlaylistId);
    }
  }

  async refreshPlaylists(): Promise<void> {
    this.playlists = await listPlaylists();
  }

  async rescan(): Promise<void> {
    if (this.scanning) {
      return;
    }
    this.scanning = true;
    try {
      const report = await scanLibrary();
      this.lastScan = report;
      await this.refreshLibrary();
      this.toast(
        report.added + report.updated === 0
          ? "Library is up to date"
          : `Added ${report.added}, updated ${report.updated}`,
        "success"
      );
    } catch (error) {
      this.toast(String(error), "error");
    } finally {
      this.scanning = false;
    }
  }

  async openPlaylist(id: number | null): Promise<void> {
    this.activePlaylistId = id;
    this.playlistTracks = id === null ? [] : await getPlaylistTracks(id);
  }

  private async start(track: Track, index: number): Promise<void> {
    this.queueIndex = index;
    this.current = track;
    this.positionMs = 0;
    this.durationMs = track.durationMs;

    this.trackKind = track.kind ?? "song";
    this.videoAlt = null;

    const remote = track.path.length === 0 && !!track.videoId;
    let source = "";

    if (remote) {
      try {
        source = await ytmusicStream(track.videoId as string);
      } catch (error) {
        this.playing = false;
        this.streaming = false;
        this.current = null;
        this.toast(String(error), "error");
        return;
      }
    } else {
      source = assetUrl(track.path);
    }

    this.streaming = remote;
    if (remote) {
      if (this.trackKind !== "video") {
        this.sourceTrack = track;
        void this.resolveVideoAlt(track);
      }
    } else {
      this.sourceTrack = null;
      this.videoAlt = null;
    }

    engine.load(source);
    this.applyAudioSettings();
    void this.loadLyrics(track);

    try {
      await engine.play();
      if (track.id > 0) {
        void markPlayed(track.id);
      } else if (track.videoId) {
        void markStreamPlayed(track.videoId, track.title, track.artist);
      }
    } catch {
      this.playing = false;
      this.toast(`Could not play ${track.title}`, "error");
    }

    void this.pushPresence();
  }

  async play(track: Track, source?: Track[]): Promise<void> {
    const list = source ?? this.filtered;
    this.baseQueue = list.length > 0 ? [...list] : [track];
    this.queue = this.shuffle ? shuffled(this.baseQueue, track) : this.baseQueue;
    await this.start(track, this.queue.findIndex((item) => item.id === track.id));
  }

  async playStream(track: Track, source: Track[] = []): Promise<void> {
    this.baseQueue = source.length > 0 ? [...source] : [track];
    this.queue = this.shuffle ? shuffled(this.baseQueue, track) : this.baseQueue;
    await this.start(track, this.queue.findIndex((item) => item.id === track.id));
  }

  private async resolveVideoAlt(track: Track): Promise<void> {
    const videoId = track.videoId;
    if (!videoId) {
      return;
    }
    try {
      const answer = await ytmusicVideoAlt(videoId, track.title, track.artist);
      if (this.current?.videoId !== videoId || this.trackKind !== "song") {
        return;
      }
      this.videoAlt = answer.videoId
        ? {
            videoId: answer.videoId,
            title: answer.title ?? track.title,
            durationSeconds: answer.durationSeconds ?? 0
          }
        : null;
    } catch {
      this.videoAlt = null;
    }
  }

  async switchSource(kind: "song" | "video"): Promise<void> {
    const current = this.current;
    if (!current || this.trackKind === kind) {
      return;
    }

    const target =
      kind === "video"
        ? this.videoAlt
        : this.sourceTrack?.videoId
          ? {
              videoId: this.sourceTrack.videoId,
              title: this.sourceTrack.title,
              durationSeconds: this.sourceTrack.durationMs / 1000
            }
          : null;

    if (!target) {
      return;
    }

    this.pendingSeekMs = this.positionMs;
    await this.start(
      {
        ...current,
        videoId: target.videoId,
        kind,
        durationMs: target.durationSeconds > 0 ? target.durationSeconds * 1000 : current.durationMs
      },
      this.queueIndex
    );
  }

  async toggle(): Promise<void> {
    if (!this.current) {
      const first = this.filtered[0];
      if (first) {
        await this.play(first);
      }
      return;
    }
    if (!engine.element.paused) {
      engine.pause();
      return;
    }
    try {
      await engine.play();
    } catch {
      this.toast(`Could not play ${this.current.title}`, "error");
    }
  }

  async next(auto = false): Promise<void> {
    if (this.repeat === "one" && auto && this.current) {
      await this.start(this.current, this.queueIndex);
      return;
    }

    if (this.queue.length === 0) {
      return;
    }

    let index = this.queueIndex + 1;
    if (index >= this.queue.length) {
      if (this.repeat === "all") {
        index = 0;
      } else {
        this.playing = false;
        engine.pause();
        return;
      }
    }

    const track = this.queue[index];
    if (track) {
      await this.start(track, index);
    }
  }

  async previous(): Promise<void> {
    if (this.positionMs > 4000) {
      this.seekTo(0);
      return;
    }
    if (this.queue.length === 0) {
      return;
    }
    const index = this.queueIndex - 1 < 0 ? this.queue.length - 1 : this.queueIndex - 1;
    const track = this.queue[index];
    if (track) {
      await this.start(track, index);
    }
  }

  seekTo(ratio: number): void {
    if (this.durationMs <= 0) {
      return;
    }
    const target = (this.durationMs * Math.min(1, Math.max(0, ratio))) / 1000;
    engine.seek(target);
    this.positionMs = target * 1000;
    if (this.lyricsLines.length > 0) {
      this.lyricsIndex = activeLine(this.lyricsLines, this.positionMs + 180);
    }
    void this.pushPresence();
  }

  private syncQueueIndex(): void {
    const id = this.current?.id;
    this.queueIndex = id === undefined ? -1 : this.queue.findIndex((item) => item.id === id);
  }

  toggleShuffle(): void {
    this.shuffle = !this.shuffle;
    if (this.baseQueue.length === 0) {
      return;
    }
    this.queue = this.shuffle ? shuffled(this.baseQueue, this.current) : this.baseQueue;
    this.syncQueueIndex();
  }

  cycleRepeat(): void {
    this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
  }

  async toggleFavorite(track: Track): Promise<void> {
    if (track.id <= 0) {
      this.toast("This song is streaming. Download it to keep it.", "info");
      return;
    }

    const favorite = !track.favorite;
    try {
      await setFavorite(track.id, favorite);
    } catch (error) {
      this.toast(String(error), "error");
      return;
    }
    const apply = (item: Track) => (item.id === track.id ? { ...item, favorite } : item);
    this.tracks = this.tracks.map(apply);
    this.playlistTracks = this.playlistTracks.map(apply);
    this.queue = this.queue.map(apply);
    this.baseQueue = this.baseQueue.map(apply);
    if (this.current?.id === track.id) {
      this.current = { ...this.current, favorite };
    }
  }

  async remove(track: Track, hard: boolean): Promise<void> {
    if (hard && this.current?.id === track.id) {
      engine.stop();
    }

    try {
      await deleteTrack(track.id, hard);
    } catch (error) {
      this.toast(String(error), "error");
      return;
    }

    const keep = (item: Track) => item.id !== track.id;
    this.tracks = this.tracks.filter(keep);
    this.playlistTracks = this.playlistTracks.filter(keep);
    this.queue = this.queue.filter(keep);
    this.baseQueue = this.baseQueue.filter(keep);

    if (this.current?.id === track.id) {
      engine.stop();
      this.current = null;
      this.playing = false;
      this.positionMs = 0;
      this.durationMs = 0;
      this.lyricsLines = [];
      this.lyricsPlain = "";
      this.lyricsIndex = -1;
      void clearPresence();
    }
    this.syncQueueIndex();
    void this.refreshPlaylists();

    this.toast(hard ? `Deleted ${track.title}` : `Removed ${track.title} from library`, "success");
  }

  async newPlaylist(name: string, cover: string | null = null): Promise<void> {
    const trimmed = name.trim();
    if (trimmed.length === 0) {
      return;
    }
    const id = await createPlaylist(trimmed);
    if (cover) {
      await setPlaylistCover(id, cover).catch((error) => this.toast(String(error), "error"));
    }
    await this.refreshPlaylists();
    this.toast(`Created ${trimmed}`, "success");
  }

  async setCover(id: number, cover: string | null): Promise<void> {
    try {
      await setPlaylistCover(id, cover);
      await this.refreshPlaylists();
    } catch (error) {
      this.toast(String(error), "error");
    }
  }

  async renameList(id: number, name: string): Promise<void> {
    await renamePlaylist(id, name);
    await this.refreshPlaylists();
  }

  async removePlaylist(id: number): Promise<void> {
    await deletePlaylist(id);
    if (this.activePlaylistId === id) {
      await this.openPlaylist(null);
    }
    await this.refreshPlaylists();
  }

  async addTracks(playlistId: number, trackIds: number[]): Promise<void> {
    await addToPlaylist(playlistId, trackIds);
    await this.refreshPlaylists();
    if (this.activePlaylistId === playlistId) {
      this.playlistTracks = await getPlaylistTracks(playlistId);
    }
    this.toast(`Added ${trackIds.length} to playlist`, "success");
  }

  async removeTrackFromPlaylist(playlistId: number, trackId: number): Promise<void> {
    await removeFromPlaylist(playlistId, trackId);
    await this.refreshPlaylists();
    if (this.activePlaylistId === playlistId) {
      this.playlistTracks = await getPlaylistTracks(playlistId);
    }
  }

  async download(url: string, playlist: boolean): Promise<void> {
    let id: string;
    try {
      id = await startDownload(url, playlist);
    } catch (error) {
      this.toast(String(error), "error");
      return;
    }
    if (!this.downloads.some((job) => job.id === id)) {
      this.downloads = [
        {
          id,
          url,
          title: "",
          percent: 0,
          speed: "",
          eta: "",
          stage: "starting",
          done: false,
          success: false,
          message: ""
        },
        ...this.downloads
      ];
    }
  }

  async loadLyrics(track: Track): Promise<void> {
    this.lyricsLines = [];
    this.lyricsPlain = "";
    this.lyricsIndex = -1;

    if (!this.settings?.lyricsEnabled) {
      return;
    }

    const result = await fetchLyrics(track);
    if (this.current?.id !== track.id) {
      return;
    }
    this.lyricsLines = result.synced;
    this.lyricsPlain = result.plain;
  }

  private covers = new Map<number, Promise<string | null>>();

  private coverFor(track: Track): Promise<string | null> {
    if (track.coverUrl) {
      return Promise.resolve(track.coverUrl);
    }
    let pending = this.covers.get(track.id);
    if (!pending) {
      pending = resolveCover(track.id).catch(() => null);
      this.covers.set(track.id, pending);
    }
    return pending;
  }

  async pushPresence(): Promise<void> {
    const track = this.current;
    if (!track) {
      await clearPresence().catch(() => undefined);
      return;
    }
    const artUrl = await this.coverFor(track);
    if (this.current?.id !== track.id) {
      return;
    }
    await updatePresence({
      title: track.title,
      artist: track.artist,
      album: track.album,
      artUrl,
      positionMs: Math.round(this.positionMs),
      durationMs: track.durationMs,
      playing: this.playing
    }).catch(() => undefined);
  }
}

export const app = new CoffeeState();
