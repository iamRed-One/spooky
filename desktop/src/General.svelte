<script lang="ts">
  import {
    byName,
    call,
    canBeShortcut,
    keyName,
    languageName,
    megabytes,
    type Download,
    type Settings,
    type Snapshot,
    type SoundSet,
    type Theme,
  } from "./api";
  import DownloadPill from "./DownloadPill.svelte";
  import Icon from "./Icon.svelte";
  import Key from "./Key.svelte";
  import OverlayPicker from "./OverlayPicker.svelte";
  import { play, soundNames } from "./sounds";

  type Props = {
    app: Snapshot;
    download: Download | undefined;
    start: (lang: string) => Promise<void>;
    save: (change: Partial<Settings>) => Promise<void>;
  };
  let { app, download, start, save }: Props = $props();

  let confirming = $state(false);
  let microphones = $state<string[]>([]);
  let capturing = $state(false);
  let pressed = $state("");

  const findMicrophones = async () => {
    microphones = await call("microphones");
  };
  $effect(() => void findMicrophones());

  function press(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    if (e.code === "Escape") capturing = false;
    // AltGr arrives as Left Ctrl and Right Alt together, so it never counts as held alone
    pressed = e.getModifierState("AltGraph") ? "AltGr" : e.code;
  }

  // On release: a key that is still held would start a dictation as soon as it became the shortcut
  async function release(e: KeyboardEvent) {
    if (!capturing || e.code !== pressed || !canBeShortcut(pressed)) return;
    e.preventDefault();
    capturing = false;
    await save({ shortcut: pressed });
  }
  const settings = $derived(app.settings);
  const installed = (lang: string) => app.languages.some((l) => l.code === lang && l.installed);

  async function pick(lang: string) {
    if (!installed(lang)) await start(lang);
    if (installed(lang)) await save({ lang });
  }

  async function changeSound(change: Partial<Pick<Settings, "sound" | "volume">>) {
    await save(change);
    const { sound, volume } = settings;
    play(`${sound}/start`, volume);
    setTimeout(() => play(`${sound}/stop`, volume), 700);
  }
</script>

<svelte:window onkeydown={press} onkeyup={release} onblur={() => (capturing = false)} onfocus={findMicrophones} />

