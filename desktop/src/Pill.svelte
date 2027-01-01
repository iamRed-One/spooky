<script lang="ts">
  import { call, on, type OverlayName, type PillState, type Settings } from "./api";
  import { show } from "./overlay";
  import type { Overlay } from "./overlay/engine";
  import { play } from "./sounds";

  let canvas: HTMLCanvasElement;
  let settings: Settings | undefined;
  let look = $state<OverlayName>();
  let drawn: Overlay | undefined;
  let pill = $state.raw<PillState>({ kind: "idle" });
  let message = $state("");

  function sound(before: PillState["kind"], now: PillState["kind"]) {
    if (!settings || before === now) return;
    const { sound, volume } = settings;
    if (now === "listening") play(`${sound}/start`, volume);
    else if (now === "finalising") play(`${sound}/stop`, volume);
    else if (now === "error") play(`${sound}/error`, volume);
    else if (now === "idle" && (before === "listening" || before === "finalising")) play(`${sound}/cancel`, volume);
  }

  const refresh = async () => {
    settings = await call("settings");
    look = settings.overlay;
  };

  $effect(() => {
    if (!look) return;
    const overlay = show(canvas, look);
    drawn = overlay;
    return () => overlay.stop();
  });

  $effect(() => {
    void refresh();
    const stops = [
      on("changed", refresh),
      on("level", (level) => drawn?.level(level)),
      on("pill", (next) => {
        sound(pill.kind, next.kind);
        pill = next;
        // the words stay while the capsule fades out
        if ("message" in next) message = next.message;
        drawn?.stage("message" in next ? "idle" : next.kind);
      }),
    ];
    return () => stops.forEach((stop) => stop());
  });

  const spoken = $derived(
    "message" in pill
      ? pill.message
      : { idle: "", listening: "Listening", finalising: "Writing", inserted: "Text sent" }[pill.kind],
  );
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>
<div aria-hidden="true" class={["message", { shown: "message" in pill, error: pill.kind === "error" }]}>
  <i></i>{message}
</div>
<span role="status">{spoken}</span>

<style>
  :global(html),
  :global(body) {
    height: 100%;
    margin: 0;
    overflow: hidden;
    background: transparent;
  }

  :global(#app) {
    display: grid;
    height: 100%;
    place-items: center;
  }

  canvas,
  .message {
    grid-area: 1 / 1;
  }

  canvas {
    width: 200px;
    height: 70px;
  }

  .message {
    display: flex;
    align-items: center;
    gap: 8px;
    box-sizing: border-box;
    max-width: 380px;
    padding: 8px 14px;
    border: 1px solid #3a3a3a;
    border-radius: 14px;
    background: #161616;
    box-shadow: 0 3px 12px rgb(0 0 0 / 0.35);
    color: #f5f5f5;
    font-size: 12px;
    line-height: 17px;
    font-weight: 500;
    opacity: 0;
    transform: scale(0.96);
    transition:
      opacity 160ms var(--ease-out),
      transform 160ms var(--ease-out);
  }

  .shown {
    opacity: 1;
    transform: none;
  }

  i {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #a3a3a3;
  }

  .error i {
    background: #ff7a6e;
  }

  span {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  @media (prefers-reduced-motion: reduce) {
    .message {
      transform: none;
    }
  }
</style>
