<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";
  import { app } from "../state.svelte";
  import { importFile, listFonts, type FontEntry } from "../api";
  import { applyFonts } from "../fonts";
  import { bassLabel, percent, speedLabel } from "../format";
  import { BASS_MAX, BASS_MIN, EQ_BANDS, SPEED_MAX, SPEED_MIN } from "../audio";
  import { listBundledBackgrounds, toAssetUrl, type BackgroundInfo } from "../theme";

  interface Props {
    onBackground: (path: string | null) => void;
  }

  let { onBackground }: Props = $props();

  let fonts = $state<FontEntry[]>([]);
  let backgrounds = $state<BackgroundInfo[]>([]);
  let confirmingReset = $state(false);

  onMount(() => {
    void listBundledBackgrounds()
      .then((items) => (backgrounds = items))
      .catch(() => (backgrounds = []));
  });

  function pickBackground(item: BackgroundInfo): void {
    if (app.settings) {
      app.patchSettings({ background: { ...app.settings.background, path: item.path } });
    }
    onBackground(item.path);
  }

  const audio = $derived(app.settings?.audio ?? null);
  const settings = $derived(app.settings);

  $effect(() => {
    void (async () => {
      fonts = await listFonts();
      if (app.settings) {
        await applyFonts(fonts, app.settings.fonts);
      }
    })();
  });

  async function chooseBackground() {
    const picked = await open({
      multiple: false,
      filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "bmp", "gif"] }]
    });
    if (typeof picked === "string") {
      const stored = await importFile(picked, "background").catch(() => picked);
      if (app.settings) {
        app.patchSettings({
          background: { ...app.settings.background, path: stored }
        });
      }
      onBackground(stored);
    }
  }

  async function chooseCookies() {
    const picked = await open({
      multiple: false,
      filters: [{ name: "Cookies", extensions: ["txt"] }]
    });
    if (typeof picked === "string" && app.settings) {
      app.patchSettings({
        downloads: { ...app.settings.downloads, cookiesFile: picked }
      });
    }
  }

  async function importFont() {
    const picked = await open({
      multiple: false,
      filters: [{ name: "Fonts", extensions: ["ttf", "otf", "woff", "woff2"] }]
    });
    if (typeof picked === "string") {
      await importFile(picked, "font");
      fonts = await listFonts();
      app.toast("Font imported", "success");
    }
  }

  async function setFont(slot: "display" | "ui" | "mono", family: string) {
    if (!app.settings) {
      return;
    }
    const next = { ...app.settings.fonts, [slot]: family === "" ? null : family };
    app.patchSettings({ fonts: next });
    await applyFonts(fonts, next);
  }

  async function chooseLibrary() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked === "string" && app.settings) {
      app.patchSettings({ libraryPaths: [picked, ...app.settings.libraryPaths.slice(1)] });
      await app.persist();
      await app.rescan();
    }
  }

  function setEqBand(index: number, value: number) {
    if (!audio) {
      return;
    }
    const next = [...audio.eq];
    while (next.length < EQ_BANDS.length) {
      next.push(0);
    }
    next[index] = value;
    app.patchAudio({ eq: next });
  }

  async function useDefaultBackground() {
    if (!app.settings) {
      return;
    }
    app.patchSettings({
      background: { ...app.settings.background, path: null, focalX: 50, focalY: 50, blur: 0, brightness: 1 }
    });
    await app.persist();
    onBackground(null);
  }

  async function resetEverything() {
    const fresh = await app.resetAll();
    confirmingReset = false;
    if (fresh) {
      await applyFonts(fonts, fresh.fonts);
      onBackground(fresh.background.path);
    }
  }

  function resetSound() {
    app.patchAudio({
      bass: 1,
      speed: 1,
      reverb: 0,
      reverbSize: 0.5,
      preamp: 1,
      eq: EQ_BANDS.map(() => 0),
      pitchPreserve: false,
      limiter: true
    });
  }
</script>

