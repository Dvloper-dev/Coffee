<script lang="ts">
  import Icon from "./Icon.svelte";
  import TrackRow from "./TrackRow.svelte";
  import { app } from "../state.svelte";
  import type { Track } from "../api";

  interface MenuState {
    track: Track;
    x: number;
    y: number;
  }

  const EDGE = 8;

  let menu = $state<MenuState | null>(null);
  let menuEl = $state<HTMLDivElement | null>(null);
  let confirmDelete = $state(false);

  $effect(() => {
    if (!menu || !menuEl) {
      return;
    }
    const rect = menuEl.getBoundingClientRect();
    const x = Math.max(EDGE, Math.min(menu.x, window.innerWidth - rect.width - EDGE));
    const y = Math.max(EDGE, Math.min(menu.y, window.innerHeight - rect.height - EDGE));
    if (x !== menu.x || y !== menu.y) {
      menu = { ...menu, x, y };
    }
  });

  const tracks = $derived(app.filtered);
  const bare = $derived(tracks.length === 0 && app.query.trim().length === 0);
  const currentPlaylistName = $derived(
    app.playlists.find((item) => item.id === app.activePlaylistId)?.name ?? "Playlist"
  );

  function openMenu(track: Track, event: MouseEvent) {
    event.stopPropagation();
    menu = { track, x: event.clientX, y: event.clientY };
  }

  function closeMenu() {
    menu = null;
    confirmDelete = false;
  }

  async function addTo(playlistId: number) {
    if (menu) {
      await app.addTracks(playlistId, [menu.track.id]);
    }
    closeMenu();
  }

  async function remove(hard: boolean) {
    if (menu) {
      await app.remove(menu.track, hard);
    }
    closeMenu();
  }
</script>

<svelte:window
  onclick={closeMenu}
  onkeydown={(event) => {
    if (event.key === "Escape") {
      closeMenu();
    }
  }}
/>

{#if !bare}
  <section class="view">
    <header class="head">
      <div class="titles">
        <h2>{app.activePlaylistId === null ? "Library" : currentPlaylistName}</h2>
      </div>

      <div class="actions">
        <div class="search">
          <Icon name="search" size={15} />
          <input
            type="text"
            placeholder="Search title, artist, album"
            bind:value={app.query}
            spellcheck="false"
          />
        </div>
      </div>
    </header>

    <div class="list">
      {#each tracks as track, index (track.id)}
        <TrackRow
          {track}
          {index}
          active={app.current?.id === track.id}
          playing={app.playing}
          onPlay={() => app.play(track, tracks)}
          onFavorite={() => app.toggleFavorite(track)}
          onMenu={(event) => openMenu(track, event)}
        />
      {/each}
    </div>
  </section>
{/if}

{#if menu}
  <div class="menu" style="left: {menu.x}px; top: {menu.y}px" bind:this={menuEl}>
    <button onclick={() => app.play(menu!.track, tracks)}>
      <Icon name="play" size={14} /> Play now
    </button>
    {#if app.playlists.length > 0}
      <div class="sep"></div>
      <p class="label">Add to playlist</p>
      {#each app.playlists as playlist (playlist.id)}
        <button onclick={() => addTo(playlist.id)}>
          <Icon name="playlists" size={14} />
          {playlist.name}
        </button>
      {/each}
    {/if}
    <div class="sep"></div>
    {#if app.activePlaylistId !== null}
      <button
        onclick={() => {
          if (menu && app.activePlaylistId !== null) {
            void app.removeTrackFromPlaylist(app.activePlaylistId, menu.track.id);
          }
          closeMenu();
        }}
      >
        <Icon name="close" size={14} /> Remove from playlist
      </button>
    {/if}
    <button onclick={() => remove(false)}>
      <Icon name="close" size={14} /> Hide from library
    </button>
    <button
      class="danger"
      class:armed={confirmDelete}
      onclick={(event) => {
        if (!confirmDelete) {
          event.stopPropagation();
          confirmDelete = true;
          return;
        }
        void remove(true);
      }}
    >
      <Icon name="trash" size={14} />
      {confirmDelete ? "Click again to delete from disk" : "Delete file"}
    </button>
  </div>
{/if}

<style>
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

  .actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 36px;
    padding: 0 12px;
    min-width: 260px;
    border-radius: var(--r-pill);
    color: var(--text-muted);
    background-color: rgba(0, 0, 0, 0.28);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter);
    -webkit-backdrop-filter: var(--glass-filter);
    box-shadow: var(--glass-edge), 0 10px 26px rgba(0, 0, 0, 0.28);
    transition:
      background-color var(--dur-base) var(--ease-smooth),
      box-shadow var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .search:focus-within {
    color: var(--text-primary);
    background-color: rgba(0, 0, 0, 0.42);
    box-shadow: var(--glass-edge), 0 16px 36px rgba(0, 0, 0, 0.4);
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

  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 calc(var(--gutter) - 10px) 10px;
  }

  .menu {
    position: fixed;
    z-index: 70;
    min-width: 206px;
    max-height: 60vh;
    overflow-y: auto;
    padding: 6px;
    border-radius: var(--r-md);
    background-color: var(--glass-tint-strong);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter);
    -webkit-backdrop-filter: var(--glass-filter);
    box-shadow: var(--glass-edge), var(--glass-lift);
    animation: coffee-fluid-in 220ms var(--ease-out-expo) both;
  }

  .menu button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    border-radius: var(--r-xs);
    font-size: 12.5px;
    color: var(--text-secondary);
    text-align: left;
    transition:
      background var(--dur-instant) var(--ease-smooth),
      color var(--dur-instant) var(--ease-smooth);
  }

  .menu button:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.1);
  }

  .menu button.danger:hover,
  .menu button.danger.armed {
    color: #fff;
    background: #b4262a;
  }

  .sep {
    height: 1px;
    margin: 5px 4px;
    background: var(--border);
  }

  .label {
    padding: 4px 10px;
    font-size: 10.5px;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
</style>
