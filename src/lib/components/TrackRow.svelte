<script lang="ts">
  import Icon from "./Icon.svelte";
  import { assetUrl, type Track } from "../api";
  import { clock } from "../format";

  interface Props {
    track: Track;
    index: number;
    active: boolean;
    playing: boolean;
    onPlay: () => void;
    onFavorite: () => void;
    onMenu: (event: MouseEvent) => void;
  }

  let { track, index, active, playing, onPlay, onFavorite, onMenu }: Props = $props();

  const art = $derived(track.artPath ? assetUrl(track.artPath) : null);
</script>

<div
  class="row"
  class:active
  role="button"
  tabindex="0"
  ondblclick={onPlay}
  onkeydown={(event) => {
    if (event.key === "Enter") {
      onPlay();
    }
  }}
>
  <button class="index" onclick={onPlay} aria-label="Play {track.title}">
    {#if active && playing}
      <span class="bars"><i></i><i></i><i></i></span>
    {:else}
      <span class="number">{index + 1}</span>
      <span class="glyph"><Icon name="play" size={13} /></span>
    {/if}
  </button>

  <div class="art">
    {#if art}
      <img src={art} alt="" draggable="false" />
    {:else}
      <Icon name="library" size={15} />
    {/if}
  </div>

  <div class="main">
    <span class="title">{track.title}</span>
    <span class="artist">{track.artist || "Unknown artist"}</span>
  </div>

  <span class="album">{track.album}</span>

  <button class="icon" class:on={track.favorite} onclick={onFavorite} aria-label="Favorite">
    <Icon name="heart" size={15} filled={track.favorite} />
  </button>

  <span class="time">{clock(track.durationMs)}</span>

  <button class="icon" onclick={onMenu} aria-label="More">
    <Icon name="more" size={15} />
  </button>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: 34px 38px minmax(0, 1fr) minmax(0, 0.7fr) 34px 52px 34px;
    align-items: center;
    gap: 10px;
    height: 50px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    cursor: default;
    transition:
      background var(--dur-fast) var(--ease-smooth),
      transform 320ms var(--ease-fluid),
      box-shadow var(--dur-base) var(--ease-smooth);
  }

  .row:hover,
  .row:focus-visible {
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
    transform: translateX(3px);
    outline: none;
  }

  .row.active {
    background: rgba(255, 255, 255, 0.11);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.24),
      inset 0 0 0 1px rgba(255, 255, 255, 0.1);
  }

  .index {
    display: grid;
    place-items: center;
    height: 30px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    font-size: 12px;
  }

  .index .glyph {
    display: none;
    color: var(--text-primary);
  }

  .row:hover .index .number {
    display: none;
  }

  .row:hover .index .glyph {
    display: grid;
  }

  .bars {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 14px;
  }

  .bars i {
    width: 2px;
    background: var(--text-primary);
    border-radius: 1px;
    animation: bar 900ms var(--ease-in-out-circ) infinite alternate;
  }

  .bars i:nth-child(1) {
    height: 60%;
    animation-delay: 0ms;
  }

  .bars i:nth-child(2) {
    height: 100%;
    animation-delay: 160ms;
  }

  .bars i:nth-child(3) {
    height: 40%;
    animation-delay: 320ms;
  }

  @keyframes bar {
    from {
      transform: scaleY(0.35);
    }
    to {
      transform: scaleY(1);
    }
  }

  .art {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: var(--r-xs);
    overflow: hidden;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 0 0 1px var(--border);
    transition: transform 420ms var(--ease-spring);
  }

  .row:hover .art {
    transform: scale(1.06);
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .main {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .title,
  .artist,
  .album {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    font-size: 13.5px;
    font-weight: 550;
    color: var(--text-primary);
  }

  .artist {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .album {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .time {
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
    text-align: right;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: var(--r-xs);
    color: var(--text-muted);
    opacity: 0;
    transition:
      opacity var(--dur-fast) var(--ease-smooth),
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .row:hover .icon,
  .icon.on {
    opacity: 1;
  }

  .icon:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.1);
  }

  .icon.on {
    color: var(--text-primary);
  }
</style>
