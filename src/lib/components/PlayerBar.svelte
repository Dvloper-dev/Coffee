<script lang="ts">
  import Icon from "./Icon.svelte";
  import LiquidGlass from "./LiquidGlass.svelte";
  import { app } from "../state.svelte";
  import { assetUrl } from "../api";
  import { bassLabel, clock, speedLabel } from "../format";

  let scrubbing = $state(false);
  let scrubRatio = $state(0);

  const track = $derived(app.current);
  const art = $derived(track?.artPath ? assetUrl(track.artPath) : (track?.coverUrl ?? null));
  const ratio = $derived(
    scrubbing
      ? scrubRatio
      : app.durationMs > 0
        ? Math.min(1, app.positionMs / app.durationMs)
        : 0
  );
  const audio = $derived(app.settings?.audio ?? null);

  function ratioFrom(event: PointerEvent, element: HTMLElement): number {
    const rect = element.getBoundingClientRect();
    return Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width));
  }
</script>

<footer class="bar">
  <LiquidGlass class="bar-glass" radius={22} frost={0.12} />
  <div class="track">
    <div class="art" class:live={app.playing}>
      {#if art}
        <img src={art} alt="" draggable="false" />
      {:else}
        <Icon name="library" size={19} />
      {/if}
    </div>

    <div class="meta">
      <span class="title">{track?.title ?? "Nothing playing"}</span>
      <span class="artist">{track?.artist || (track ? "Unknown artist" : "Pick a track to begin")}</span>
    </div>

    {#if track}
      <button
        class="icon"
        class:on={track.favorite}
        onclick={() => app.toggleFavorite(track)}
        aria-label="Favorite"
      >
        <Icon name="heart" size={16} filled={track.favorite} />
      </button>
    {/if}
  </div>

  <div class="center">
    <div class="controls">
      <button
        class="icon"
        class:on={app.shuffle}
        onclick={() => app.toggleShuffle()}
        aria-label="Shuffle"
      >
        <Icon name="shuffle" size={16} />
      </button>

      <button class="icon step" onclick={() => app.previous()} aria-label="Previous">
        <Icon name="previous" size={18} />
      </button>

      <button class="play" onclick={() => app.toggle()} aria-label={app.playing ? "Pause" : "Play"}>
        {#key app.playing}
          <span class="glyph"><Icon name={app.playing ? "pause" : "play"} size={18} /></span>
        {/key}
      </button>

      <button class="icon step" onclick={() => app.next()} aria-label="Next">
        <Icon name="next" size={18} />
      </button>

      <button
        class="icon"
        class:on={app.repeat !== "off"}
        onclick={() => app.cycleRepeat()}
        aria-label="Repeat"
      >
        <Icon name="repeat" size={16} />
        {#if app.repeat === "one"}
          <span class="badge">1</span>
        {/if}
      </button>
    </div>

    <div class="scrub">
      <span class="time">{clock(app.positionMs)}</span>
      <div
        class="rail"
        style="--ratio: {ratio * 100}%"
        role="slider"
        tabindex="0"
        aria-label="Seek"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={Math.round(ratio * 100)}
        onpointerdown={(event) => {
          scrubbing = true;
          scrubRatio = ratioFrom(event, event.currentTarget);
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onpointermove={(event) => {
          if (scrubbing) {
            scrubRatio = ratioFrom(event, event.currentTarget);
          }
        }}
        onpointerup={(event) => {
          if (scrubbing) {
            app.seekTo(ratioFrom(event, event.currentTarget));
            scrubbing = false;
          }
        }}
        onpointercancel={() => (scrubbing = false)}
        onlostpointercapture={() => (scrubbing = false)}
        onkeydown={(event) => {
          if (event.key === "ArrowRight") {
            app.seekTo(ratio + 0.02);
          }
          if (event.key === "ArrowLeft") {
            app.seekTo(ratio - 0.02);
          }
        }}
      >
        <span class="fill"></span>
        <span class="knob"></span>
      </div>
      <span class="time">{clock(app.durationMs)}</span>
    </div>
  </div>

  <div class="right">
    {#if track && app.streaming && (app.videoAlt || app.trackKind === "video")}
      <div class="source">
        <button
          class:on={app.trackKind === "song"}
          onclick={() => app.switchSource("song")}
          disabled={app.trackKind === "song"}
        >
          Song
        </button>
        <button
          class:on={app.trackKind === "video"}
          onclick={() => app.switchSource("video")}
          disabled={!app.videoAlt}
        >
          Video
        </button>
      </div>
    {/if}

    {#if audio}
      <div class="chips">
        {#if audio.bass > 1.01 || audio.bass < 0.99}
          <span class="chip" class:hot={audio.bass > 4}>
            <Icon name="wave" size={12} />{bassLabel(audio.bass)}
          </span>
        {/if}
        {#if audio.speed !== 1}
          <span class="chip">{speedLabel(audio.speed)}</span>
        {/if}
        {#if audio.reverb > 0.01}
          <span class="chip">reverb</span>
        {/if}
      </div>
    {/if}

    <button
      class="icon"
      class:on={app.lyricsOpen}
      onclick={() => (app.lyricsOpen = !app.lyricsOpen)}
      aria-label="Lyrics"
    >
      <Icon name="lyrics" size={16} />
    </button>

    <div class="volume">
      <Icon name={(audio?.volume ?? 0) === 0 ? "volumeMute" : "volume"} size={16} />
      <div class="vol-rail" style="--ratio: {(audio?.volume ?? 0) * 100}%">
        <input
          type="range"
          min="0"
          max="1"
          step="0.01"
          value={audio?.volume ?? 0.7}
          oninput={(event) => app.patchAudio({ volume: Number(event.currentTarget.value) })}
          aria-label="Volume"
        />
      </div>
    </div>
  </div>
</footer>

<style>
  .bar {
    position: relative;
    z-index: 5;
    isolation: isolate;
    display: grid;
    grid-template-columns: minmax(200px, 1fr) minmax(360px, 1.6fr) minmax(200px, 1fr);
    align-items: center;
    gap: 18px;
    height: 84px;
    flex: none;
    padding: 0 var(--gutter);
    animation: coffee-rise var(--dur-slower) var(--ease-out-expo) 200ms both;
  }

  .bar :global(.bar-glass) {
    position: absolute;
    inset: 6px calc(var(--gutter) - 10px) 10px;
    z-index: -1;
    pointer-events: none;
  }

  .track {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .art {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    flex: none;
    border-radius: var(--r-sm);
    overflow: hidden;
    color: var(--text-muted);
    background: rgba(0, 0, 0, 0.45);
    box-shadow: inset 0 0 0 1px var(--border);
    transition: transform var(--dur-base) var(--ease-out-back);
  }

  .art.live {
    transform: scale(1.02);
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .title,
  .artist {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.7);
  }

  .title {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .artist {
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .center {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .icon {
    position: relative;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: var(--r-sm);
    color: var(--text-muted);
    filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.6));
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth),
      transform var(--dur-fast) var(--ease-out-back);
  }

  .icon.step {
    color: var(--text-secondary);
  }

  .icon:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.12);
    transform: translateY(-1px) scale(1.04);
  }

  .icon:active {
    transform: scale(0.9);
  }

  .icon.on {
    color: var(--text-primary);
  }

  .badge {
    position: absolute;
    right: 4px;
    bottom: 4px;
    font-family: var(--font-mono);
    font-size: 8px;
    line-height: 1;
    padding: 1px 2px;
    border-radius: 3px;
    color: var(--accent-contrast);
    background: var(--accent);
  }

  .play {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    margin: 0 4px;
    border-radius: var(--r-pill);
    color: var(--accent-contrast);
    background: var(--accent);
    box-shadow:
      0 8px 22px rgba(0, 0, 0, 0.46),
      inset 0 1px 0 rgba(255, 255, 255, 0.9),
      inset 0 -7px 14px rgba(0, 0, 0, 0.1);
    transition:
      transform 380ms var(--ease-spring),
      box-shadow 380ms var(--ease-smooth),
      filter var(--dur-fast) var(--ease-smooth);
  }

  .play:hover {
    transform: scale(1.07);
    filter: brightness(0.94);
  }

  .play:active {
    transform: scale(0.95);
  }

  .glyph {
    display: grid;
    place-items: center;
    animation: coffee-pop 200ms var(--ease-out-back) both;
  }

  .scrub {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
  }

  .time {
    font-family: var(--font-mono);
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.7);
    flex: none;
  }

  .rail {
    position: relative;
    flex: 1;
    height: 16px;
    display: flex;
    align-items: center;
    cursor: pointer;
    touch-action: none;
  }

  .rail::before {
    content: "";
    position: absolute;
    inset: auto 0;
    height: 4px;
    border-radius: var(--r-pill);
    background: rgba(255, 255, 255, 0.18);
  }

  .fill {
    position: absolute;
    left: 0;
    width: var(--ratio);
    height: 4px;
    border-radius: var(--r-pill);
    background: var(--accent);
  }

  .knob {
    position: absolute;
    left: var(--ratio);
    width: 11px;
    height: 11px;
    margin-left: -5.5px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    box-shadow: 0 1px 5px rgba(0, 0, 0, 0.6);
    opacity: 0;
    transform: scale(0.7);
    transition:
      opacity var(--dur-fast) var(--ease-smooth),
      transform var(--dur-fast) var(--ease-out-back);
  }

  .rail:hover .knob,
  .rail:focus-visible .knob {
    opacity: 1;
    transform: none;
  }

  .right {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .chips {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .source {
    display: inline-flex;
    align-items: center;
    padding: 2px;
    border-radius: var(--r-pill);
    background-color: rgba(0, 0, 0, 0.34);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
  }

  .source button {
    height: 22px;
    padding: 0 10px;
    border-radius: var(--r-pill);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-muted);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .source button {
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background-color var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-spring);
  }

  .source button.on {
    color: var(--accent-contrast);
    background: var(--accent);
    transform: scale(1.03);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.8);
  }

  .source button:disabled {
    opacity: 0.45;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    padding: 0 9px;
    border-radius: var(--r-pill);
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-secondary);
    background-color: rgba(0, 0, 0, 0.34);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter-soft);
    -webkit-backdrop-filter: var(--glass-filter-soft);
    box-shadow: var(--glass-edge);
    animation: coffee-pop 240ms var(--ease-spring) both;
  }

  .chip.hot {
    color: #f0a05a;
  }

  .volume {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-muted);
    filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.6));
  }

  .vol-rail {
    position: relative;
    width: 86px;
    height: 16px;
    display: flex;
    align-items: center;
  }

  .vol-rail::before,
  .vol-rail::after {
    content: "";
    position: absolute;
    left: 0;
    height: 4px;
    border-radius: var(--r-pill);
    pointer-events: none;
  }

  .vol-rail::before {
    right: 0;
    background: rgba(255, 255, 255, 0.18);
  }

  .vol-rail::after {
    width: var(--ratio);
    background: var(--text-primary);
  }

  .vol-rail input {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 16px;
    margin: 0;
    background: none;
    appearance: none;
    cursor: pointer;
  }

  .vol-rail input::-webkit-slider-thumb {
    appearance: none;
    width: 11px;
    height: 11px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-smooth);
  }

  .vol-rail:hover input::-webkit-slider-thumb {
    opacity: 1;
  }
</style>
