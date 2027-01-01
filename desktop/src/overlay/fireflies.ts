import { GHOST, type Look, MIST, TAU, blend, clamp, mix, past, plate, rgb } from "./engine";

const COUNT = 13;
const MIDDLE = (COUNT - 1) / 2;
const RING = 8.5;

/** Where firefly `i` sits in the tick: five down the short stroke, the rest up the long one. */
function tick(i: number): [number, number] {
  const short = clamp(i / 4);
  const long = clamp((i - 4) / (COUNT - 5));
  return [-7.5 + 5 * short + 10.5 * long, 0.5 + 5 * short - 10.5 * long];
}

/** Fireflies in the dark: your voice makes them swell from the middle out. They circle, then settle into a tick. */
export const fireflies: Look = {
  width: { start: 34, listening: 108, finalising: 34, inserted: 34 },
  paint(c, s, still) {
    const w = Math.max(s.width.x, 30);
    const gather = clamp(s.gather.x);
    const done = clamp(s.done.x);
    const t = still ? 0 : s.time;
    const high = mix(28, 34, gather);
    plate(c, w, high, high / 2);

    for (let i = 0; i < COUNT; i++) {
      const from = i - MIDDLE;
      const voice = clamp(still ? s.env : past(s.history, Math.abs(from) * 0.04)) * (1 - Math.abs(from) * 0.07);
      const drift = (still ? 0 : 1.3) * Math.sin(t * 1.7 + i * 2.4);
      const angle = (i / COUNT) * TAU + t * 5;
      const [endX, endY] = tick(i);
      const x = mix(mix((from * (w - 24)) / (COUNT - 1), RING * Math.cos(angle), gather), endX, done);
      const y = mix(mix(drift, RING * Math.sin(angle), gather), endY, done);
      // Circling, the first is brightest and the others trail behind it
      const light = mix(mix(0.25 + 0.75 * voice, (i + 1) / COUNT, gather), 1, done);
      const size = mix(mix(1.2 + 2.3 * voice, 0.8 + 0.9 * light, gather), 1.5, done);

      const glow = c.createRadialGradient(x, y, 0, x, y, size * 3);
      glow.addColorStop(0, rgb(MIST, 0.4 * light));
      glow.addColorStop(1, rgb(MIST, 0));
      c.fillStyle = glow;
      c.fillRect(x - size * 3, y - size * 3, size * 6, size * 6);
      c.beginPath();
      c.arc(x, y, size, 0, TAU);
      c.fillStyle = rgb(blend(MIST, GHOST, voice * 0.6 * (1 - gather)), 0.35 + 0.65 * light);
      c.fill();
    }
  },
};
