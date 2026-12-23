<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import LiquidGlass from "./LiquidGlass.svelte";
  import explicitMark from "../../assets/explicit.png";
  import type { Track } from "../api";
  import { app } from "../state.svelte";
  import {
    ytmusicAlbum,
    ytmusicArtist,
    ytmusicPlaylist,
    ytmusicSearch,
    ytmusicStatus,
    ytmusicHome,
    type YtMusicDetail,
    type YtMusicItem,
    type YtMusicStatus,
    type YtMusicTrack,
    type YtMusicHome
  } from "../ytmusic";

  const FILTERS = [
    { id: "all", label: "All" },
    { id: "songs", label: "Songs" },
    { id: "albums", label: "Albums" },
    { id: "artists", label: "Artists" },
    { id: "playlists", label: "Playlists" },
    { id: "videos", label: "Videos" }
  ];

  let status = $state<YtMusicStatus | null>(null);
  let checking = $state(true);
  let setupError = $state("");
  let query = $state("");
  let filter = $state("all");
  let results = $state<YtMusicItem[]>([]);
  let detail = $state<YtMusicDetail | null>(null);
  let home = $state<YtMusicHome | null>(null);
  let busy = $state(false);
  let error = $state("");
  let searched = $state(false);

  let timer = 0;
  let streamSeed = -1;

  function clock(seconds: number): string {
    if (!seconds || seconds <= 0) {
      return "";
    }
    const total = Math.round(seconds);
    return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
  }

  function watchUrl(videoId: string): string {
    return `https://music.youtube.com/watch?v=${videoId}`;
  }

  async function check(): Promise<void> {
    checking = true;
    try {
      status = await ytmusicStatus();
    } catch (failure) {
      setupError = String(failure);
    } finally {
      checking = false;
    }
  }

  async function loadHome(): Promise<void> {
    try {
      home = await ytmusicHome();
    } catch (failure) {
      app.toast(String(failure), "error");
    }
  }

  async function search(): Promise<void> {
    const needle = query.trim();
    if (needle.length === 0) {
      results = [];
      searched = false;
      return;
    }
    busy = true;
    error = "";
    try {
      const answer = await ytmusicSearch(needle, filter);
      results = answer.results;
      detail = null;
      searched = true;
    } catch (failure) {
      error = String(failure);
    } finally {
      busy = false;
    }
  }

  function onInput(): void {
    clearTimeout(timer);
    timer = window.setTimeout(() => void search(), 420);
  }

  function clearSearch(): void {
    clearTimeout(timer);
    query = "";
    results = [];
    searched = false;
    detail = null;
    error = "";
  }

  function pickFilter(id: string): void {
    filter = id;
    if (query.trim().length > 0) {
      void search();
    }
  }

  function toStreamTrack(item: YtMusicItem): Track {
    streamSeed -= 1;
    return {
      id: streamSeed,
      path: "",
      title: item.title,
      artist: item.artist,
      album: item.album,
      albumArtist: item.artist,
      genre: "",
      year: 0,
      trackNo: 0,
      durationMs: item.durationSeconds * 1000,
      bitrate: 0,
      sampleRate: 0,
      artPath: null,
      addedAt: 0,
      playCount: 0,
      lastPlayedAt: 0,
      favorite: false,
      fileSize: 0,
      modifiedAt: 0,
      sourceUrl: null,
      coverUrl: item.thumbnail,
      videoId: item.videoId
    };
  }

  function playItem(item: YtMusicItem, source: YtMusicItem[] = results): void {
    if (!item.videoId) {
      return;
    }
    const queue = source.filter((entry) => entry.videoId).map(toStreamTrack);
    const picked = queue.find((track) => track.videoId === item.videoId);
    if (picked) {
      void app.playStream(picked, queue);
    }
  }

  function playDetailTrack(item: YtMusicTrack): void {
    if (!detail || !item.videoId) {
      return;
    }
    const artwork = detail.thumbnail;
    const queue = detail.tracks
      .filter((entry) => entry.videoId)
      .map((entry) => {
        return toStreamTrack({
          kind: "song",
          title: entry.title,
          subtitle: entry.artist,
          thumbnail: entry.thumbnail ?? artwork,
          browseId: null,
          playlistId: null,
          videoId: entry.videoId,
          year: null,
          durationSeconds: entry.durationSeconds,
          artist: entry.artist,
          album: entry.album,
          explicit: !!entry.explicit
        });
      });
    const picked = queue.find((track) => track.videoId === item.videoId);
    if (picked) {
      void app.playStream(picked, queue);
    }
  }

  function playAll(tracks: YtMusicTrack[]): void {
    const first = tracks.find((track) => track.videoId);
    if (first) {
      playDetailTrack(first);
    }
  }

  async function open(item: YtMusicItem, source?: YtMusicItem[]): Promise<void> {
    error = "";
    if (item.videoId) {
      playItem(item, source);
      return;
    }
    try {
      if (item.kind === "album" && item.browseId) {
        busy = true;
        detail = await ytmusicAlbum(item.browseId);
      } else if (item.kind === "playlist" && item.playlistId) {
        busy = true;
        detail = await ytmusicPlaylist(item.playlistId);
      } else if (item.kind === "artist" && item.browseId) {
        busy = true;
        detail = await ytmusicArtist(item.browseId);
      }
    } catch (failure) {
      error = String(failure);
    } finally {
      busy = false;
    }
  }

  async function get(videoId: string): Promise<void> {
    if (!app.tools.ytDlp) {
      app.toast("yt-dlp was not found on PATH", "error");
      return;
    }
    await app.download(watchUrl(videoId), false);
  }

  async function getAll(target: YtMusicDetail): Promise<void> {
    if (!app.tools.ytDlp) {
      app.toast("yt-dlp was not found on PATH", "error");
      return;
    }
    if (target.playlistId) {
      await app.download(`https://music.youtube.com/playlist?list=${target.playlistId}`, true);
      return;
    }
    const playable = target.tracks.filter((track) => track.videoId);
    if (playable.length === 0) {
      return;
    }
    for (const track of playable) {
      if (track.videoId) {
        await app.download(watchUrl(track.videoId), false);
      }
    }
    app.toast(`Queued ${playable.length} downloads`, "success");
  }

  onMount(() => {
    void check();
    void loadHome();
  });
