import { GHOST, type Look, MIST, PLATE, type Rgb, TAU, clamp, mix, rgb } from "./engine";

const DUSK: Rgb = [84, 112, 150];
// the bird from src-tauri/icon.svg
const BODY = new Path2D(
  "M524 196C656 196 736 292 736 416V604C736 720 672 792 604 792C560 792 556 744 512 744C464 744 464 808 408 808C356 808 356 756 308 756C268 756 254 796 212 790C168 784 160 734 196 706C268 650 312 566 312 416C312 292 392 196 524 196Z",
);
const BEAK = new Path2D("M690 356L852 424Q864 432 852 442L690 500Z");

/** A crystal ball: your voice twists the glowing wisp inside, and the bird appears in it when the text lands. */
export const orb: Look = {
  width: { start: 32, listening: 50, finalising: 44, inserted: 48 },
  paint(c, s, still) {
    const r = Math.max(s.width.x, 20) / 2;
    const done = clamp(s.done.x);
    const waiting = clamp(s.gather.x) * (1 - done);
    const amp = clamp(s.amp);
    const t = still ? 0.6 : s.time;
    const glow = mix(0.4 + 0.6 * amp, 0.7, waiting);
    const disc = (radius: number, y = 0) => {
      c.beginPath();
      c.arc(0, y, radius, 0, TAU);
    };

    c.fillStyle = "rgb(0 0 0 / 0.022)";
    for (let o = 0.6; o < 9; o += 0.6 + o * 0.05) {
      disc(r + o, 2);
      c.fill();
    }
    disc(r);
    c.fillStyle = "#08080a";
    c.fill();

    c.save();
    c.clip();
    c.globalCompositeOperation = "lighter";
    for (const [side, color] of [
      [-1, DUSK],
      [1, MIST],
    ] as const) {
      const x = side * r * 0.72;
      const y = -side * r * 0.2 + r * 0.12 * Math.sin(t * 1.7 + side);
      const light = c.createRadialGradient(x, y, 0, x, y, r * 0.85);
      light.addColorStop(0, rgb(color, 0.6 * glow));
      light.addColorStop(1, rgb(color, 0));
      c.fillStyle = light;
      c.fillRect(-r, -r, 2 * r, 2 * r);
    }

    if (done < 0.98) {
      c.save();
      // While the words are worked out the wisp turns inside the glass.
      if (!still) c.rotate(waiting * s.elapsed * 4.5);
      const swing = r * mix(0.1 + 0.42 * amp, 0.22, waiting);
      const thick = r * mix(0.07 + 0.36 * amp, 0.2, waiting);
      const middle = (k: number) => -0.3 * k * r + swing * Math.sin(k * 2.6 + t * 3.1) * (1 - k * k);
      // It narrows to nothing where the ribbon turns over.
      const half = (k: number) => thick * Math.sin(k * 2.2 + t * 1.9) * (1 - k * k) + 0.25;
      const ink = c.createLinearGradient(-r, 0, r, 0);
      const shown = 1 - done;
      ink.addColorStop(0.04, rgb(DUSK, 0));
      ink.addColorStop(0.3, rgb(DUSK, shown));
      ink.addColorStop(0.62, rgb(MIST, shown));
      ink.addColorStop(0.88, rgb(GHOST, shown));
      ink.addColorStop(1, rgb(GHOST, 0));
      c.fillStyle = c.strokeStyle = ink;
      const edge = (side: number, backwards = false) => {
        for (let i = 0; i <= 28; i++) {
          const k = (backwards ? 28 - i : i) / 14 - 1;
          c.lineTo(k * r, middle(k) + side * half(k));
        }
      };
      c.beginPath();
      edge(-1);
      edge(1, true);
      c.globalAlpha = 0.5;
      c.fill();
      for (const [width, alpha] of [
        [7, 0.07],
        [4, 0.12],
        [2, 0.2],
      ] as const) {
        c.lineWidth = width;
        c.globalAlpha = alpha * glow * 1.4;
        c.stroke();
      }
      c.beginPath();
      edge(-1);
      c.lineWidth = 1.1;
      c.globalAlpha = 0.95;
      c.stroke();
      c.restore();
    }
    c.globalCompositeOperation = "source-over";

    if (done > 0.02) {
      c.save();
      c.globalAlpha = done;
      const scale = (r * 1.2) / 744;
      c.scale(scale, scale);
      c.translate(-510, -502 - 260 * (1 - s.done.x));
      c.fillStyle = rgb(MIST);
      c.fill(BEAK);
      c.fillStyle = rgb(GHOST);
      c.fill(BODY);
      c.beginPath();
      c.arc(600, 392, 50, 0, TAU);
      c.fillStyle = rgb(PLATE);
      c.fill();
      c.restore();
    }

    // The glass: light gathers at the edge.
    const glass = c.createRadialGradient(0, 0, r * 0.7, 0, 0, r);
    glass.addColorStop(0, rgb(MIST, 0));
    glass.addColorStop(1, rgb(MIST, 0.3 * glow));
    c.fillStyle = glass;
    c.fillRect(-r, -r, 2 * r, 2 * r);
    c.restore();

    const rim = c.createLinearGradient(-r, -r * 0.4, r, r * 0.4);
    rim.addColorStop(0, rgb(DUSK, 0.85));
    rim.addColorStop(0.45, rgb(GHOST, 0.4));
    rim.addColorStop(1, rgb(MIST, 0.95));
    disc(r - 0.5);
    c.strokeStyle = rim;
    c.lineWidth = 1.1;
    c.stroke();
    c.beginPath();
    c.arc(0, 0, r - 3.2, -2.5, -1.75);
    c.strokeStyle = rgb(GHOST, 0.45);
    c.lineWidth = 1.2;
    c.stroke();
  },
};
