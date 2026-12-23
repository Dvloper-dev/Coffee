<script lang="ts">
  import Icon from "./Icon.svelte";
  import LiquidGlass from "./LiquidGlass.svelte";
  import { app } from "../state.svelte";
  import { assetUrl } from "../api";
  import type { IconName } from "../icons";

  interface NavItem {
    id: string;
    label: string;
    icon: IconName;
  }

  interface Props {
    active: string;
    onNavigate: (id: string) => void;
  }

  let { active, onNavigate }: Props = $props();

  const items: NavItem[] = [
    { id: "home", label: "Home", icon: "home" },
    { id: "library", label: "Library", icon: "library" },
    { id: "playlists", label: "Playlists", icon: "playlists" },
    { id: "download", label: "Download", icon: "download" },
    { id: "settings", label: "Settings", icon: "settings" }
  ];

  const activeIndex = $derived(Math.max(0, items.findIndex((item) => item.id === active)));
</script>

<aside class="sidebar">
  <LiquidGlass class="side-glass" radius={22} frost={0.16} />
  <nav class="nav" style="--active-index: {activeIndex}">
    <span class="indicator" aria-hidden="true"></span>
    {#each items as item (item.id)}
      <button
        class="nav-item"
        class:is-active={item.id === active}
        onclick={() => {
          if (item.id === "library") {
            void app.openPlaylist(null);
          }
          onNavigate(item.id);
        }}
      >
        <Icon name={item.icon} size={18} />
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>

  {#if app.playlists.length > 0}
    <div class="group">
      <p class="group-label">Playlists</p>
      <div class="group-list">
        {#each app.playlists as playlist (playlist.id)}
          <button
            class="chip"
            class:is-active={app.activePlaylistId === playlist.id && active === "library"}
            onclick={() => {
              void app.openPlaylist(playlist.id);
              onNavigate("library");
            }}
          >
            {#if playlist.coverPath}
              <img class="chip-cover" src={assetUrl(playlist.coverPath)} alt="" draggable="false" />
            {:else}
              <Icon name="playlists" size={15} />
            {/if}
            <span class="chip-name">{playlist.name}</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}

</aside>

<style>
  .sidebar {
    position: relative;
    z-index: 3;
    isolation: isolate;
    display: flex;
    flex-direction: column;
    width: var(--sidebar-w);
    flex: none;
    height: 100%;
    padding: calc(var(--titlebar-h) + 6px) 0 0;
    background: none;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.6);
    animation: coffee-slide-left var(--dur-slower) var(--ease-out-expo) both;
  }

  .sidebar :global(.side-glass) {
    position: absolute;
    inset: calc(var(--titlebar-h) + 4px) 6px 10px 10px;
    z-index: -1;
    pointer-events: none;
    animation: coffee-fluid-in var(--dur-slower) var(--ease-out-expo) both;
  }

  .sidebar :global(svg) {
    filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.6));
  }

  .nav {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 12px 10px;
  }

  .indicator {
    position: absolute;
    left: 12px;
    right: 12px;
    top: 6px;
    height: 38px;
    border-radius: var(--r-sm);
    background-color: rgba(255, 255, 255, 0.09);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.48),
      inset 0 0 0 1px rgba(255, 255, 255, 0.14),
      0 8px 22px rgba(0, 0, 0, 0.28);
    transform: translateY(calc(var(--active-index) * 40px));
    transition: transform 460ms var(--ease-spring);
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    height: 38px;
    padding: 0 12px;
    border-radius: var(--r-sm);
    font-size: 13.5px;
    font-weight: 500;
    color: var(--text-secondary);
    transition: color var(--dur-fast) var(--ease-smooth);
  }

  .nav-item:hover {
    color: var(--text-primary);
  }

  .nav-item :global(svg) {
    transition: transform 360ms var(--ease-spring);
  }

  .nav-item:hover :global(svg) {
    transform: scale(1.12);
  }

  .nav-item:active :global(svg) {
    transform: scale(0.92);
  }

  .nav-item.is-active {
    color: var(--text-primary);
  }

  .group {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px 12px 0;
    overflow: hidden;
  }

  .group-label {
    padding: 0 12px;
    font-size: 10px;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .group-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding-bottom: 10px;
  }

  .chip {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 12px;
    border-radius: var(--r-sm);
    font-size: 12.5px;
    color: var(--text-muted);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .chip:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.09);
  }

  .chip.is-active {
    color: var(--text-primary);
    background-color: rgba(255, 255, 255, 0.1);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.34),
      inset 0 0 0 1px rgba(255, 255, 255, 0.12);
  }

  .chip-name {
    flex: 1;
    min-width: 0;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chip-cover {
    width: 22px;
    height: 22px;
    flex: none;
    border-radius: 5px;
    object-fit: cover;
    box-shadow: inset 0 0 0 1px var(--border);
  }
</style>
