import { GHOST, type Look, MIST, PLATE, TAU, clamp, mix, past, plate, rgb, smoothstep } from "./engine";

const SPEED = 46;
const SCALLOP = 12;

/** The ghost bird trails a long sheet, and your voice cuts the scallops of its hem. It gathers, hovers and lands. */
export const wisp: Look = {
  width: { start: 34, listening: 112, finalising: 34, inserted: 34 },
  paint(c, s, still) {
    const w = Math.max(s.width.x, 30);
    const done = s.done.x;
    const far = clamp((w - 34) / 78);
    const amp = clamp(s.amp);
    const t = still ? 0.6 : s.time;
    plate(c, w, 34, 10);

    const hover = still ? 0 : 1.1 * Math.sin(t * 4.2) * (1 - far) * (1 - clamp(done));
    c.save();
    c.translate((w - 34) / 2 + 0.8, mix(-3, -1.2, done) + hover);

    const train = w - 27;
    if (far > 0.02) {
      const reel = 1.4 * s.gather.x;
      const grown = smoothstep(0, 0.6, far);
      const cloth = c.createLinearGradient(-2 - train, 0, -2, 0);
      cloth.addColorStop(0, rgb(GHOST, 0));
      cloth.addColorStop(0.4, rgb(GHOST, 0.75));
      cloth.addColorStop(0.85, rgb(GHOST));
      c.fillStyle = cloth;
      c.beginPath();
      // The top edge is a calm fold; it also carries the hem, so both drift together.
      const fold = (d: number) => -5.5 + smoothstep(0, 30, d) * (1.5 + 1.1 * Math.sin(d * 0.075 - t * 2.6));
      c.moveTo(-2, fold(0));
      for (let d = 2; d <= train; d += 2) c.lineTo(-2 - d, fold(d));
      for (let d = train; d >= 0; d -= 0.5) {
        const age = still ? 0 : d / SPEED + reel;
        const along = still ? d : d - s.time * SPEED;
        // One loudness for a whole scallop keeps it round; the cloth above it follows the smoothed voice.
        const across = along / SCALLOP - Math.floor(along / SCALLOP);
        const own = past(s.history, age + (still ? 0 : ((0.5 - across) * SCALLOP) / SPEED));
        const smooth = (past(s.history, age) + past(s.history, age - 0.1) + past(s.history, age + 0.1)) / 3;
        const round = Math.sqrt(1 - (2 * across - 1) ** 2);
        c.lineTo(-2 - d, fold(d) + grown * (1.6 + 7.5 * smooth + (0.5 + 5.9 * own) * round));
      }
      c.closePath();
      c.fill();
    }

    // Louder, it lifts its head. The body hangs back and down from there.
    c.rotate(-0.2 * amp);
    const back = -0.58;
    const down = 0.81;
    const count = 8;
    const top: [number, number][] = [];
    const hem: [number, number][] = [];
    for (let i = 0; i <= count; i++) {
      const d = (i / count) * 9.5;
      const half = mix(7.5, 6.4, smoothstep(0, 1, i / count));
      top.push([back * d - down * half, down * d + back * half]);
      hem.push([back * d + down * half, down * d - back * half]);
    }
    const [from, to] = [top[count]!, hem[count]!];
    const between = (k: number): [number, number] => [mix(from[0], to[0], k), mix(from[1], to[1], k)];
    c.fillStyle = rgb(GHOST);
    c.beginPath();
    for (const p of top) c.lineTo(...p);
    for (let i = 0; i < 3; i++) {
      // Three feathers close the end of the sheet.
      const flick = 3.6 + (still ? 0 : 0.8 * Math.sin(t * 6 + i * 1.9));
      const [x, y] = between((i + 0.5) / 3);
      c.quadraticCurveTo(x + back * flick, y + down * flick, ...between((i + 1) / 3));
    }
    for (const p of hem.reverse()) c.lineTo(...p);
    c.fill();
    c.beginPath();
    c.arc(0, 0, 7.5, 0, TAU);
    c.fill();

    c.fillStyle = rgb(MIST);
    for (const side of [-1, 1]) {
      c.save();
      c.translate(6.3, 0.4);
      c.rotate(side * (side < 0 ? 0.26 : 0.55) * amp);
      c.beginPath();
      c.moveTo(0, side * 2.3);
      c.lineTo(6, 0.2);
      c.lineTo(0, -side * 0.3);
      c.fill();
      c.restore();
    }
    const blink = still ? 1 : 1 - Math.exp(-(((t % 3.7) - 3.4) ** 2) / 0.003);
    c.beginPath();
    c.ellipse(2.4, -1.6, 1.6, Math.max(1.6 * blink, 0.4), 0, 0, TAU);
    c.fillStyle = rgb(PLATE);
    c.fill();
    c.restore();

    if (done > 0.02) {
      // The line it lands on is the text that just landed.
      c.beginPath();
      c.moveTo(-9.5 * done, 12);
      c.lineTo(9.5 * done, 12);
      c.lineWidth = 2;
      c.strokeStyle = rgb(MIST, clamp(done * 2));
      c.stroke();
    }
  },
};
