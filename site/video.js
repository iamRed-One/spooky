// The recording plays by itself, silently, while it is in view. Two buttons: sound and pause.
const video = document.querySelector("video");
const sound = document.getElementById("sound");
const pause = document.getElementById("pause");

/** Whether the visitor, or their reduced-motion setting, wants it still. */
let stopped = matchMedia("(prefers-reduced-motion: reduce)").matches;

// The browser may refuse; the button then still says Play
const play = () => video.play().catch(() => {});
const label = () => {
  sound.textContent = video.muted ? "Turn sound on" : "Turn sound off";
  pause.textContent = video.paused ? "Play" : "Pause";
};
for (const change of ["play", "pause", "volumechange"]) video.addEventListener(change, label);

video.controls = false;
video.muted = true;
document.querySelector(".controls").hidden = false;

pause.addEventListener("click", () => {
  stopped = !video.paused;
  if (stopped) video.pause();
  else play();
});

sound.addEventListener("click", () => {
  video.muted = !video.muted;
  if (video.muted) return;
  video.currentTime = 0;
  stopped = false;
  play();
});

new IntersectionObserver(
  ([{ isIntersecting }]) => {
    if (!isIntersecting) video.pause();
    else if (!stopped) play();
  },
  { threshold: 0.25 },
).observe(video);
