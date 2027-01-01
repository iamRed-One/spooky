<script lang="ts">
  import { languageName, type Download } from "./api";

  let { download, start }: { download: Download; start: (lang: string) => void } = $props();
  const part = $derived(download.done / download.total);
</script>

<div>
  {#if download.error}
    <span class="error" role="alert" title={download.error}>{languageName(download.lang)} didn't download</span>
    <button onclick={() => start(download.lang)}>Try again</button>
  {:else}
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <circle cx="8" cy="8" r="6.5" />
      <circle class="done" cx="8" cy="8" r="6.5" pathLength="1" stroke-dashoffset={1 - part} />
    </svg>
    <span>{languageName(download.lang)}</span>
    <small>{Math.floor(part * 100)}%</small>
  {/if}
</div>

<style>
  div {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px;
    border-radius: 16px;
    background: var(--control);
    box-shadow:
      0 0 0 0.5px var(--ring),
      0 1px 3px rgb(0 0 0 / 0.14);
    font-weight: 500;
  }

  .error {
    color: var(--danger);
  }

  button {
    min-height: 24px;
    margin-right: -8px;
    border-radius: 12px;
  }

  small {
    min-width: 30px;
    font-variant-numeric: tabular-nums;
  }

  svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: var(--ring);
    stroke-width: 1.5;
    transform: rotate(-90deg);
  }

  .done {
    stroke: var(--text);
    stroke-dasharray: 1;
    transition: stroke-dashoffset 200ms linear;
  }
</style>