<section class="view">
  <header class="head">
    <div class="titles">
      <h2>Settings</h2>
      <p>Everything here saves itself and applies live.</p>
    </div>
  </header>

  <div class="body">
    {#if settings && audio}
      <article class="card">
        <div class="card-head">
          <h3><Icon name="equalizer" size={16} /> Sound</h3>
          <button class="ghost" onclick={resetSound}>Reset</button>
        </div>

        <Slider
          label="Bass multiplier"
          value={audio.bass}
          min={BASS_MIN}
          max={BASS_MAX}
          step={0.1}
          display={bassLabel(audio.bass)}
          danger={audio.bass > 4}
          hint={audio.bass > 4
            ? "Above 4x the low shelf is pushing well past the original level. The limiter is doing real work and the track will colour heavily."
            : "A true amplitude multiplier on a low shelf at 110 Hz. 1x is flat, 10x is +20 dB."}
          onInput={(value) => app.patchAudio({ bass: value })}
        />

        <Slider
          label="Speed"
          value={audio.speed}
          min={SPEED_MIN}
          max={SPEED_MAX}
          step={0.01}
          display={speedLabel(audio.speed)}
          hint={audio.pitchPreserve
            ? "Tempo changes, pitch stays put."
            : "Pitch follows speed, the classic slowed and sped up sound."}
          onInput={(value) => app.patchAudio({ speed: value })}
        />

        <label class="toggle">
          <input
            type="checkbox"
            checked={audio.pitchPreserve}
            onchange={(event) => app.patchAudio({ pitchPreserve: event.currentTarget.checked })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Keep pitch when changing speed</span>
            <small>Off gives you slowed and reverb, on gives you tempo only.</small>
          </span>
        </label>

        <Slider
          label="Reverb"
          value={audio.reverb}
          min={0}
          max={1}
          step={0.01}
          display={percent(audio.reverb * 100)}
          onInput={(value) => app.patchAudio({ reverb: value })}
        />

        <Slider
          label="Room size"
          value={audio.reverbSize}
          min={0}
          max={1}
          step={0.01}
          display={percent(audio.reverbSize * 100)}
          hint="Longer tails take a moment to rebuild the impulse."
          onInput={(value) => app.patchAudio({ reverbSize: value })}
        />

        <Slider
          label="Preamp"
          value={audio.preamp}
          min={0}
          max={2}
          step={0.01}
          display={`${audio.preamp.toFixed(2)}x`}
          onInput={(value) => app.patchAudio({ preamp: value })}
        />

        <label class="toggle">
          <input
            type="checkbox"
            checked={audio.limiter}
            onchange={(event) => app.patchAudio({ limiter: event.currentTarget.checked })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Clipping guard</span>
            <small>Keeps heavy bass from tearing. Turning it off at high bass will distort.</small>
          </span>
        </label>

        <div class="eq">
          <p class="eq-label">Equalizer</p>
          <div class="bands">
            {#each EQ_BANDS as frequency, index (frequency)}
              <div class="band">
                <input
                  type="range"
                  min="-18"
                  max="18"
                  step="0.5"
                  value={audio.eq[index] ?? 0}
                  oninput={(event) => setEqBand(index, Number(event.currentTarget.value))}
                  aria-label="{frequency} hertz"
                />
                <span class="band-gain">{(audio.eq[index] ?? 0).toFixed(1)}</span>
                <span class="band-freq">
                  {frequency >= 1000 ? `${frequency / 1000}k` : frequency}
                </span>
              </div>
            {/each}
          </div>
        </div>
      </article>

      <article class="card">
        <div class="card-head">
          <h3><Icon name="coffee" size={16} /> Look</h3>
        </div>

        <div class="row">
          <div class="row-text">
            <span>Background image</span>
            <small>{settings.background.path ?? "Using the bundled default"}</small>
          </div>
          <div class="row-actions">
            <button class="pill" onclick={chooseBackground}>
              <Icon name="folder" size={14} /> Choose
            </button>
            <button
              class="pill"
              onclick={useDefaultBackground}
              disabled={settings.background.path === null}
            >
              <Icon name="refresh" size={14} /> Default
            </button>
          </div>
        </div>

        {#if backgrounds.length > 0}
          <div class="bg-grid">
            {#each backgrounds as item (item.path)}
              <button
                class="bg-choice"
                class:is-active={settings.background.path === item.path}
                title={item.name}
                aria-label={item.name}
                onclick={() => pickBackground(item)}
              >
                <img src={toAssetUrl(item.path)} alt="" draggable="false" />
              </button>
            {/each}
          </div>
        {/if}

        <Slider
          label="Focal point across"
          value={settings.background.focalX}
          min={0}
          max={100}
          step={1}
          display={percent(settings.background.focalX)}
          onInput={(value) =>
            app.patchSettings({ background: { ...settings.background, focalX: value } })}
        />

        <Slider
          label="Focal point down"
          value={settings.background.focalY}
          min={0}
          max={100}
          step={1}
          display={percent(settings.background.focalY)}
          onInput={(value) =>
            app.patchSettings({ background: { ...settings.background, focalY: value } })}
        />

        <Slider
          label="Background blur"
          value={settings.background.blur}
          min={0}
          max={40}
          step={1}
          display={`${settings.background.blur.toFixed(0)}px`}
          onInput={(value) =>
            app.patchSettings({ background: { ...settings.background, blur: value } })}
        />

        <Slider
          label="Background brightness"
          value={settings.background.brightness}
          min={0.2}
          max={1.6}
          step={0.01}
          display={`${settings.background.brightness.toFixed(2)}x`}
          onInput={(value) =>
            app.patchSettings({ background: { ...settings.background, brightness: value } })}
        />

        <div class="row">
          <div class="row-text">
            <span>Fonts</span>
            <small>Drop files into the fonts folder or import one.</small>
          </div>
          <button class="pill" onclick={importFont}>
            <Icon name="plus" size={14} /> Import
          </button>
        </div>

        {#each ["display", "ui", "mono"] as const as slot (slot)}
          <label class="select">
            <span>{slot === "ui" ? "Interface" : slot === "mono" ? "Monospace" : "Display"}</span>
            <select
              value={settings.fonts[slot] ?? ""}
              onchange={(event) => setFont(slot, event.currentTarget.value)}
            >
              <option value="">System default</option>
              {#each fonts as font (font.path)}
                <option value={font.family}>{font.family}</option>
              {/each}
            </select>
          </label>
        {/each}
      </article>

      <article class="card">
        <div class="card-head">
          <h3><Icon name="library" size={16} /> Library</h3>
        </div>

        <div class="row">
          <div class="row-text">
            <span>Music folder</span>
            <small>{settings.libraryPaths[0] ?? app.environment?.libraryPath}</small>
          </div>
          <div class="row-actions">
            <button
              class="pill"
              onclick={() => {
                const target = settings.libraryPaths[0] ?? app.environment?.libraryPath;
                if (target) {
                  void revealItemInDir(target);
                }
              }}
            >
              <Icon name="folder" size={14} /> Open
            </button>
            <button class="pill" onclick={chooseLibrary}>Change</button>
          </div>
        </div>

        <div class="row">
          <div class="row-text">
            <span>Rescan</span>
            <small>
              {#if app.lastScan}
                Last pass found {app.lastScan.scanned} files in {app.lastScan.durationMs}ms
              {:else}
                Reads tags, duration and cover art
              {/if}
            </small>
          </div>
          <button class="pill" onclick={() => app.rescan()} disabled={app.scanning}>
            <Icon name="refresh" size={14} />
            {app.scanning ? "Scanning" : "Scan now"}
          </button>
        </div>

        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.lyricsEnabled}
            onchange={(event) => app.patchSettings({ lyricsEnabled: event.currentTarget.checked })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Look up lyrics</span>
            <small>Fetches synced lyrics from LRCLIB and caches them on disk.</small>
          </span>
        </label>
      </article>

      <article class="card">
        <div class="card-head">
          <h3><Icon name="link" size={16} /> Discord</h3>
        </div>

        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.discord.enabled}
            onchange={(event) =>
              app.patchSettings({
                discord: { ...settings.discord, enabled: event.currentTarget.checked }
              })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Show what you are playing</span>
            <small>Appears as Listening to Coffee, not Playing.</small>
          </span>
        </label>

        <label class="select">
          <span>Application ID</span>
          <input
            class="text"
            type="text"
            value={settings.discord.applicationId}
            onchange={(event) =>
              app.patchSettings({
                discord: { ...settings.discord, applicationId: event.currentTarget.value.trim() }
              })}
            spellcheck="false"
          />
        </label>

        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.discord.showTimestamps}
            onchange={(event) =>
              app.patchSettings({
                discord: { ...settings.discord, showTimestamps: event.currentTarget.checked }
              })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Send progress</span>
            <small>Shows elapsed and remaining time under the track.</small>
          </span>
        </label>

        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.discord.showArtwork}
            onchange={(event) =>
              app.patchSettings({
                discord: { ...settings.discord, showArtwork: event.currentTarget.checked }
              })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Show artwork</span>
            <small>Uses the track's YouTube cover. Off hides the image entirely.</small>
          </span>
        </label>
      </article>

      <article class="card">
        <div class="card-head">
          <h3><Icon name="download" size={16} /> Downloads</h3>
        </div>

        <label class="select">
          <span>Format</span>
          <select
            value={settings.downloads.format}
            onchange={(event) =>
              app.patchSettings({
                downloads: { ...settings.downloads, format: event.currentTarget.value }
              })}
          >
            {#each ["mp3", "m4a", "opus", "flac", "wav"] as format (format)}
              <option value={format}>{format}</option>
            {/each}
          </select>
        </label>

        <label class="select">
          <span>Quality</span>
          <select
            value={settings.downloads.quality}
            onchange={(event) =>
              app.patchSettings({
                downloads: { ...settings.downloads, quality: event.currentTarget.value }
              })}
          >
            {#each ["128", "192", "256", "320", "best"] as quality (quality)}
              <option value={quality}>{quality === "best" ? "best available" : `${quality} kbps`}</option>
            {/each}
          </select>
        </label>

        <div class="row">
          <div class="row-text">
            <span>Cookies file</span>
            <small>
              {settings.downloads.cookiesFile ?? "Needed only for videos YouTube gates behind a sign in"}
            </small>
          </div>
          <div class="row-actions">
            <button class="pill" onclick={chooseCookies}>
              <Icon name="folder" size={14} /> Choose
            </button>
            {#if settings.downloads.cookiesFile}
              <button
                class="pill"
                onclick={() =>
                  app.patchSettings({
                    downloads: { ...settings.downloads, cookiesFile: null }
                  })}
              >
                Clear
              </button>
            {/if}
          </div>
        </div>

        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.downloads.embedThumbnail}
            onchange={(event) =>
              app.patchSettings({
                downloads: { ...settings.downloads, embedThumbnail: event.currentTarget.checked }
              })}
          />
          <span class="switch"></span>
          <span class="toggle-text">
            <span>Embed cover art</span>
            <small>Uses the video thumbnail as the track cover.</small>
          </span>
        </label>
      </article>

      <article class="card danger-card">
        <div class="card-head">
          <h3><Icon name="refresh" size={16} /> Reset</h3>
        </div>

        <div class="row">
          <div class="row-text">
            <span>Reset everything</span>
            <small>
              Sound, background, fonts, Discord and download options go back to defaults. Your
              tracks and playlists are untouched.
            </small>
          </div>

          {#if confirmingReset}
            <div class="row-actions">
              <button class="pill danger" onclick={resetEverything}>Confirm</button>
              <button class="pill" onclick={() => (confirmingReset = false)}>Cancel</button>
            </div>
          {:else}
            <button class="pill" onclick={() => (confirmingReset = true)}>
              <Icon name="refresh" size={14} /> Reset
            </button>
          {/if}
        </div>
      </article>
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
    padding: 0 var(--gutter) 16px;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: 12px;
    align-content: start;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 16px;
    border-radius: var(--r-md);
    background: rgba(0, 0, 0, 0.44);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 9px;
    font-family: var(--font-display);
    font-size: 14px;
    font-weight: 620;
    letter-spacing: 0.01em;
    color: var(--text-primary);
  }

  .ghost {
    font-size: 11.5px;
    color: var(--text-muted);
    padding: 4px 10px;
    border-radius: var(--r-pill);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .ghost:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.1);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .row-text span {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .row-text small {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 230px;
  }

  .row-actions {
    display: flex;
    gap: 6px;
  }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 13px;
    border-radius: var(--r-pill);
    font-size: 12px;
    font-weight: 550;
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.09);
    box-shadow: inset 0 0 0 1px var(--border);
    white-space: nowrap;
    transition:
      background var(--dur-fast) var(--ease-smooth),
      transform var(--dur-fast) var(--ease-out-back);
  }

  .pill:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.17);
  }

  .pill:active:not(:disabled) {
    transform: scale(0.96);
  }

  .pill:disabled {
    opacity: 0.4;
  }

  .pill.danger {
    color: #fff;
    background: #b4262a;
  }

  .pill.danger:hover {
    background: #c92f33;
  }

  .danger-card {
    box-shadow: inset 0 0 0 1px rgba(224, 105, 109, 0.3);
  }

  .toggle {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    cursor: pointer;
  }

  .toggle input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .switch {
    position: relative;
    flex: none;
    width: 34px;
    height: 20px;
    margin-top: 1px;
    border-radius: var(--r-pill);
    background: rgba(255, 255, 255, 0.14);
    transition: background var(--dur-base) var(--ease-smooth);
  }

  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 14px;
    height: 14px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    transition: transform var(--dur-base) var(--ease-out-back);
  }

  .toggle input:checked + .switch {
    background: var(--accent);
  }

  .toggle input:checked + .switch::after {
    background: var(--accent-contrast);
    transform: translateX(14px);
  }

  .toggle-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .toggle-text span {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .toggle-text small {
    font-size: 11px;
    line-height: 1.5;
    color: var(--text-muted);
  }

  .select {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  select,
  .text {
    height: 30px;
    min-width: 150px;
    padding: 0 10px;
    border: none;
    outline: none;
    border-radius: var(--r-xs);
    font: inherit;
    font-size: 12px;
    color: var(--text-primary);
    background: rgba(0, 0, 0, 0.5);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .text {
    font-family: var(--font-mono);
    user-select: text;
  }

  option {
    background: #101010;
  }

  .eq {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .eq-label {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .bands {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 8px;
    padding-top: 4px;
  }

  .band {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    flex: 1;
  }

  .band input {
    appearance: slider-vertical;
    writing-mode: vertical-lr;
    direction: rtl;
    width: 20px;
    height: 92px;
    background: none;
    cursor: pointer;
    accent-color: var(--accent);
  }

  .band-gain {
    font-family: var(--font-mono);
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text-primary);
  }

  .band-freq {
    font-size: 10px;
    color: var(--text-muted);
  }

  .bg-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
    gap: 8px;
  }

  .bg-choice {
    position: relative;
    aspect-ratio: 16 / 10;
    border-radius: var(--r-sm);
    overflow: hidden;
    box-shadow: inset 0 0 0 1px var(--border);
    transition:
      transform var(--dur-base) var(--ease-spring),
      box-shadow var(--dur-base) var(--ease-smooth);
  }

  .bg-choice img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .bg-choice:hover {
    transform: translateY(-2px);
  }

  .bg-choice.is-active {
    box-shadow:
      inset 0 0 0 2px var(--text-primary),
      0 10px 24px rgba(0, 0, 0, 0.45);
  }
</style>