<header><h2>General</h2></header>
<div class="body">
  <div class="card">
    <div class="row tall">
      <i class={{ bad: !!app.problem }}></i>
      {#if app.problem}
        <p role="alert">Not ready<small>{app.problem}</small></p>
        <button onclick={() => call("open_mic_settings")}>Microphone settings</button>
      {:else}
        <p>Ready anywhere<small>Hold to dictate, or tap twice to go hands-free</small></p>
        <Key label={keyName(settings.shortcut)} />
      {/if}
    </div>
  </div>

  <h3>Dictation</h3>
  <div class="card">
    <div class="row">
      <Icon name="keyboard" />
      {#if capturing}
        <p role="status">
          Press the new key
          <small>
            {pressed && !canBeShortcut(pressed) ? "That key is needed for typing. Use" : "Use"} Ctrl, Alt, Caps Lock, Insert or F1 to F24
          </small>
        </p>
        <button onclick={() => (capturing = false)}>Cancel</button>
      {:else}
        <p>Dictation shortcut</p>
        <Key label={keyName(settings.shortcut)} />
        <button
          aria-label="Change dictation shortcut"
          onclick={() => {
            pressed = "";
            capturing = true;
          }}>Change</button
        >
      {/if}
    </div>
    <div class="row">
      <Icon name="copy" />
      <p>Paste the last dictation again</p>
      <span><Key label="Ctrl" /> <Key label="Left Alt" /> <Key label="V" /></span>
    </div>
    <div class="row">
      <Icon name="mic" />
      <label for="mic">Microphone</label>
      <select id="mic" value={settings.mic ?? ""} onchange={(e) => save({ mic: e.currentTarget.value || null })}>
        <option value="">Windows default</option>
        {#if settings.mic && !microphones.includes(settings.mic)}
          <option value={settings.mic}>{settings.mic} (not connected)</option>
        {/if}
        {#each microphones as name (name)}<option value={name}>{name}</option>{/each}
      </select>
    </div>
    <div class="row">
      <Icon name="language" />
      {#if download}
        <p>Language</p>
        <DownloadPill {download} start={pick} />
      {:else}
        <label for="lang">Language</label>
        <select id="lang" value={settings.lang} onchange={(e) => pick(e.currentTarget.value)}>
          {#each byName(app.languages) as l (l.code)}
            <option value={l.code}>{languageName(l.code)}{l.installed ? "" : ` (${megabytes(l.bytes)} MB)`}</option>
          {/each}
        </select>
      {/if}
    </div>
  </div>

  <h3>Overlay</h3>
  <div class="card">
    <OverlayPicker value={settings.overlay} choose={(overlay) => save({ overlay })} />
  </div>

  <h3>History</h3>
  <div class="card">
    <div class="row tall">
      <Icon name="clock" />
      <label for="keep">Retention<small>Shortening this removes older dictations now. Audio is never saved.</small></label>
      <select
        id="keep"
        value={String(settings.keep_days)}
        onchange={(e) => save({ keep_days: e.currentTarget.value === "null" ? null : Number(e.currentTarget.value) })}
      >
        <option value="0">Don't keep</option>
        <option value="1">1 day</option>
        <option value="7">7 days</option>
        <option value="30">30 days</option>
        <option value="null">Forever</option>
      </select>
    </div>
    <div class="row">
      <Icon name="trash" />
      {#if confirming}
        <p>Clear all history?</p>
        <button onclick={() => (confirming = false)}>Keep</button>
        <button class="danger" onclick={() => call("delete_all").then(() => (confirming = false))}>Clear all</button>
      {:else}
        <p>Clear all history</p>
        <button disabled={!app.history.length} onclick={() => (confirming = true)}>Clear…</button>
      {/if}
    </div>
  </div>

  <h3>Application</h3>
  <div class="card">
    <div class="row">
      <Icon name="sun" />
      <label for="theme">Theme</label>
      <select id="theme" value={settings.theme} onchange={(e) => save({ theme: e.currentTarget.value as Theme })}>
        <option value="system">Same as Windows</option>
        <option value="light">Light</option>
        <option value="dark">Dark</option>
      </select>
    </div>
    <div class="row">
      <Icon name="power" />
      <label for="login">Launch at login</label>
      <input
        id="login"
        type="checkbox"
        role="switch"
        checked={app.launch_at_login}
        onchange={(e) => call("launch_at_login", { on: e.currentTarget.checked })}
      />
    </div>
    <div class="row">
      <Icon name="sound" />
      <label for="sound">Sounds</label>
      <input
        type="range"
        aria-label="Sound volume"
        min="0"
        max="100"
        step="5"
        value={settings.volume}
        onchange={(e) => changeSound({ volume: e.currentTarget.valueAsNumber })}
      />
      <span class="volume">{settings.volume ? `${settings.volume}%` : "Off"}</span>
      <select
        id="sound"
        value={settings.sound}
        onchange={(e) => changeSound({ sound: e.currentTarget.value as SoundSet })}
      >
        {#each Object.entries(soundNames) as [value, name] (value)}<option {value}>{name}</option>{/each}
      </select>
    </div>
  </div>
</div>

<style>
  header {
    display: flex;
    align-items: center;
    height: 56px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line);
  }

  .body {
    height: calc(100vh - 72px);
    padding: 16px 16px 32px;
    overflow-y: auto;
  }

  h3 {
    margin: 24px 16px 8px;
    color: var(--muted);
    font-size: 13px;
    line-height: 16px;
    font-weight: 530;
  }

  .card {
    border-radius: 8px;
    background: var(--card);
    box-shadow: 0 0 0 0.5px var(--ring);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 6px 12px 6px 16px;
  }

  .tall {
    min-height: 60px;
  }

  .row + .row {
    border-top: 1px solid var(--line);
  }

  .row > :global(svg) {
    color: var(--muted);
  }

  p,
  label {
    display: grid;
    flex: 1;
  }

  i {
    flex: none;
    width: 8px;
    height: 8px;
    margin: 0 4px;
    border-radius: 50%;
    background: var(--success);
  }

  .bad {
    background: var(--danger);
  }

  .volume {
    min-width: 32px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  input[type="range"] {
    width: 96px;
    padding: 0;
    accent-color: var(--accent);
  }

  input[type="checkbox"] {
    position: relative;
    width: 34px;
    height: 20px;
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: 10px;
    background: var(--switch-off);
    appearance: none;
  }

  input[type="checkbox"]::before {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 8px;
    background: #ffffff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
    content: "";
    transition: transform 160ms var(--ease-out);
  }

  input[type="checkbox"]:checked {
    background: var(--accent);
  }

  input[type="checkbox"]:checked::before {
    background: var(--panel);
    transform: translateX(14px);
  }
</style>
