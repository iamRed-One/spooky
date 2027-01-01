<script lang="ts">
  import type { OverlayName } from "./api";
  import { overlayNames, show } from "./overlay";
  import type { Overlay, Stage } from "./overlay/engine";

  let { value, choose }: { value: OverlayName; choose: (name: OverlayName) => void } = $props();

  const running = new Set<Overlay>();
  const names = Object.entries(overlayNames) as [OverlayName, string][];

  /** One made-up dictation, repeated: talking, writing, landed, gone. */
  function stageAt(t: number): Stage {
    if (t < 5) return "listening";
    if (t < 6.2) return "finalising";
    return t < 7.2 ? "inserted" : "idle";
  }

  $effect(() => {
    const began = performance.now();
    const timer = setInterval(() => {
      const t = ((performance.now() - began) / 1000) % 7.6;
      const phrase = Math.sin(t * 1.9) > -0.75 ? 1 : 0.02;
      const voice = 0.004 + 0.13 * phrase * Math.abs(Math.sin(t * 9) * Math.sin(t * 3.7 + 1));
      for (const overlay of running) {
        overlay.stage(stageAt(t));
        overlay.level(voice);
      }
    }, 30);
    return () => clearInterval(timer);
  });
</script>

<fieldset>
  <legend>Overlay while you speak</legend>
  {#each names as [name, label] (name)}
    <label>
      <input type="radio" name="overlay" value={name} checked={value === name} onchange={() => choose(name)} />
      <canvas
        aria-hidden="true"
        {@attach (canvas) => {
          const overlay = show(canvas, name);
          running.add(overlay);
          return () => {
            running.delete(overlay);
            overlay.stop();
          };
        }}
      ></canvas>
      {label}
    </label>
  {/each}
</fieldset>

<style>
  fieldset {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
    min-width: 0;
    margin: 0;
    padding: 0 12px 12px;
    border: 0;
  }

  legend {
    padding: 12px 4px 10px;
  }

  label {
    position: relative;
    display: grid;
    justify-items: center;
    padding-bottom: 8px;
    border-radius: 8px;
    background: var(--panel);
    box-shadow: 0 0 0 1px var(--line);
    font-size: 12px;
  }

  label:hover {
    background: var(--hover);
  }

  label:has(:checked) {
    box-shadow: 0 0 0 2px var(--accent);
    font-weight: 600;
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }

  input {
    position: absolute;
    opacity: 0;
  }

  canvas {
    width: 100%;
    height: 70px;
  }

  @media (min-width: 900px) {
    fieldset {
      grid-template-columns: repeat(4, 1fr);
    }
  }
</style>
