// The recordings in ./sounds come from Hex (https://github.com/anomalyco/hex, MIT, see ./sounds/LICENSE).
import type { SoundSet } from "./api";

const files = import.meta.glob<string>("./sounds/**/*.wav", { eager: true, query: "?url", import: "default" });

type Cue = "start" | "stop" | "cancel" | "error";
type SetupCue = "shortcut_down" | "shortcut_up" | "permission_tick" | "build_1" | "build_2" | "build_3";

export function play(sound: `${SoundSet}/${Cue}` | `setup/${SetupCue}`, volume: number) {
  if (volume === 0) return;
  const audio = new Audio(files[`./sounds/${sound}.wav`]);
  audio.volume = volume / 100;
  void audio.play().catch(() => {});
}

export const soundNames: Record<SoundSet, string> = {
  classic: "Classic keys",
  signature: "Kalimba",
  click: "Click",
  soft: "Soft tone",
  wood: "Wood",
  analog: "Warm synth",
};
