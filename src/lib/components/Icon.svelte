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

  const paths = $derived(ICONS[name] ?? []);
  const isFilled = $derived(filled ?? FILLED.has(name));
</script>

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

<style>
  .icon {
    display: block;
    flex: none;
    overflow: visible;
    transition:
      transform var(--dur-fast) var(--ease-out-back),
      opacity var(--dur-fast) var(--ease-smooth);
  }
</style>
