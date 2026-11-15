<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Icon from "./Icon.svelte";

  const appWindow = getCurrentWindow();
  let maximized = $state(false);

  async function syncState() {
    maximized = await appWindow.isMaximized();
  }

  async function toggleMaximize() {
    await appWindow.toggleMaximize();
    await syncState();
  }

  $effect(() => {
    void syncState();
    const unlisten = appWindow.onResized(() => void syncState());
    return () => {
      void unlisten.then((fn) => fn());
    };
  });
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <span class="wordmark">Coffee</span>
  </div>

  <div class="controls">
    <button class="ctl" onclick={() => appWindow.minimize()} aria-label="Minimize">
      <Icon name="minimize" size={15} />
    </button>
    <button class="ctl" onclick={toggleMaximize} aria-label={maximized ? "Restore" : "Maximize"}>
      <Icon name={maximized ? "restore" : "maximize"} size={14} />
    </button>
    <button class="ctl danger" onclick={() => appWindow.close()} aria-label="Close">
      <Icon name="close" size={15} />
    </button>
  </div>
</header>

<style>
  .titlebar {
    position: absolute;
    inset: 0 0 auto 0;
    height: var(--titlebar-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-left: 18px;
    z-index: 40;
    pointer-events: none;
  }

  .brand,
  .controls {
    pointer-events: auto;
  }

  .brand {
    display: flex;
    align-items: center;
    color: var(--text-primary);
    animation: coffee-slide-left var(--dur-slow) var(--ease-out-expo) both;
  }

  .wordmark {
    display: block;
    font-family: var(--font-display);
    font-size: 21px;
    font-weight: 660;
    letter-spacing: -0.015em;
    color: var(--text-primary);
    opacity: 0.92;
    text-shadow: 0 1px 5px rgba(0, 0, 0, 0.6);
    user-select: none;
    transition:
      opacity var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-out-back);
  }

  .brand:hover .wordmark {
    opacity: 1;
    transform: scale(1.04);
  }

  .controls {
    display: flex;
    height: 100%;
    align-items: stretch;
  }

  .ctl {
    width: 46px;
    display: grid;
    place-items: center;
    color: var(--text-secondary);
    position: relative;
    transition: color var(--dur-fast) var(--ease-smooth);
  }

  .ctl::before {
    content: "";
    position: absolute;
    inset: 7px 5px;
    border-radius: var(--r-xs);
    background: var(--text-primary);
    opacity: 0;
    transform: scale(0.8);
    transition:
      opacity var(--dur-fast) var(--ease-smooth),
      transform var(--dur-fast) var(--ease-out-back);
  }

  .ctl:hover {
    color: var(--text-primary);
  }

  .ctl:hover::before {
    opacity: 0.1;
    transform: none;
  }

  .ctl.danger:hover {
    color: #fff;
  }

  .ctl.danger:hover::before {
    background: #e5484d;
    opacity: 1;
  }

  .ctl:active::before {
    transform: scale(0.94);
  }

  .ctl :global(svg) {
    position: relative;
  }

  .controls .ctl:last-child {
    border-top-right-radius: var(--r-window);
  }
</style>
