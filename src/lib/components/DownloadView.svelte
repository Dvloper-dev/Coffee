<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Icon from "./Icon.svelte";
  import { app } from "../state.svelte";

  const AUDIO_EXTENSIONS = [
    "mp3",
    "flac",
    "wav",
    "ogg",
    "opus",
    "m4a",
    "aac",
    "wma",
    "aiff",
    "aif",
    "alac"
  ];

  let url = $state("");
  let playlist = $state(false);
  let hovering = $state(false);

  async function pickFiles() {
    const picked = await open({
      multiple: true,
      filters: [{ name: "Audio", extensions: AUDIO_EXTENSIONS }]
    });
    if (Array.isArray(picked) && picked.length > 0) {
      await app.importFiles(picked);
    }
  }

  onMount(() => {
    const pending = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "over") {
        hovering = true;
      } else if (event.payload.type === "drop") {
        hovering = false;
        void app.importFiles(event.payload.paths);
      } else {
        hovering = false;
      }
    });

    return () => {
      void pending.then((unlisten) => unlisten());
    };
  });

  async function submit() {
    const value = url.trim();
    if (value.length === 0) {
      return;
    }
    await app.download(value, playlist);
    url = "";
  }
</script>

<section class="view">
  <header class="head">
    <div class="titles">
      <h2>Download</h2>
      <p>Audio is saved straight into your library and picked up automatically.</p>
    </div>
  </header>

  <div class="body">
    <form
      class="box"
      onsubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <div class="field">
        <Icon name="link" size={16} />
        <input
          type="text"
          placeholder="Paste a YouTube link"
          bind:value={url}
          spellcheck="false"
          autocomplete="off"
        />
        <button type="submit" disabled={url.trim().length === 0 || !app.tools.ytDlp}>
          <Icon name="download" size={15} />
          <span>Get audio</span>
        </button>
      </div>

      <label class="check">
        <input type="checkbox" bind:checked={playlist} />
        <span class="box-mark"><Icon name="check" size={12} /></span>
        <span>Download the whole playlist if the link is one</span>
      </label>

      <div class="tools">
        <span class="tool" class:ok={app.tools.ytDlp}>
          <Icon name={app.tools.ytDlp ? "check" : "close"} size={13} />
          yt-dlp
        </span>
        <span class="tool" class:ok={app.tools.ffmpeg}>
          <Icon name={app.tools.ffmpeg ? "check" : "close"} size={13} />
          ffmpeg
        </span>
        <span class="target">{app.settings?.downloads.quality ?? "320"} kbps
          {app.settings?.downloads.format ?? "mp3"}</span>
      </div>

      {#if !app.tools.ytDlp}
        <p class="warn">yt-dlp was not found on PATH. Install it, then restart Coffee.</p>
      {/if}
    </form>

    <div class="drop" class:hovering class:busy={app.importing}>
      <span class="drop-mark"><Icon name="library" size={22} /></span>
      <p class="drop-lead">
        {#if app.importing}
          Copying into your library
        {:else if hovering}
          Drop to add to your library
        {:else}
          Drag audio files here
        {/if}
      </p>
      <p class="drop-sub">They are copied into your library folder, so the originals stay put.</p>
      <button class="pick" onclick={pickFiles} disabled={app.importing}>
        <Icon name="plus" size={14} /> Choose files
      </button>
    </div>

    {#if app.downloads.length > 0}
      <div class="jobs">
        {#each app.downloads as job (job.id)}
          <article class="job" class:done={job.done} class:failed={job.done && !job.success}>
            <div class="job-head">
              <span class="job-title">{job.title || job.url}</span>
              <span class="job-stage">
                {#if job.done}
                  {job.success ? "Done" : "Failed"}
                {:else}
                  {job.stage === "converting" ? "Converting" : `${Math.round(job.percent)}%`}
                {/if}
              </span>
            </div>
            <div class="track"><span class="fill" style="width: {job.percent}%"></span></div>
            <div class="job-meta">
              {#if job.done}
                <span>{job.message}</span>
              {:else}
                <span>{job.speed}</span>
                {#if job.eta}
                  <span class="dot">·</span><span>{job.eta} left</span>
                {/if}
              {/if}
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  .view {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .head {
    padding: 0 var(--gutter) 14px;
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

  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--gutter) 14px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .box {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    border-radius: var(--r-md);
    background: rgba(0, 0, 0, 0.4);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .field {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    padding: 0 6px 0 14px;
    border-radius: var(--r-pill);
    color: var(--text-muted);
    background: rgba(0, 0, 0, 0.45);
    box-shadow: inset 0 0 0 1px var(--border);
    transition: box-shadow var(--dur-base) var(--ease-smooth);
  }

  .field:focus-within {
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.3);
  }

  .field input {
    flex: 1;
    min-width: 0;
    background: none;
    border: none;
    outline: none;
    font: inherit;
    font-size: 13.5px;
    color: var(--text-primary);
    user-select: text;
  }

  .field input::placeholder {
    color: var(--text-muted);
  }

  .field button {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 16px;
    border-radius: var(--r-pill);
    font-size: 12.5px;
    font-weight: 600;
    color: var(--accent-contrast);
    background: var(--accent);
    transition:
      transform var(--dur-fast) var(--ease-out-back),
      opacity var(--dur-fast) var(--ease-smooth);
  }

  .field button:disabled {
    opacity: 0.35;
  }

  .field button:not(:disabled):hover {
    transform: scale(1.04);
  }

  .check {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 12.5px;
    color: var(--text-secondary);
    cursor: pointer;
  }

  .check input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .box-mark {
    display: grid;
    place-items: center;
    width: 17px;
    height: 17px;
    border-radius: 5px;
    color: transparent;
    background: rgba(0, 0, 0, 0.5);
    box-shadow: inset 0 0 0 1px var(--border);
    transition:
      background var(--dur-fast) var(--ease-smooth),
      color var(--dur-fast) var(--ease-smooth);
  }

  .check input:checked + .box-mark {
    color: var(--accent-contrast);
    background: var(--accent);
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .tool {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: #e0696d;
  }

  .tool.ok {
    color: var(--text-secondary);
  }

  .target {
    margin-left: auto;
    font-family: var(--font-mono);
  }

  .warn {
    font-size: 12px;
    color: #e0696d;
  }

  .drop {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    padding: 26px 20px;
    border-radius: var(--r-md);
    text-align: center;
    background: rgba(0, 0, 0, 0.34);
    box-shadow: inset 0 0 0 1px var(--border);
    transition:
      background var(--dur-base) var(--ease-smooth),
      box-shadow var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-out-back);
  }

  .drop.hovering {
    background: rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 0 0 2px rgba(255, 255, 255, 0.4);
    transform: scale(1.008);
  }

  .drop.busy {
    opacity: 0.75;
  }

  .drop-mark {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: var(--r-md);
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 0 0 1px var(--border);
    transition: transform var(--dur-base) var(--ease-out-back);
  }

  .drop.hovering .drop-mark {
    transform: translateY(-3px) scale(1.06);
    color: var(--text-primary);
  }

  .drop-lead {
    font-family: var(--font-display);
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .drop-sub {
    font-size: 11.5px;
    color: var(--text-muted);
    max-width: 320px;
  }

  .pick {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    margin-top: 6px;
    height: 32px;
    padding: 0 16px;
    border-radius: var(--r-pill);
    font-size: 12.5px;
    font-weight: 600;
    color: var(--accent-contrast);
    background: var(--accent);
    transition:
      transform var(--dur-fast) var(--ease-out-back),
      opacity var(--dur-fast) var(--ease-smooth);
  }

  .pick:hover:not(:disabled) {
    transform: scale(1.04);
  }

  .pick:disabled {
    opacity: 0.45;
  }

  .jobs {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .job {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 12px 14px;
    border-radius: var(--r-sm);
    background: rgba(0, 0, 0, 0.4);
    box-shadow: inset 0 0 0 1px var(--border);
    animation: coffee-rise var(--dur-base) var(--ease-out-expo) both;
  }

  .job-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .job-title {
    font-size: 13px;
    font-weight: 550;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .job-stage {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-secondary);
    flex: none;
  }

  .track {
    height: 4px;
    border-radius: var(--r-pill);
    background: rgba(255, 255, 255, 0.14);
    overflow: hidden;
  }

  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width var(--dur-base) var(--ease-smooth);
  }

  .job.failed .fill {
    background: #b4262a;
  }

  .job-meta {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .dot {
    margin: 0 5px;
  }
</style>
