<!-- The bird from src-tauri/icon.svg, alive: it floats, blinks, talks while you dictate and hops when the text lands. -->
<script lang="ts">
  import { on, type PillState } from "./api";

  let { size, arrive = false }: { size: number; arrive?: boolean } = $props();
  let state = $state<PillState["kind"]>("idle");

  $effect(() => on("pill", (next) => (state = next.kind)));
</script>

<svg class={[state, { arrive }]} width={size} viewBox="136 180 744 644" aria-hidden="true">
  <g class="float">
    <g class="body">
      <path class="beak" d="M690 356L852 424Q864 432 852 442L690 500Z" />
      <path
        class="ghost"
        d="M524 196C656 196 736 292 736 416V604C736 720 672 792 604 792C560 792 556 744 512 744C464 744 464 808 408 808C356 808 356 756 308 756C268 756 254 796 212 790C168 784 160 734 196 706C268 650 312 566 312 416C312 292 392 196 524 196Z"
      />
      <circle cx="600" cy="392" r="46" />
    </g>
  </g>
</svg>

<style>
  svg {
    display: block;
    flex: none;
    overflow: visible;
  }

  .float {
    animation: float 3.6s ease-in-out infinite alternate;
  }

  .body {
    transform-origin: 524px 260px;
    animation: sway 2.7s ease-in-out infinite alternate;
  }

  .ghost {
    fill: #f4f1ea;
    stroke: var(--ghost-edge);
    stroke-width: 14;
  }

  .beak {
    fill: #9fb0c3;
    transform-origin: 690px 430px;
  }

  circle {
    fill: #111114;
    transform-origin: 600px 392px;
    animation: blink 4.8s linear infinite;
  }

  .listening .beak {
    animation: talk 260ms ease-in-out infinite alternate;
  }

  .finalising .body {
    animation-duration: 600ms;
  }

  .inserted .body {
    animation: hop 420ms var(--ease-out);
  }

  .arrive {
    animation: arrive 500ms var(--ease-out) 150ms both;
  }

  @keyframes float {
    from {
      transform: translateY(14px);
    }
    to {
      transform: translateY(-22px);
    }
  }

  @keyframes sway {
    from {
      transform: skewX(-2.5deg);
    }
    to {
      transform: skewX(3deg);
    }
  }

  @keyframes blink {
    0%,
    95%,
    100% {
      transform: none;
    }
    97.5% {
      transform: scaleY(0.08);
    }
  }

  @keyframes talk {
    from {
      transform: scaleY(0.7);
    }
    to {
      transform: scale(1.08, 1.3);
    }
  }

  @keyframes hop {
    40% {
      transform: translateY(-90px) rotate(-6deg);
    }
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(24px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    svg,
    svg * {
      animation: none !important;
    }
  }
</style>
