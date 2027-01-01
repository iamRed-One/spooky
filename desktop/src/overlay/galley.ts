import { GHOST, type Look, MIST, PLATE, type Rgb, blend, box, clamp, mix, plate, rgb, smoothstep } from "./engine";

const SLATE: Rgb = [84, 98, 114];
const SPEED = 42;
const H = 24;
const BAR = 44;
/** What reduced motion shows instead of travelling words. */
const RESTING = [
  [-2.2, -1.9],
  [-1.75, -1.2],
  [-1.05, -0.85],
  [-0.7, -0.15],
] as const;

/** A cursor sets a line of type: each burst of speech becomes a word, pauses are the spaces. */
export const galley: Look = {
  width: { start: 34, listening: 128, finalising: 64, inserted: 34 },
  step(s) {
    const live = s.words.at(-1);
    if (live && live.end === undefined) {
      live.peak = Math.max(live.peak, s.amp);
      if (s.amp < 0.13 || s.amp < live.peak * 0.45 || s.time - live.start > 0.52) live.end = s.time;
    } else if (s.look === "listening" && s.amp > 0.17 && s.ampV > 0 && s.time - (live?.end ?? -1) >= 0.07) {
      s.words.push({ start: s.time, peak: s.amp });
      if (s.words.length > 24) s.words.shift();
    }
  },
  paint(c, s, still) {
    const w = Math.max(s.width.x, 28);
    const g = s.gather.x;
    const done = clamp(s.done.x);
    plate(c, w, H, 6);
    c.save();
    box(c, -w / 2 + 1, -H / 2 + 1, w - 2, H - 2, 5);
    c.clip();

    if (done < 0.02) {
      const head = w / 2 - 9;
      const cursor = head - 6;
      const now = still ? 0 : s.time;
      const words = still ? RESTING.map(([start, end]) => ({ start, end, peak: s.env })) : s.words;
      const blocks: { left: number; right: number; high: number; color: Rgb }[] = [];
      for (const { start, end = now, peak } of words) {
        const right = cursor - (now - end) * SPEED;
        if (right < -w / 2 && g < 0.05) continue;
        const left = cursor - (now - start) * SPEED;
        blocks.push({ left, right, high: 5 + 7 * clamp(peak), color: blend(SLATE, MIST, peak * 1.5) });
      }
      blocks.push({ left: cursor, right: head, high: 8 + 11 * clamp(s.amp), color: GHOST });
      // Released, the spaces close up and the words become one solid line.
      const total = blocks.reduce((sum, b) => sum + b.right - b.left, 0);
      let set = -BAR / 2;
      for (const b of blocks) {
        const own = ((b.right - b.left) / total) * BAR;
        const left = mix(b.left, set, g);
        const right = mix(b.right, set + own, g) + 0.4 * g;
        set += own;
        const high = mix(b.high, 8, g);
        c.fillStyle = rgb(blend(b.color, MIST, g));
        box(c, left, -high / 2, Math.max(right - left, 0.5), high, mix(2, 0.5, g));
        c.fill();
      }
      const fade = c.createLinearGradient(-w / 2, 0, -w / 2 + 22, 0);
      fade.addColorStop(0, rgb(PLATE, clamp(1 - g)));
      fade.addColorStop(1, rgb(PLATE, 0));
      c.fillStyle = fade;
      c.fillRect(-w / 2 + 1, -H / 2 + 1, 22, H - 2);
      // While waiting, spaces run through the line as the words are set.
      const slit = 3 * smoothstep(0.7, 1, g);
      c.fillStyle = rgb(PLATE);
      const run = still ? 6 : (s.elapsed * 46) % BAR;
      for (const offset of [0, 11, 26]) c.fillRect(-BAR / 2 + ((offset + BAR - run) % BAR), -5, slit, 10);
    } else {
      c.fillStyle = rgb(MIST);
      const [wide, high] = [mix(BAR, w - 2, done), mix(8, H - 2, done)];
      box(c, -wide / 2, -high / 2, wide, high, mix(1, 5, done));
      c.fill();
      const drawn = still ? 1 : smoothstep(0.08, 0.3, s.elapsed);
      if (drawn) {
        c.strokeStyle = rgb(PLATE);
        c.lineWidth = 2.8;
        c.setLineDash([19 * drawn, 40]);
        c.beginPath();
        c.moveTo(-6, 0.3);
        c.lineTo(-1.7, 4.6);
        c.lineTo(6.3, -4.6);
        c.stroke();
        c.setLineDash([]);
      }
    }
    c.restore();
  },
};
