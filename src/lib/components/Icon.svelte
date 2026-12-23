<script lang="ts">
  import { ICONS, FILLED, type IconName } from "../icons";

  interface Props {
    name: IconName;
    size?: number;
    stroke?: number;
    filled?: boolean;
    class?: string;
  }

  let { name, size = 20, stroke, filled, class: className = "" }: Props = $props();

  const modules = import.meta.glob("../../assets/sf/*.png", {
    eager: true,
    query: "?url",
    import: "default"
  }) as Record<string, string>;

  const glyphs: Record<string, string> = {};
  for (const [path, url] of Object.entries(modules)) {
    const key = path.split("/").pop();
    if (key) {
      glyphs[key.replace(/\.png$/, "")] = url;
    }
  }

  const ALIASES: Partial<Record<IconName, string>> = {
    library: "list.bullet",
    playlists: "music.note",
    download: "arrow.down.circle",
    play: "play.fill",
    pause: "pause.fill",
    previous: "backward.fill",
    next: "forward.fill",
    shuffle: "shuffle",
    repeat: "repeat",
    heart: "heart",
    volume: "speaker.3.fill",
    volumeMute: "speaker.slash",
    equalizer: "waveform",
    search: "magnifyingglass",
    trash: "trash",
    minimize: "minus",
    maximize: "square",
    restore: "square.on.square",
    close: "xmark",
    plus: "plus",
    refresh: "arrow.clockwise",
    folder: "folder",
    link: "link",
    check: "checkmark",
    wave: "waveform",
    edit: "pencil",
    more: "ellipsis"
  };

  const paths = $derived(ICONS[name] ?? []);
  const isFilled = $derived(filled ?? FILLED.has(name));
  const glyph = $derived.by(() => {
    const base = ALIASES[name];
    const filledName = base ? `${base}.fill` : "";
    if (isFilled && filledName && glyphs[filledName]) {
      return glyphs[filledName];
    }
    if (base && glyphs[base]) {
      return glyphs[base];
    }
    return "";
  });
</script>

{#if glyph}
  <span
    class="icon glyph {className}"
    style="width: {size}px; height: {size}px; --glyph: url('{glyph}')"
    aria-hidden="true"
  ></span>
{:else}
  <svg
    class="icon {className}"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-linecap="round"
    stroke-linejoin="round"
    style="stroke-width: {stroke ?? 'var(--stroke)'}"
    aria-hidden="true"
    focusable="false"
  >
    {#each paths as d, i (i)}
      <path {d} fill={isFilled ? "currentColor" : "none"} />
    {/each}
  </svg>
{/if}

<style>
  .icon {
    display: block;
    flex: none;
    overflow: visible;
    transition:
      transform var(--dur-fast) var(--ease-out-back),
      opacity var(--dur-fast) var(--ease-smooth);
  }

  .glyph {
    background-color: currentColor;
    -webkit-mask-image: var(--glyph);
    mask-image: var(--glyph);
    -webkit-mask-size: contain;
    mask-size: contain;
    -webkit-mask-repeat: no-repeat;
    mask-repeat: no-repeat;
    -webkit-mask-position: center;
    mask-position: center;
  }
</style>