</script>

<section class="view">
  <header class="head">
    <div class="titles">
      <h2>Coffee</h2>
      <p>
        {#if status?.library}
          Public catalogue, no login needed
        {:else}
          Search and add tracks
        {/if}
      </p>
    </div>

    {#if status?.library}
      <form
        class="search"
        onsubmit={(event) => {
          event.preventDefault();
          void search();
        }}
      >
        <LiquidGlass class="search-glass" radius={18} frost={0.18} />
        <span class="search-mark"><Icon name="search" size={15} /></span>
        <input
          type="text"
          placeholder="Search songs, albums, artists, playlists"
          bind:value={query}
          oninput={onInput}
          spellcheck="false"
          autocomplete="off"
        />
        {#if query.length > 0}
          <button
            type="button"
            class="search-clear"
            onclick={clearSearch}
            aria-label="Clear search"
            title="Clear search"
          >
            <Icon name="close" size={11} />
          </button>
        {/if}
      </form>
    {/if}
  </header>

  <div class="body">
    {#if checking}
      <p class="note">Checking YouTube Music</p>
    {:else if !status?.library}
      <div class="setup">
        <span class="setup-mark"><Icon name="wave" size={20} /></span>
        <h3>YouTube Music is not ready</h3>
        <p>Check your internet connection, then try again.</p>
        {#if setupError || status?.message}
          <p class="error-line">{setupError || status?.message}</p>
        {/if}
        <button class="ghost" onclick={check}>
          <Icon name="refresh" size={13} /> Check again
        </button>
      </div>
    {:else if detail}
      <div class="crumbs">
        <button class="ghost" onclick={() => (detail = null)}>
          <Icon name="previous" size={12} /> Back to results
        </button>
      </div>

      <div class="detail">
        <div class="detail-head">
          {#if detail.thumbnail}
            <img class="detail-art" src={detail.thumbnail} alt="" draggable="false" />
          {/if}
          <div class="detail-text">
            <p class="detail-kind">{detail.kind}</p>
            <h3>{detail.title}</h3>
            <p class="detail-sub">{detail.subtitle}</p>
            {#if detail.tracks.length > 0}
              <div class="detail-actions">
                <button class="action" onclick={() => detail && playAll(detail.tracks)}>
                  <Icon name="play" size={13} /> Play
                </button>
                <button class="ghost" onclick={() => detail && getAll(detail)}>
                  <Icon name="download" size={14} /> Get {detail.tracks.length} tracks
                </button>
              </div>
            {/if}
          </div>
        </div>

        {#if detail.albums.length > 0}
          <div class="chips">
            {#each detail.albums as album (album.browseId ?? album.title)}
              <button class="chip" onclick={() => open(album)}>
                {#if album.thumbnail}
                  <img src={album.thumbnail} alt="" draggable="false" />
                {/if}
                <span>{album.title}</span>
                <span class="chip-year">{album.year ?? ""}</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {:else if error}
      <p class="error-line">{error}</p>
    {/if}

    {#if home && !searched && !detail}
      <div class="home-shelves">
        {#each home.rows as shelf (shelf.title ?? shelf.subtitle ?? "shelf")}
          <section class="shelf">
            <div class="shelf-head">
              <h3>{shelf.title ?? "Recommended for you"}</h3>
              {#if shelf.subtitle && shelf.subtitle !== shelf.title}
                <p>{shelf.subtitle}</p>
              {/if}
            </div>
            <div class="shelf-items">
              {#each shelf.items as item (item.videoId ?? item.browseId ?? item.title)}
                <div
                  class="card"
                  class:is-current={!!item.videoId && app.current?.videoId === item.videoId}
                >
                  <button class="card-open" onclick={() => open(item, shelf.items)}>
                    <span class="card-art-wrap">
                      {#if item.thumbnail}
                        <img class="card-art" src={item.thumbnail} alt="" draggable="false" />
                      {:else}
                        <span class="card-art empty"><Icon name="wave" size={22} /></span>
                      {/if}
                      <span class="card-play"><Icon name="play" size={18} /></span>
                    </span>
                    <span class="card-line">
                      <span class="card-title">{item.title}</span>
                      {#if item.explicit}
                        <img
                          class="explicit"
                          src={explicitMark}
                          alt="Explicit"
                          title="Explicit"
                          draggable="false"
                        />
                      {/if}
                    </span>
                    <span class="card-sub">{item.subtitle}</span>
                  </button>
                  {#if item.videoId}
                    <button
                      class="card-get"
                      title="Download into your library"
                      onclick={() => item.videoId && get(item.videoId)}
                    >
                      <Icon name="download" size={13} />
                    </button>
                  {/if}
                </div>
              {/each}
            </div>
          </section>
        {/each}
      </div>
    {/if}

    {#if !detail}
    <div class="filters">
      {#each FILTERS as option (option.id)}
        <button
          class="filter"
          class:is-active={filter === option.id}
          onclick={() => pickFilter(option.id)}
        >
          {option.label}
        </button>
      {/each}
      {#if busy}
        <span class="note">Working</span>
      {/if}
    </div>
    {/if}

    {#if results.length > 0}
      <div class="results">
        {#each results as item (item.videoId ?? item.browseId ?? item.title)}
          <div
            class="result"
            class:is-current={!!item.videoId && app.current?.videoId === item.videoId}
          >
            <button class="result-open" onclick={() => open(item)}>
              {#if item.thumbnail}
                <img class="result-art" src={item.thumbnail} alt="" draggable="false" />
              {:else}
                <span class="result-art empty"><Icon name="wave" size={16} /></span>
              {/if}
              <span class="result-text">
                <span class="result-line">
                  <span class="result-title">{item.title}</span>
                  {#if item.explicit}
                    <img
                      class="explicit"
                      src={explicitMark}
                      alt="Explicit"
                      title="Explicit"
                      draggable="false"
                    />
                  {/if}
                </span>
                <span class="result-sub">{item.subtitle}</span>
              </span>
              <span class="result-kind">
                {#if item.durationSeconds > 0}
                  {clock(item.durationSeconds)}
                {:else}
                  {item.kind}
                {/if}
              </span>
              {#if !item.videoId}
                <span class="result-action"><Icon name="next" size={13} /></span>
              {/if}
            </button>
            {#if item.videoId}
              <button
                class="row-get"
                title="Download into your library"
                onclick={() => item.videoId && get(item.videoId)}
              >
                <Icon name="download" size={14} /></button
              >
            {/if}
          </div>
        {/each}
      </div>
    {:else if searched && !busy}
      <p class="note">Nothing came back for that search.</p>
    {:else if !searched && !home}
      <p class="note">
        Pick a song, album, artist or playlist. Anything you download lands in your library right
        away.
      </p>
    {/if}
  </div>
</section>

<style>
  @keyframes coffee-rise {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  .view {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    padding: 0 var(--gutter) 14px;
    flex-wrap: wrap;
  }

  .titles h2 {
    font-family: var(--font-display);
    font-size: 26px;
    font-weight: 640;
    letter-spacing: -0.02em;
    color: var(--text-primary);
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.55);
  }

  .titles p {
    font-size: 12px;
    color: var(--text-secondary);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.6);
  }

  .search {
    position: relative;
    display: flex;
    align-items: center;
    gap: 9px;
    height: 36px;
    padding: 0 12px;
    min-width: 300px;
    border-radius: var(--r-pill);
    color: var(--text-muted);
    isolation: isolate;
    transition:
      color var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .search :global(.search-glass) {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
  }

  .search-mark {
    display: grid;
    place-items: center;
    position: relative;
  }

  .search-clear {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    flex: none;
    border-radius: var(--r-pill);
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.14);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
    transition:
      background var(--dur-fast) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .search-clear:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.26);
    transform: scale(1.08);
  }

  .search-clear:active {
    transform: scale(0.92);
  }

  .search:focus-within {
    color: var(--text-primary);
    transform: scale(1.012);
  }

  .search input {
    flex: 1;
    min-width: 0;
    background: none;
    border: none;
    outline: none;
    font: inherit;
    font-size: 13px;
    color: var(--text-primary);
    user-select: text;
  }

  .search input::placeholder {
    color: var(--text-muted);
  }

  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--gutter) 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .note {
    font-size: 12px;
    color: var(--text-muted);
  }

  .error-line {
    font-size: 12px;
    color: #e0696d;
  }

  .setup {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    max-width: 480px;
    padding: 20px;
    border-radius: var(--r-md);
    background-color: var(--glass-tint-strong);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter);
    -webkit-backdrop-filter: var(--glass-filter);
    box-shadow: var(--glass-edge), var(--glass-shadow);
    animation: coffee-fluid-in var(--dur-slow) var(--ease-out-expo) both;
  }

  .setup-mark {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: var(--r-md);
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .setup h3 {
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 620;
    color: var(--text-primary);
  }

  .setup p {
    font-size: 12.5px;
    color: var(--text-secondary);
    line-height: 1.45;
  }

  .action {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 15px;
    border-radius: var(--r-pill);
    font-size: 12.5px;
    font-weight: 600;
    color: var(--accent-contrast);
    background: var(--accent);
    box-shadow:
      0 6px 18px rgba(0, 0, 0, 0.3),
      inset 0 1px 0 rgba(255, 255, 255, 0.9),
      inset 0 -6px 12px rgba(0, 0, 0, 0.08);
    transition:
      transform 360ms var(--ease-spring),
      opacity var(--dur-fast) var(--ease-smooth);
  }

  .action:hover:not(:disabled) {
    transform: translateY(-1px) scale(1.045);
  }

  .action:active:not(:disabled) {
    transform: scale(0.96);
  }

  .action:disabled {
    opacity: 0.45;
  }

  .ghost {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 13px;
    border-radius: var(--r-pill);
    font-size: 12px;
    font-weight: 550;
    color: var(--text-secondary);
    background-color: rgba(255, 255, 255, 0.07);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background-color var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .ghost:hover {
    color: var(--text-primary);
    background-color: rgba(255, 255, 255, 0.14);
    transform: translateY(-1px);
  }

  .ghost:active {
    transform: scale(0.96);
  }

  .filters {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .filter {
    height: 28px;
    padding: 0 12px;
    border-radius: var(--r-pill);
    font-size: 12px;
    color: var(--text-secondary);
    background-color: rgba(0, 0, 0, 0.24);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background-color var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .filter:hover {
    color: var(--text-primary);
    transform: translateY(-1px);
  }

  .filter.is-active {
    color: var(--text-primary);
    background-color: rgba(255, 255, 255, 0.16);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.5),
      inset 0 0 0 1px rgba(255, 255, 255, 0.2),
      0 6px 16px rgba(0, 0, 0, 0.28);
  }

  .results > .result {
    animation: coffee-rise 380ms var(--ease-out-expo) backwards;
  }

  .results > .result:nth-child(2) { animation-delay: 20ms; }
  .results > .result:nth-child(3) { animation-delay: 40ms; }
  .results > .result:nth-child(4) { animation-delay: 60ms; }
  .results > .result:nth-child(5) { animation-delay: 80ms; }
  .results > .result:nth-child(n + 6) { animation-delay: 100ms; }

  .result {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 8px 3px 4px;
    border-radius: var(--r-sm);
    transition:
      background var(--dur-fast) var(--ease-smooth),
      transform 320ms var(--ease-fluid),
      box-shadow var(--dur-base) var(--ease-smooth);
    contain: content;
    will-change: transform;
  }

  .result:hover {
    background: rgba(255, 255, 255, 0.07);
    transform: translateX(3px);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
  }

  .result-open {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 0;
    text-align: left;
  }

  .result.is-current .result-title {
    color: var(--accent);
  }

  .result-art {
    width: 44px;
    height: 44px;
    flex: none;
    border-radius: var(--r-xs);
    object-fit: cover;
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .result-art.empty {
    display: grid;
    place-items: center;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.06);
  }

  .result-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .result-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .explicit {
    flex: none;
    width: 15px;
    height: 15px;
    border-radius: 3px;
    object-fit: contain;
    opacity: 0.92;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.16);
  }

  .result-title {
    font-size: 13px;
    font-weight: 550;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-sub {
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-kind {
    flex: none;
    font-family: var(--font-mono);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .result-action {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    border-radius: var(--r-pill);
    color: var(--text-secondary);
    opacity: 0.55;
    transition: opacity var(--dur-fast) var(--ease-smooth);
  }

  .detail {
    display: flex;
    flex-direction: column;
    gap: 14px;
    animation: coffee-rise 460ms var(--ease-out-expo) backwards;
  }

  .detail-head {
    display: flex;
    align-items: flex-end;
    gap: 16px;
  }

  .detail-art {
    width: 132px;
    height: 132px;
    flex: none;
    border-radius: var(--r-md);
    object-fit: cover;
    box-shadow: var(--shadow-lg), inset 0 0 0 1px rgba(255, 255, 255, 0.18);
    animation: coffee-fluid-in var(--dur-slow) var(--ease-out-expo) both;
    transition: transform 520ms var(--ease-spring);
  }

  .detail-art:hover {
    transform: scale(1.03) rotate(-0.6deg);
  }

  .detail-text {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 4px;
  }

  .detail-kind {
    font-size: 10px;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .detail-text h3 {
    font-family: var(--font-display);
    font-size: 24px;
    font-weight: 640;
    letter-spacing: -0.02em;
    color: var(--text-primary);
  }

  .detail-sub {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .detail-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
  }

  .chips {
    display: flex;
    gap: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .chip {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    padding: 5px 12px 5px 5px;
    border-radius: var(--r-pill);
    font-size: 12px;
    color: var(--text-secondary);
    background-color: rgba(0, 0, 0, 0.26);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background-color var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .chip:hover {
    color: var(--text-primary);
    background-color: rgba(255, 255, 255, 0.13);
    transform: translateY(-1px);
  }

  .chip img {
    width: 24px;
    height: 24px;
    border-radius: var(--r-pill);
    object-fit: cover;
  }

  .chip-year {
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .row-get {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    border-radius: var(--r-pill);
    color: var(--text-secondary);
    background-color: rgba(0, 0, 0, 0.06);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    transition:
      transform 340ms var(--ease-spring),
      color var(--dur-fast) var(--ease-smooth),
      background-color var(--dur-base) var(--ease-smooth);
  }

  .row-get:hover:not(:disabled) {
    color: var(--text-primary);
    background-color: rgba(255, 255, 255, 0.14);
    transform: scale(1.1);
  }

  .row-get:disabled {
    opacity: 0.35;
  }

  .home-shelves {
    display: flex;
    flex-direction: column;
    gap: 26px;
    margin-top: 4px;
  }

  .home-shelves > .shelf {
    animation: coffee-rise 520ms var(--ease-out-expo) backwards;
  }

  .home-shelves > .shelf:nth-child(2) {
    animation-delay: 70ms;
  }

  .home-shelves > .shelf:nth-child(3) {
    animation-delay: 140ms;
  }

  .home-shelves > .shelf:nth-child(4) {
    animation-delay: 210ms;
  }

  .shelf {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .shelf-head {
    display: flex;
    align-items: baseline;
    gap: 10px;
    flex-wrap: wrap;
  }

  .shelf-head h3 {
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: 660;
    letter-spacing: -0.02em;
    color: var(--text-primary);
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.45);
  }

  .shelf-head p {
    font-size: 12px;
    color: var(--text-muted);
  }

  .shelf-items {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(148px, 1fr));
    gap: 14px;
  }

  .shelf-items > .card {
    animation: coffee-rise 480ms var(--ease-out-expo) backwards;
  }

  .shelf-items > .card:nth-child(1) { animation-delay: 30ms; }
  .shelf-items > .card:nth-child(2) { animation-delay: 60ms; }
  .shelf-items > .card:nth-child(3) { animation-delay: 90ms; }
  .shelf-items > .card:nth-child(4) { animation-delay: 120ms; }
  .shelf-items > .card:nth-child(5) { animation-delay: 150ms; }
  .shelf-items > .card:nth-child(6) { animation-delay: 180ms; }
  .shelf-items > .card:nth-child(n + 7) { animation-delay: 210ms; }

  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: 10px;
    border-radius: var(--r-md);
    background-color: var(--glass-tint);
    background-image: var(--glass-sheen);
    box-shadow: var(--glass-edge);
    transition:
      background-color var(--dur-base) var(--ease-smooth),
      transform 340ms var(--ease-spring),
      box-shadow var(--dur-base) var(--ease-smooth);
    contain: content;
    will-change: transform;
  }

  .card:hover {
    background-color: var(--glass-tint-strong);
    transform: translateY(-4px);
    box-shadow: var(--glass-edge), 0 18px 34px rgba(0, 0, 0, 0.4);
  }

  .card-open {
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: 100%;
    min-width: 0;
    text-align: left;
  }

  .card-art-wrap {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 1;
    border-radius: var(--r-sm);
    overflow: hidden;
    box-shadow: 0 10px 24px rgba(0, 0, 0, 0.35), inset 0 0 0 1px rgba(255, 255, 255, 0.08);
  }

  .card-art {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 520ms var(--ease-spring);
  }

  .card:hover .card-art {
    transform: scale(1.06);
  }

  .card-art.empty {
    display: grid;
    place-items: center;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.06);
  }

  .card-play {
    position: absolute;
    right: 8px;
    bottom: 8px;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: var(--r-pill);
    color: var(--accent-contrast);
    background: var(--accent);
    box-shadow: 0 10px 22px rgba(0, 0, 0, 0.45);
    opacity: 0;
    transform: translateY(8px) scale(0.9);
    transition:
      opacity var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .card:hover .card-play {
    opacity: 1;
    transform: none;
  }

  .card-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .card-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card-sub {
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card.is-current .card-title {
    color: var(--accent);
  }

  .card-get {
    position: absolute;
    top: 16px;
    right: 16px;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: var(--r-pill);
    color: var(--text-primary);
    background-color: rgba(0, 0, 0, 0.55);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    opacity: 0;
    transform: translateY(-6px);
    transition:
      opacity var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring),
      background-color var(--dur-fast) var(--ease-smooth);
  }

  .card:hover .card-get {
    opacity: 1;
    transform: none;
  }

  .card-get:hover {
    background-color: rgba(255, 255, 255, 0.2);
  }
</style>