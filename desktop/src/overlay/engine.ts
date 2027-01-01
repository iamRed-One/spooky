export type Stage = "idle" | "listening" | "finalising" | "inserted";
export type Overlay = { stage(next: Stage): void; level(rms: number): void; stop(): void };
export type Rgb = [number, number, number];
type Spring = { x: number; v: number };

/** What every look draws from. */
export type Frame = {
  look: Exclude<Stage, "idle">;
  /** Seconds since this stage began, and since the overlay appeared. */
  elapsed: number;
  time: number;
  env: number;
  /** The voice, about 0 to 1.1, and how fast it changes. */
  amp: number;
  ampV: number;
  history: Float32Array;
  words: { start: number; end?: number; peak: number }[];
  width: Spring;
  scale: Spring;
  opacity: Spring;
  /** Springs from 0 to 1: released, and text landed. */
  gather: Spring;
  done: Spring;
};

export type Look = {
  width: Record<"start" | Frame["look"], number>;
  step?(s: Frame): void;
  /** Draws around (0, 0) in units of which 70 fill the canvas height. */
  paint(c: CanvasRenderingContext2D, s: Frame, still: boolean): void;
};

export const TAU = Math.PI * 2;
const STEP = 1 / 240;
const HEIGHT = 70;
const HISTORY = 512;
const INSERTED_VISIBLE = 0.75;

export const PLATE: Rgb = [17, 17, 20];
export const GHOST: Rgb = [244, 241, 234];
export const MIST: Rgb = [159, 176, 195];

export const clamp = (x: number, low = 0, high = 1) => Math.min(Math.max(x, low), high);
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const blend = (a: Rgb, b: Rgb, t: number): Rgb => {
  const k = clamp(t);
  return [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)];
};
export const rgb = (c: Rgb, alpha = 1) => `rgb(${c[0] | 0} ${c[1] | 0} ${c[2] | 0} / ${alpha})`;
const ease = (seconds: number) => 1 - Math.exp(-STEP / seconds);
export const smoothstep = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};

/** One step towards `target`, which takes about `duration` seconds. `bounce` 0 never overshoots. */
function spring(s: Spring, target: number, duration: number, bounce = 0) {
  const pull = TAU / duration;
  s.v += (pull * pull * (target - s.x) - 2 * (1 - bounce) * pull * s.v) * STEP;
  s.x += s.v * STEP;
}
/** The recent voice, `age` seconds ago. */
export function past(history: Float32Array, age: number) {
  const d = Math.max(age / STEP, 0);
  const i = Math.floor(d);
  return i + 1 < HISTORY ? mix(history[i]!, history[i + 1]!, d - i) : 0;
}

export function box(c: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  c.beginPath();
  c.roundRect(x, y, w, h, Math.min(r, w / 2, h / 2));
}

/** The dark plate: a stacked soft shadow, the fill and a light rim that separates it from dark apps. */
export function plate(c: CanvasRenderingContext2D, w: number, h: number, r: number) {
  c.fillStyle = "rgb(0 0 0 / 0.022)";
  for (let o = 0.6; o < 11; o += 0.6 + o * 0.05) {
    box(c, -w / 2 - o, -h / 2 - o + 2.5, w + 2 * o, h + 2 * o, r + o);
    c.fill();
  }
  box(c, -w / 2, -h / 2, w, h, r);
  c.fillStyle = rgb(PLATE);
  c.fill();
  box(c, -w / 2 + 0.5, -h / 2 + 0.5, w - 1, h - 1, r - 0.5);
  c.strokeStyle = "rgb(255 255 255 / 0.2)";
  c.lineWidth = 1;
  c.stroke();
}

