<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  interface Props {
    radius?: number;
    border?: number;
    lightness?: number;
    alpha?: number;
    blur?: number;
    scale?: number;
    frost?: number;
    class?: string;
    children?: Snippet;
  }

  let {
    radius = 20,
    border: borderWidth = 0.07,
    lightness = 14,
    alpha = 0.9,
    blur = 9,
    scale = -150,
    frost = 0.14,
    class: className = "",
    children
  }: Props = $props();

  let root: HTMLDivElement;
  let id = $state("");
  let size = $state({ width: 0, height: 0 });

  const map = $derived.by(() => {
    if (!id || size.width <= 0 || size.height <= 0) {
      return "";
    }
    const edge = Math.min(size.width, size.height) * borderWidth * 0.5;
    return [
      `<svg viewBox="0 0 ${size.width} ${size.height}" xmlns="http://www.w3.org/2000/svg">`,
      `<defs>`,
      `<linearGradient id="red-${id}" x1="100%" y1="0%" x2="0%" y2="0%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="red"/></linearGradient>`,
      `<linearGradient id="blue-${id}" x1="0%" y1="0%" x2="0%" y2="100%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="blue"/></linearGradient>`,
      `</defs>`,
      `<rect width="${size.width}" height="${size.height}" fill="black"/>`,
      `<rect width="${size.width}" height="${size.height}" rx="${radius}" fill="url(#red-${id})"/>`,
      `<rect width="${size.width}" height="${size.height}" rx="${radius}" fill="url(#blue-${id})" style="mix-blend-mode:difference"/>`,
      `<rect x="${edge}" y="${edge}" width="${size.width - edge * 2}" height="${size.height - edge * 2}" rx="${radius}" fill="hsl(0 0% ${lightness}% / ${alpha})" style="filter:blur(${blur}px)"/>`,
      `</svg>`
    ].join("");
  });

  const mapUrl = $derived(`data:image/svg+xml,${encodeURIComponent(map)}`);

  onMount(() => {
    id = `coffee-${Math.random().toString(36).slice(2, 8)}`;
    if (!root) {
      return;
    }
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) {
        return;
      }
      const box = entry.borderBoxSize?.[0];
      size = box
        ? { width: box.inlineSize, height: box.blockSize }
        : { width: entry.contentRect.width, height: entry.contentRect.height };
    });
    observer.observe(root);
    return () => observer.disconnect();
  });
</script>

<div
  bind:this={root}
  class="liquid-glass {className}"
  style="border-radius: {radius}px; --frost: {frost};{id
    ? ` backdrop-filter: url(#glass-${id}); -webkit-backdrop-filter: url(#glass-${id});`
    : ''}"
>
  {#if children}
    <div class="slot">{@render children()}</div>
  {/if}

  {#if id && mapUrl}
    <svg class="filter" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
      <defs>
        <filter id="glass-{id}" color-interpolation-filters="sRGB" x="0" y="0" width="100%" height="100%">
          <feImage href={mapUrl} result="map" />
          <feDisplacementMap
            in="SourceGraphic"
            in2="map"
            xChannelSelector="R"
            yChannelSelector="B"
            scale={scale}
            result="shifted"
          />
          <feGaussianBlur in="shifted" stdDeviation="0.4" />
        </filter>
      </defs>
    </svg>
  {/if}
</div>

<style>
  .liquid-glass {
    position: relative;
    display: block;
    background: rgba(8, 8, 10, var(--frost, 0.14));
    box-shadow: var(--glass-edge), var(--glass-shadow);
    overflow: hidden;
  }

  .slot {
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: inherit;
  }

  .filter {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
