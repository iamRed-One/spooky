<script lang="ts">
  let { label, down = false }: { label: string; down?: boolean } = $props();
</script>

<span class="tray"><kbd class={{ down }}>{label}</kbd></span>

<style>
  .tray {
    display: inline-block;
    padding: 2px 2px 4px;
    border-radius: 7px;
    background: var(--tray);
    box-shadow: inset 0 0 0 0.5px var(--ring);
    vertical-align: middle;
  }

  kbd {
    display: block;
    padding: 1px 8px;
    border-radius: 5px;
    background: var(--key);
    box-shadow:
      0 2px 0 var(--key-edge),
      inset 0 0.5px 0 rgb(255 255 255 / 0.25);
    color: var(--text);
    font: inherit;
    font-size: 12px;
    line-height: 18px;
    font-weight: 500;
    white-space: nowrap;
    transition:
      transform 70ms var(--ease-out),
      box-shadow 70ms var(--ease-out);
  }

  .down {
    transform: translateY(2px);
    box-shadow:
      0 0 0 var(--key-edge),
      inset 0 1px 2px rgb(0 0 0 / 0.25);
  }
</style>