/** Draws `look` into `canvas`, which CSS sizes. Uses no CPU while idle. */
export function overlay(canvas: HTMLCanvasElement, look: Look): Overlay {
  const context = canvas.getContext("2d")!;
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  const fresh = (): Frame => ({
    look: "listening",
    elapsed: 0,
    time: 0,
    env: 0,
    amp: 0,
    ampV: 0,
    history: new Float32Array(HISTORY),
    words: [],
    width: { x: look.width.start, v: 0 },
    scale: { x: 0.88, v: 0 },
    opacity: { x: 0, v: 0 },
    gather: { x: 0, v: 0 },
    done: { x: 0, v: 0 },
  });
  let s = fresh();
  let requested: Stage = "idle";
  let rms = 0;
  let hum = 0.002;
  let loudest = 0.03;
  let request = 0;
  let last = 0;
  let pending = 0;

  const visible = () => requested !== "idle" && !(s.look === "inserted" && s.elapsed >= INSERTED_VISIBLE);

  /** The voice above the hum of the room, against the loudest of the last seconds, so any microphone fills the look. */
  function voice() {
    hum = Math.min(hum + (rms - hum) * ease(rms < hum ? 0.2 : 15), 0.01);
    const above = Math.max(rms - 2 * hum, 0);
    loudest = Math.max(above, loudest * (1 - ease(4)), 0.012);
    return Math.sqrt(above / loudest) * mix(0.6, 1.08, clamp(loudest / 0.13));
  }
  function step(still: boolean) {
    const shown = visible();
    const level = s.look === "listening" && shown ? voice() : 0;
    s.env += (level - s.env) * ease(level > s.env ? 0.02 : 0.11);
    const w = TAU * 6.5;
    s.ampV += (-w * w * (s.amp - s.env) - 2 * 0.55 * w * s.ampV) * STEP;
    s.amp += s.ampV * STEP;
    s.history.copyWithin(1, 0);
    s.history[0] = clamp(s.amp, 0, 1.1);

    const targets: [Spring, number, number, number][] = [
      [s.width, look.width[s.look], 0.34, 0.2],
      [s.scale, shown ? 1 : 0.88, 0.3, 0.2],
      [s.gather, s.look === "listening" ? 0 : 1, 0.36, 0],
      [s.done, s.look === "inserted" ? 1 : 0, 0.36, 0.3],
    ];
    for (const [value, target, duration, bounce] of targets) {
      if (still) Object.assign(value, { x: value === s.scale ? 1 : target, v: 0 });
      else spring(value, target, duration, bounce);
    }
    spring(s.opacity, shown ? 1 : 0, 0.2);
    s.elapsed += STEP;
    s.time += STEP;
    look.step?.(s);
  }

  function clear() {
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, canvas.width, canvas.height);
  }

  function draw() {
    const unit = (canvas.height / HEIGHT) * s.scale.x;
    clear();
    context.setTransform(unit, 0, 0, unit, canvas.width / 2, canvas.height / 2);
    context.lineCap = context.lineJoin = "round";
    canvas.style.opacity = String(clamp(s.opacity.x));
    look.paint(context, s, motion.matches);
  }

  function frame(now: number) {
    // a stalled window must not catch up for seconds
    pending += clamp((now - last) / 1000, 0, 1 / 20);
    last = now;
    for (; pending >= STEP; pending -= STEP) step(motion.matches);
    if (!visible() && s.opacity.x < 0.004) {
      clear();
      request = 0;
      return;
    }
    draw();
    request = requestAnimationFrame(frame);
  }

  const observer = new ResizeObserver(([entry]) => {
    const size = entry!.devicePixelContentBoxSize?.[0];
    canvas.width = size?.inlineSize ?? Math.round(canvas.clientWidth * devicePixelRatio);
    canvas.height = size?.blockSize ?? Math.round(canvas.clientHeight * devicePixelRatio);
    if (request) draw();
  });
  // Safari, where the website runs too, has no device pixel box
  const exact = "devicePixelContentBoxSize" in ResizeObserverEntry.prototype;
  observer.observe(canvas, { box: exact ? "device-pixel-content-box" : "content-box" });

  return {
    stage(next) {
      if (next === requested) return;
      requested = next;
      if (next === "idle") return;
      if (next === "listening" || !request) {
        s = { ...fresh(), opacity: s.opacity };
        rms = 0;
      }
      s.look = next;
      s.elapsed = 0;
      if (!request) {
        last = performance.now();
        request = requestAnimationFrame(frame);
      }
    },
    level(next) {
      rms = next;
    },
    stop() {
      observer.disconnect();
      cancelAnimationFrame(request);
      clear();
      canvas.style.opacity = "";
    },
  };
}
