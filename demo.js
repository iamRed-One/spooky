// Hold the key, watch sample words land. No microphone: the "voice" is made up here.
import overlay from "./overlay.js";

const samples = [
  "One o'clock at the noodle place. I'll book a table for two.",
  "Running ten minutes late. Please order me the soup.",
  "Water the tomatoes before nine, then move the basil out of the sun.",
];
const WORD = 290;
const TAP = 300;
const WRITING = 750;

const stage = document.querySelector(".stage");
const key = document.getElementById("key");
const caption = document.getElementById("caption");
const status = document.getElementById("status");
const line = stage.querySelector(".line span");
const scope = overlay(document.getElementById("overlay"));
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const touch = matchMedia("(pointer: coarse)").matches;
const hint = touch ? "Press and hold the key" : "Hold the key to try it";

let state = "idle";
/** Whether the key is down, and whether the demo is running without it. */
let held = false;
let alone = false;
let started = 0;
let ended = 0;
let turn = 0;
let words = [];
let said = 0;

function start() {
  line.textContent = "";
  line.classList.remove("landed");
  words = samples[turn % samples.length].split(" ");
  state = "listening";
  said = 0;
  alone = false;
  started = performance.now();
  caption.textContent = "…";
  status.textContent = "Listening";
  stage.classList.remove("landed");
  stage.classList.add("listening");
  scope.stage("listening");
  requestAnimationFrame(speak);
}

function speak(now) {
  if (state !== "listening") return;
  const at = Math.max(now - started, 0) / WORD;
  const count = Math.min(Math.floor(at) + 1, words.length);
  if (count !== said) {
    said = count;
    caption.textContent = `“${words.slice(0, said).join(" ")}${said < words.length ? "…" : "”"}`;
  }
  const talking = at < words.length;
  // One swell per word, a little different each time
  const rms = talking ? 0.13 * Math.sin(Math.PI * (at % 1)) * (0.55 + 0.45 * Math.sin(said * 2.4) ** 2) : 0;
  scope.level(rms);
  const beak = stage.querySelector(".beak");
  if (beak && !calm.matches) beak.style.transform = `scaleY(${0.7 + (0.9 * rms) / 0.13})`;
  if (alone && at > words.length + 0.8) return finish();
  requestAnimationFrame(speak);
}

function finish() {
  state = "writing";
  stage.classList.remove("listening");
  stage.querySelector(".beak")?.style.removeProperty("transform");
  scope.stage("finalising");
  caption.textContent = "Writing";
  setTimeout(() => {
    const text = words.slice(0, said).join(" ");
    line.textContent = text;
    line.classList.add("landed");
    stage.classList.add("landed");
    status.textContent = `Typed: ${text}`;
    caption.textContent = "Typed. Hold it to say more.";
    scope.stage("inserted");
    turn++;
    state = "idle";
  }, WRITING);
}

function cancel() {
  held = false;
  stage.classList.remove("down");
  if (state !== "listening") return;
  state = "idle";
  stage.classList.remove("listening");
  stage.querySelector(".beak")?.style.removeProperty("transform");
  scope.stage("idle");
  caption.textContent = "Cancelled. Nothing was typed.";
  status.textContent = "Cancelled. Nothing was typed.";
}

function down() {
  if (held) return;
  held = true;
  stage.classList.add("down");
  if (state === "listening") finish();
  else if (state === "idle") start();
}

function up() {
  if (!held) return;
  held = false;
  ended = performance.now();
  stage.classList.remove("down");
  if (state !== "listening") return;
  if (ended - started < TAP) alone = true;
  else finish();
}

const onScreen = () => {
  const { top, bottom } = key.getBoundingClientRect();
  return top >= 0 && bottom <= innerHeight;
};
const presses = (e) =>
  document.activeElement === key && (e.code === "Space" || e.code === "Enter") ? true : e.code === "AltLeft" && onScreen();

addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.shiftKey) {
    if (held) cancel();
  } else if (presses(e)) {
    // Alt alone would open the browser's menu
    e.preventDefault();
    if (!e.repeat) down();
  } else if (e.code === "Escape" || held) cancel();
});
addEventListener("keyup", (e) => {
  if (!presses(e)) return;
  if (held || e.code !== "AltLeft") e.preventDefault();
  up();
});
addEventListener("blur", cancel);

key.addEventListener("pointerdown", (e) => {
  if (e.button) return;
  key.setPointerCapture(e.pointerId);
  down();
});
key.addEventListener("pointerup", up);
key.addEventListener("pointercancel", cancel);
key.addEventListener("contextmenu", (e) => e.preventDefault());
// Screen readers and voice control click without pressing
key.addEventListener("click", () => {
  if (performance.now() - ended < 500) return;
  down();
  up();
});

caption.textContent = hint;
