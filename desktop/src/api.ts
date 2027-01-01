import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type SoundSet = "classic" | "signature" | "click" | "soft" | "wood" | "analog";
export type Theme = "system" | "light" | "dark";
export type OverlayName = "wisp" | "orb" | "galley" | "fireflies";
export type Settings = {
  theme: Theme;
  overlay: OverlayName;
  lang: string | null;
  /** A KeyboardEvent.code. */
  shortcut: string;
  mic: string | null;
  keep_days: number | null;
  sound: SoundSet;
  volume: number;
  set_up: boolean;
};
export type Language = { code: string; bytes: number; installed: boolean };
export type Dictation = { id: number; at: number; app: string; text: string };
export type Snapshot = {
  settings: Settings;
  languages: Language[];
  history: Dictation[];
  problem: string | null;
  launch_at_login: boolean;
};
export type Download = { lang: string; done: number; total: number; error: string | null };
export type PillState =
  | { kind: "idle" | "listening" | "finalising" | "inserted" }
  | { kind: "no-speech" | "error"; message: string };

type Commands = {
  snapshot: [undefined, Snapshot];
  settings: [undefined, Settings];
  save_settings: [{ settings: Settings }, void];
  download: [{ lang: string }, void];
  delete_dictation: [{ id: number }, void];
  delete_all: [undefined, void];
  copy: [{ text: string }, void];
  microphones: [undefined, string[]];
  check_mic: [undefined, void];
  open_mic_settings: [undefined, void];
  launch_at_login: [{ on: boolean }, void];
  quit: [undefined, void];
};
type Events = { changed: null; download: Download; pill: PillState; level: number };

const mocked = import.meta.env.DEV && !("__TAURI_INTERNALS__" in window);

export async function call<K extends keyof Commands>(name: K, args?: Commands[K][0]): Promise<Commands[K][1]> {
  if (mocked) return (await import("./mock")).call(name, args);
  return invoke(name, args);
}

export function on<K extends keyof Events>(name: K, handler: (payload: Events[K]) => void): () => void {
  if (mocked) {
    const relay = (e: Event) => handler((e as CustomEvent).detail);
    window.addEventListener(`mock-${name}`, relay);
    return () => window.removeEventListener(`mock-${name}`, relay);
  }
  const stop = listen<Events[K]>(name, (e) => handler(e.payload));
  return () => void stop.then((f) => f());
}

const names = new Intl.DisplayNames(undefined, { type: "language" });
// the browser has no name for Bashkir
export const languageName = (code: string) => (code === "ba" ? "Bashkir" : (names.of(code) ?? code));
export const byName = (languages: Language[]) =>
  languages.toSorted((a, b) => languageName(a.code).localeCompare(languageName(b.code)));
const keyNames: Record<string, string> = {
  AltLeft: "Left Alt",
  AltRight: "Right Alt",
  ControlLeft: "Left Ctrl",
  ControlRight: "Right Ctrl",
  CapsLock: "Caps Lock",
  ScrollLock: "Scroll Lock",
  Pause: "Pause",
  Insert: "Insert",
  ContextMenu: "Menu",
};
export const keyName = (code: string) => keyNames[code] ?? code;
/** The same keys as `ShortcutKey::from_code` in win-input. */
export const canBeShortcut = (code: string) => code in keyNames || /^F([1-9]|1\d|2[0-4])$/.test(code);
export const megabytes = (bytes: number) => Math.round(bytes / 1e6);
