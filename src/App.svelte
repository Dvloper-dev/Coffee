<script lang="ts">
  import { onMount } from "svelte";
  import TitleBar from "./lib/components/TitleBar.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Splash from "./lib/components/Splash.svelte";
  import LibraryView from "./lib/components/LibraryView.svelte";
  import PlaylistsView from "./lib/components/PlaylistsView.svelte";
  import DownloadView from "./lib/components/DownloadView.svelte";
  import SettingsView from "./lib/components/SettingsView.svelte";
  import LyricsPanel from "./lib/components/LyricsPanel.svelte";
  import PlayerBar from "./lib/components/PlayerBar.svelte";
  import { app } from "./lib/state.svelte";
  import {
    initialUpdateState,
    restartIntoUpdate,
    watchForUpdates,
    type UpdateState
  } from "./lib/updater";
  import {
    applyTone,
    decodeImage,
    loadBundledBackground,
    loadDefaultBackground,
    readBackgroundInfo,
    readImageTone,
    toAssetUrl,
    type BackgroundInfo
  } from "./lib/theme";

  const MIN_SPLASH_MS = 1500;
  const SETTLE_MS = 420;
  const FADE_MS = 240;
  const IDLE_MS = 2600;
  const EDGE_LEFT = 120;
  const EDGE_TOP = 70;
  const EDGE_BOTTOM = 130;

  let active = $state("home");
  let background = $state<BackgroundInfo | null>(null);
  let imageUrl = $state("");
  let ready = $state(false);
  let failure = $state("");
  let splashPhase = $state<"loading" | "settling" | "leaving">("loading");
  let splashGone = $state(false);
  let status = $state("Checking for updates and getting stuff ready");

  let chrome = $state(true);
  let pinned = $state(false);
  let idleTimer = 0;
  let update = $state<UpdateState>({ ...initialUpdateState });

  const bg = $derived(app.settings?.background ?? null);
  const canHide = $derived(active === "home" && !app.lyricsOpen && !pinned);
  const currentLine = $derived(
    app.lyricsIndex >= 0 ? (app.lyricsLines[app.lyricsIndex]?.text ?? "") : ""
  );
  const nextLine = $derived(
    app.lyricsIndex >= 0 ? (app.lyricsLines[app.lyricsIndex + 1]?.text ?? "") : ""
  );

  function wait(ms: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  function scheduleHide(): void {
    clearTimeout(idleTimer);
    if (!canHide) {
      return;
    }
    idleTimer = window.setTimeout(() => {
      if (canHide) {
        chrome = false;
      }
    }, IDLE_MS);
  }

  function wake(): void {
    chrome = true;
    scheduleHide();
  }

  function onPointerMove(event: PointerEvent): void {
    pinned =
      event.clientX < EDGE_LEFT ||
      event.clientY < EDGE_TOP ||
      event.clientY > window.innerHeight - EDGE_BOTTOM;
    wake();
  }

  function onFocusIn(event: FocusEvent): void {
    const target = event.target as HTMLElement | null;
    if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) {
      pinned = true;
      wake();
    }
  }

  function onFocusOut(): void {
    pinned = false;
    scheduleHide();
  }

  $effect(() => {
    if (!canHide) {
      chrome = true;
      clearTimeout(idleTimer);
    } else {
      scheduleHide();
    }
  });

  async function applyBackground(info: BackgroundInfo): Promise<void> {
    const url = toAssetUrl(info.path);
    applyTone(await readImageTone(info.path));
    await decodeImage(url);
    background = info;
    imageUrl = url;
  }

  async function changeBackground(path: string | null): Promise<void> {
    try {
      const info = path === null ? await loadBundledBackground() : await readBackgroundInfo(path);
      await applyBackground(info);
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  async function boot(): Promise<void> {
    const started = performance.now();

    watchForUpdates((patch) => {
      update = { ...update, ...patch };
    });

    try {
      await app.init();
      status = "Reading your library";
      const info = await loadDefaultBackground();
      await applyBackground(info);
    } catch (error) {
      failure = error instanceof Error ? error.message : String(error);
    }

    const elapsed = performance.now() - started;
    if (elapsed < MIN_SPLASH_MS) {
      await wait(MIN_SPLASH_MS - elapsed);
    }

    ready = true;
    splashPhase = "settling";
    await wait(SETTLE_MS);
    splashPhase = "leaving";
    await wait(FADE_MS);
    splashGone = true;
  }

  function onKey(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) {
      return;
    }
    if (event.code === "Space") {
      event.preventDefault();
      void app.toggle();
    }
    if (event.code === "ArrowRight" && event.ctrlKey) {
      void app.next();
    }
    if (event.code === "ArrowLeft" && event.ctrlKey) {
      void app.previous();
    }
    if (event.key.toLowerCase() === "l" && event.ctrlKey) {
      app.lyricsOpen = !app.lyricsOpen;
    }
    wake();
  }

  onMount(() => {
    void boot();
  });
</script>

<svelte:window
  onkeydown={onKey}
  onpointermove={onPointerMove}
  onpointerdown={wake}
  onwheel={wake}
  onfocusin={onFocusIn}
  onfocusout={onFocusOut}
/>

<div class="shell">
  <div
    class="backdrop"
    data-tauri-drag-region
    class:ready
    style="--focal-x: {bg?.focalX ?? 50}%; --focal-y: {bg?.focalY ?? 50}%; --bg-blur: {bg?.blur ??
      0}px; --bg-brightness: {bg?.brightness ?? 1}"
  >
    {#if imageUrl}
      <img src={imageUrl} alt="" draggable="false" />
    {/if}
  </div>

  <div class="layout chrome" class:dim={!chrome}>
    <Sidebar {active} onNavigate={(id) => (active = id)} />

    <main class="main">
      <div class="surface">
        {#if active === "home"}
          <div class="home-spacer" data-tauri-drag-region></div>
        {:else if active === "library"}
          <LibraryView />
        {:else if active === "playlists"}
          <PlaylistsView />
        {:else if active === "download"}
          <DownloadView />
        {:else}
          <SettingsView onBackground={changeBackground} />
        {/if}

        {#if app.lyricsOpen}
          <LyricsPanel />
        {/if}
      </div>
    </main>
  </div>

  <div class="dock chrome" class:dim={!chrome}>
    <PlayerBar />
  </div>

  <div class="chrome" class:dim={!chrome}>
    <TitleBar />
  </div>

  {#if active === "home"}
    <div class="stage">
      {#if currentLine}
        {#key app.lyricsIndex}
          <p class="line">{currentLine}</p>
        {/key}
        {#if nextLine}
          <p class="line-next">{nextLine}</p>
        {/if}
      {:else if app.current}
        <div class="idle">
          <p class="idle-title">{app.current.title}</p>
          <p class="idle-artist">{app.current.artist || "Unknown artist"}</p>
        </div>
      {/if}
    </div>
  {/if}

  {#if !splashGone}
    <Splash phase={splashPhase} {status} />
  {/if}

  {#if app.toasts.length > 0}
    <div class="toasts">
      {#each app.toasts as toast (toast.id)}
        <div class="toast" class:error={toast.tone === "error"} class:ok={toast.tone === "success"}>
          {toast.message}
        </div>
      {/each}
    </div>
  {/if}

  {#if failure && splashGone}
    <div class="failure">{failure}</div>
  {/if}

  {#if splashGone && (update.stage === "downloading" || update.stage === "ready")}
    <div class="update">
      {#if update.stage === "downloading"}
        <span class="update-text">Downloading {update.version}</span>
        <div class="update-track"><span style="width: {update.percent}%"></span></div>
      {:else}
        <span class="update-text">{update.message}</span>
        <button onclick={() => void restartIntoUpdate()}>Restart</button>
        <button class="muted" onclick={() => (update = { ...update, stage: "idle" })}>Later</button>
      {/if}
    </div>
  {/if}

  <span class="credit">{background?.name ?? ""}</span>
</div>

<style>
  .shell {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    background: transparent;
    overflow: hidden;
  }

  .backdrop {
    position: absolute;
    inset: -1px;
    z-index: 0;
    background: var(--surface-sunken);
    opacity: 0;
    transform: scale(1.05);
    transition:
      opacity var(--dur-slower) var(--ease-smooth),
      transform 1600ms var(--ease-out-expo);
  }

  .backdrop.ready {
    opacity: 1;
    transform: none;
  }

  .backdrop img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: var(--focal-x, 50%) var(--focal-y, 50%);
    display: block;
    filter: blur(var(--bg-blur, 0px)) brightness(var(--bg-brightness, 1));
    user-select: none;
    -webkit-user-drag: none;
  }

  .layout {
    position: relative;
    z-index: 2;
    display: flex;
    flex: 1;
    min-height: 0;
    width: 100%;
  }

  .dock {
    position: relative;
    z-index: 5;
    flex: none;
  }

  .chrome {
    opacity: 1;
    transform: none;
    transition:
      opacity 520ms var(--ease-smooth),
      transform 520ms var(--ease-out-expo),
      filter 520ms var(--ease-smooth);
  }

  .chrome.dim {
    opacity: 0;
    transform: translateY(6px) scale(0.995);
    filter: blur(2px);
    pointer-events: none;
  }

  .home-spacer {
    flex: 1;
  }

  .stage {
    position: absolute;
    inset: calc(var(--titlebar-h) + 20px) 8% 110px;
    z-index: 4;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    text-align: center;
    pointer-events: none;
  }

  .line {
    font-family: var(--font-display);
    font-size: clamp(26px, 4.4vw, 54px);
    font-weight: 660;
    letter-spacing: -0.028em;
    line-height: 1.16;
    max-width: 18ch;
    color: var(--text-primary);
    text-shadow: 0 4px 30px rgba(0, 0, 0, 0.78);
    animation: line-in 460ms var(--ease-out-expo) both;
  }

  @keyframes line-in {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.985);
      filter: blur(5px);
    }
    to {
      opacity: 1;
      transform: none;
      filter: blur(0);
    }
  }

  .line-next {
    font-family: var(--font-display);
    font-size: clamp(14px, 1.8vw, 21px);
    font-weight: 560;
    letter-spacing: -0.012em;
    max-width: 26ch;
    color: var(--text-primary);
    opacity: 0.32;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.8);
    transition: opacity var(--dur-base) var(--ease-smooth);
  }

  .idle {
    display: flex;
    flex-direction: column;
    gap: 4px;
    animation: coffee-rise 620ms var(--ease-out-expo) both;
  }

  .idle-title {
    font-family: var(--font-display);
    font-size: clamp(24px, 3.4vw, 40px);
    font-weight: 650;
    letter-spacing: -0.025em;
    color: var(--text-primary);
    text-shadow: 0 3px 26px rgba(0, 0, 0, 0.76);
  }

  .idle-artist {
    font-size: 13px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-secondary);
    text-shadow: 0 2px 16px rgba(0, 0, 0, 0.8);
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    padding-top: calc(var(--titlebar-h) + 8px);
  }

  .surface {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 12px;
    padding-right: var(--gutter);
    padding-bottom: 4px;
  }

  .toasts {
    position: absolute;
    left: 50%;
    bottom: 100px;
    z-index: 75;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    pointer-events: none;
  }

  .toast {
    padding: 9px 17px;
    border-radius: var(--r-pill);
    font-size: 12.5px;
    color: var(--text-primary);
    background: rgba(10, 10, 10, 0.92);
    box-shadow: var(--shadow-md), inset 0 0 0 1px var(--border);
    animation: coffee-rise var(--dur-base) var(--ease-out-expo) both;
  }

  .toast.ok {
    box-shadow: var(--shadow-md), inset 0 0 0 1px rgba(255, 255, 255, 0.3);
  }

  .toast.error {
    color: #fff;
    background: #b4262a;
  }

  .failure {
    position: absolute;
    left: 50%;
    bottom: 100px;
    z-index: 80;
    transform: translateX(-50%);
    padding: 9px 16px;
    border-radius: var(--r-pill);
    font-size: 12px;
    color: #fff;
    background: #b4262a;
    box-shadow: var(--shadow-md);
  }

  .update {
    position: absolute;
    right: var(--gutter);
    bottom: 100px;
    z-index: 78;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px 10px 16px;
    border-radius: var(--r-pill);
    background: rgba(10, 10, 10, 0.92);
    box-shadow: var(--shadow-md), inset 0 0 0 1px var(--border);
    animation: coffee-rise var(--dur-base) var(--ease-out-expo) both;
  }

  .update-text {
    font-size: 12.5px;
    color: var(--text-primary);
    white-space: nowrap;
  }

  .update-track {
    width: 90px;
    height: 4px;
    border-radius: var(--r-pill);
    background: rgba(255, 255, 255, 0.16);
    overflow: hidden;
  }

  .update-track span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width var(--dur-base) var(--ease-smooth);
  }

  .update button {
    height: 26px;
    padding: 0 13px;
    border-radius: var(--r-pill);
    font-size: 12px;
    font-weight: 600;
    color: var(--accent-contrast);
    background: var(--accent);
    transition: transform var(--dur-fast) var(--ease-out-back);
  }

  .update button:hover {
    transform: scale(1.05);
  }

  .update button.muted {
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.1);
  }

  .credit {
    position: absolute;
    right: 10px;
    bottom: 4px;
    z-index: 4;
    font-size: 9.5px;
    letter-spacing: 0.08em;
    color: var(--text-muted);
    opacity: 0.6;
    pointer-events: none;
  }
</style>
