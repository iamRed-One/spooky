// Browser-only stand-in for the Rust side, so the UI can be worked on and screenshotted without the app.
import type { OverlayName, Snapshot } from "./api";

const query = new URLSearchParams(location.search);
const setup = query.has("setup");
const now = Date.now();
const state: Snapshot = {
  settings: {
    theme: "system",
    overlay: (query.get("overlay") as OverlayName | null) ?? "wisp",
    lang: setup ? null : "en",
    shortcut: "AltLeft",
    mic: null,
    keep_days: 7,
    sound: "classic",
    volume: query.has("mute") ? 0 : 50,
    set_up: !setup,
  },
  languages: [
    { code: "en", bytes: 33400935, installed: !setup },
    { code: "ar", bytes: 31288180, installed: false },
    { code: "de", bytes: 32274593, installed: false },
    { code: "fr", bytes: 32274593, installed: false },
    { code: "ja", bytes: 38764152, installed: false },
  ],
  history: query.has("empty")
    ? []
    : [
        { id: 5, at: now - 12e4, app: "Slack", text: "Can we move the review to Thursday?" },
        { id: 4, at: now - 252e4, app: "Code", text: "The build passes on Windows now." },
        {
          id: 3,
          at: now - 9e7,
          app: "Outlook",
          text: "Thanks for sending this over. I read through the contract last night and it mostly looks good, but I would like to change the payment terms in section four before we sign. Could you ask them whether thirty days works instead of sixty, and let me know what they say before Friday?",
        },
      ],
  problem: query.get("problem"),
  launch_at_login: false,
};

const send = (name: string, detail: unknown) => window.dispatchEvent(new CustomEvent(`mock-${name}`, { detail }));

export async function call(name: string, args: any): Promise<any> {
  if (name === "snapshot") return structuredClone(state);
  if (name === "settings") return structuredClone(state.settings);
  if (name === "microphones") return ["Headset (USB)", "Microphone Array (Realtek Audio)"];
  if (name === "check_mic" && state.problem) throw state.problem;
  if (name === "save_settings") state.settings = args.settings;
  if (name === "launch_at_login") state.launch_at_login = args.on;
  if (name === "delete_dictation") state.history = state.history.filter((d) => d.id !== args.id);
  if (name === "delete_all") state.history = [];
  if (name === "download") {
    const language = state.languages.find((l) => l.code === args.lang)!;
    for (let i = 1; i <= 40; i++) {
      await new Promise((r) => setTimeout(r, 100));
      send("download", { lang: args.lang, done: (language.bytes * i) / 40, total: language.bytes, error: null });
    }
    language.installed = true;
  }
  send("changed", null);
}
