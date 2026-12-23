<script lang="ts">
  import Icon from "./Icon.svelte";
  import { app } from "../state.svelte";

  let container = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const index = app.lyricsIndex;
    if (!container || index < 0) {
      return;
    }
    const node = container.querySelector<HTMLElement>(`[data-line="${index}"]`);
    if (node) {
      node.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  });
</script>

<aside class="panel">
  <header>
    <h3><Icon name="lyrics" size={15} /> Lyrics</h3>
    <button onclick={() => (app.lyricsOpen = false)} aria-label="Close lyrics">
      <Icon name="close" size={15} />
    </button>
  </header>

  <div class="scroll" bind:this={container}>
    {#if app.lyricsLines.length > 0}
      <div class="synced">
        {#each app.lyricsLines as line, index (index)}
          <p
            data-line={index}
            class:active={index === app.lyricsIndex}
            class:past={index < app.lyricsIndex}
          >
            {line.text || " "}
          </p>
        {/each}
      </div>
    {:else if app.lyricsPlain}
      <pre class="plain">{app.lyricsPlain}</pre>
    {:else}
      <div class="empty">
        <p>
          {#if !app.settings?.lyricsEnabled}
            Lyrics lookup is off in Settings.
          {:else if app.current}
            No lyrics found for this track.
          {:else}
            Play something to see lyrics.
          {/if}
        </p>
      </div>
    {/if}
  </div>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    width: 320px;
    flex: none;
    height: 100%;
    border-radius: var(--r-md);
    background-color: var(--glass-tint-strong);
    background-image: var(--glass-sheen);
    backdrop-filter: var(--glass-filter);
    -webkit-backdrop-filter: var(--glass-filter);
    box-shadow: var(--glass-edge), var(--glass-lift);
    animation: panel-in 420ms var(--ease-spring) both;
    overflow: hidden;
  }

  @keyframes panel-in {
    from {
      opacity: 0;
      transform: translateX(26px) scale(0.97);
      filter: blur(6px);
    }
    to {
      opacity: 1;
      transform: none;
      filter: blur(0);
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 12px 10px 14px;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    font-family: var(--font-display);
    font-size: 13px;
    font-weight: 620;
    color: var(--text-primary);
  }

  header button {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: var(--r-xs);
    color: var(--text-muted);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  header button:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.12);
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 18px 40px;
    scroll-behavior: smooth;
  }

  .synced p {
    font-size: 15px;
    line-height: 1.5;
    padding: 7px 0;
    color: var(--text-muted);
    transition:
      color var(--dur-slow) var(--ease-smooth),
      transform var(--dur-slow) var(--ease-spring),
      opacity var(--dur-slow) var(--ease-smooth);
    transform-origin: left center;
    opacity: 0.55;
  }

  .synced p.past {
    opacity: 0.3;
  }

  .synced p.active {
    font-size: 17px;
    font-weight: 620;
    color: var(--text-primary);
    opacity: 1;
    transform: scale(1.02);
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.6);
  }

  .plain {
    font-family: var(--font-ui);
    font-size: 13.5px;
    line-height: 1.8;
    white-space: pre-wrap;
    color: var(--text-secondary);
  }

  .empty {
    display: grid;
    place-items: center;
    height: 70%;
    text-align: center;
    padding: 0 20px;
  }

  .empty p {
    font-size: 12.5px;
    color: var(--text-muted);
  }
</style>
