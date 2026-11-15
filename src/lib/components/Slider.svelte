<script lang="ts">
  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    step: number;
    display: string;
    hint?: string;
    danger?: boolean;
    onInput: (value: number) => void;
  }

  let { label, value, min, max, step, display, hint, danger, onInput }: Props = $props();

  const ratio = $derived(((value - min) / (max - min)) * 100);
</script>

<div class="slider" class:danger style="--ratio: {ratio}%">
  <div class="top">
    <span class="label">{label}</span>
    <span class="value">{display}</span>
  </div>

  <div class="rail">
    <input
      type="range"
      {min}
      {max}
      {step}
      {value}
      oninput={(event) => onInput(Number(event.currentTarget.value))}
      aria-label={label}
    />
  </div>

  {#if hint}
    <p class="hint">{hint}</p>
  {/if}
</div>

<style>
  .slider {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .top {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }

  .label {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .value {
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text-primary);
  }

  .danger .value {
    color: #f0a05a;
  }

  .rail {
    position: relative;
    height: 20px;
    display: flex;
    align-items: center;
  }

  .rail::before,
  .rail::after {
    content: "";
    position: absolute;
    left: 0;
    height: 4px;
    border-radius: var(--r-pill);
    pointer-events: none;
  }

  .rail::before {
    right: 0;
    background: rgba(255, 255, 255, 0.14);
  }

  .rail::after {
    width: var(--ratio);
    background: var(--accent);
  }

  .danger .rail::after {
    background: linear-gradient(to right, var(--accent) 55%, #f0a05a 100%);
  }

  .rail input {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 20px;
    margin: 0;
    background: none;
    appearance: none;
    cursor: pointer;
  }

  .rail input::-webkit-slider-thumb {
    appearance: none;
    width: 13px;
    height: 13px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    box-shadow: 0 1px 6px rgba(0, 0, 0, 0.55);
    transition: transform var(--dur-fast) var(--ease-out-back);
  }

  .rail input:hover::-webkit-slider-thumb,
  .rail input:focus-visible::-webkit-slider-thumb {
    transform: scale(1.18);
  }

  .hint {
    font-size: 11px;
    line-height: 1.5;
    color: var(--text-muted);
  }
</style>
