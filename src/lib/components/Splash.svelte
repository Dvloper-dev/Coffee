<script lang="ts">
  interface Props {
    phase: "loading" | "settling" | "leaving";
    status: string;
  }

  let { phase, status }: Props = $props();
</script>

<div class="splash" class:leaving={phase === "leaving"}>
  <div class="inner">
    <p class="mark">Coffee</p>

    <p class="status">{status}</p>

    <div class="loader">
      {#if phase === "loading"}
        <div class="orbit">
          <span class="dot" style="--i: 0"></span>
          <span class="dot" style="--i: 1"></span>
          <span class="dot" style="--i: 2"></span>
        </div>
      {:else}
        <div class="settled">
          <span class="dot" style="--d: 0"></span>
          <span class="dot" style="--d: 1"></span>
          <span class="dot" style="--d: 2"></span>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .splash {
    position: absolute;
    inset: 0;
    z-index: 90;
    display: grid;
    place-items: center;
    background: rgba(5, 5, 5, 0.82);
    backdrop-filter: blur(18px) saturate(115%);
    opacity: 1;
    transition:
      opacity 220ms var(--ease-smooth),
      backdrop-filter 220ms var(--ease-smooth);
  }

  .splash.leaving {
    opacity: 0;
    backdrop-filter: blur(0px) saturate(100%);
    pointer-events: none;
  }

  .inner {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 30px;
    animation: coffee-rise var(--dur-slow) var(--ease-out-expo) both;
  }

  .splash.leaving .inner {
    transform: scale(1.03);
    transition: transform 220ms var(--ease-smooth);
  }

  .mark {
    font-family: var(--font-display);
    font-size: clamp(64px, 11vw, 136px);
    font-weight: 680;
    letter-spacing: -0.035em;
    line-height: 1;
    color: var(--text-primary);
    text-shadow: 0 6px 40px rgba(0, 0, 0, 0.5);
    user-select: none;
  }

  .status {
    font-size: 12.5px;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    text-align: center;
  }

  .loader {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin-top: -4px;
  }

  .orbit {
    position: relative;
    width: 32px;
    height: 32px;
    animation: coffee-orbit 1150ms linear infinite;
  }

  .orbit .dot {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 6px;
    height: 6px;
    margin: -3px 0 0 -3px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    transform: rotate(calc(var(--i) * 120deg)) translateY(-13px);
    opacity: calc(1 - var(--i) * 0.22);
  }

  .settled {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .settled .dot {
    width: 6px;
    height: 6px;
    border-radius: var(--r-pill);
    background: var(--text-primary);
    animation: coffee-pop 180ms var(--ease-out-back) both;
    animation-delay: calc(var(--d) * 45ms);
  }
</style>
