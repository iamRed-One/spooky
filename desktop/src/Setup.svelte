<script lang="ts">
  import {
    byName,
    call,
    keyName,
    languageName,
    megabytes,
    on,
    type Download,
    type PillState,
    type Settings,
    type Snapshot,
  } from "./api";
  import Bird from "./Bird.svelte";
  import DownloadPill from "./DownloadPill.svelte";
  import Icon from "./Icon.svelte";
  import Key from "./Key.svelte";
  import { play } from "./sounds";

  type Props = {
    app: Snapshot;
    download: Download | undefined;
    start: (lang: string) => Promise<void>;
    save: (change: Partial<Settings>) => Promise<void>;
  };
  let { app, download, start, save }: Props = $props();

  let step = $state<"language" | "microphone" | "try" | "ready">("language");
  let mic = $state<"unknown" | "checking" | "allowed">("unknown");
  let micProblem = $state("");
  let pill = $state<PillState["kind"]>("idle");
  let down = $state(false);
  let reply = $state("");
  let field = $state<HTMLTextAreaElement>();

  const mine = navigator.language.split("-")[0];
  let lang = $derived(app.settings.lang ?? app.languages.find((l) => l.code === mine)?.code ?? "en");
  const chosen = $derived(app.languages.find((l) => l.code === lang));
  const installed = $derived(!!chosen?.installed);
  const shortcut = $derived(app.settings.shortcut);
  const other = $derived(shortcut === "AltLeft" ? "ControlRight" : "AltLeft");
  const volume = $derived(app.settings.volume);

  $effect(() => on("pill", (next) => (pill = next.kind)));
  $effect(() => {
    if (step === "try" && installed) field?.focus();
  });
  $effect(() => {
    if (step !== "ready") return;
    const notes = (["build_1", "build_2", "build_3"] as const).map((note, i) =>
      setTimeout(() => play(`setup/${note}`, volume), 150 + i * 170),
    );
    return () => notes.forEach(clearTimeout);
  });

  async function pickLanguage() {
    play("setup/shortcut_down", volume);
    await save({ lang });
    if (!installed) void start(lang);
    step = "microphone";
  }

  async function allowMic() {
    mic = "checking";
    micProblem = "";
    try {
      await call("check_mic");
      mic = "allowed";
      play("setup/permission_tick", volume);
      setTimeout(() => {
        if (step === "microphone") step = "try";
      }, 700);
    } catch (e) {
      mic = "unknown";
      micProblem = String(e);
    }
  }

  function press(e: KeyboardEvent, pressed: boolean) {
    if (e.code !== shortcut || down === pressed) return;
    down = pressed;
    play(pressed ? "setup/shortcut_down" : "setup/shortcut_up", volume);
  }
</script>

<svelte:window onkeydown={(e) => press(e, true)} onkeyup={(e) => press(e, false)} onblur={() => (down = false)} />

<div class="top">
  {#if step === "microphone" && !download}
    <button class="ghost back" onclick={() => (step = "language")}>Back</button>
  {/if}
  {#if download}<DownloadPill {download} {start} />{/if}
  {#if step === "try"}
    <button class="ghost skip" onclick={() => (step = "ready")}>Skip</button>
  {/if}
</div>

{#key step}
  <main>
    <div class="bird"><Bird size={step === "ready" ? 116 : 72} arrive={step === "ready"} /></div>
    {#if step === "language"}
      <h1>Hold a key. Speak. It types.</h1>
      <p class="lead">Pick the language you speak.</p>
      <div class="card">
        <Icon name="language" />
        <label for="lang">Language<small>{megabytes(chosen?.bytes ?? 0)}&nbsp;MB, downloaded once</small></label>
        <select id="lang" bind:value={lang}>
          {#each byName(app.languages) as l (l.code)}<option value={l.code}>{languageName(l.code)}</option>{/each}
        </select>
      </div>
      <button class="primary" onclick={pickLanguage}>Continue</button>
    {:else if step === "microphone"}
      <h1>Let Spooky hear you</h1>
      <p class="lead">It only listens while you dictate.</p>
      <div class="card">
        <Icon name="mic" />
        {#if micProblem}
          <p role="alert">Microphone<small class="problem">{micProblem}</small></p>
          <button onclick={() => call("open_mic_settings")}>Open Settings</button>
          <button class="primary" onclick={allowMic}>Try again</button>
        {:else}
          <p>Microphone<small>Turns your speech into text</small></p>
          {#if mic === "allowed"}
            <span class="allowed" role="status"><Icon name="check" />Allowed</span>
          {:else}
            <button class="primary" disabled={mic === "checking"} onclick={allowMic}>Allow</button>
          {/if}
        {/if}
      </div>
    {:else if step === "try"}
      <h1>{installed ? "Your turn" : "Almost ready"}</h1>
      <p class="lead">
        {#if installed}
          Hold <Key label={keyName(shortcut)} {down} /> and answer Ada.
        {:else if download && !download.error}
          {languageName(lang)} is still downloading.
        {:else}
          {languageName(lang)} still needs to download.
        {/if}
      </p>
      <div class={["message", { live: pill === "listening" }]}>
        <span class="avatar" aria-hidden="true">A</span>
        <p><strong>Ada</strong>Lunch today? Tell me where and when</p>
        <textarea
          bind:this={field}
          bind:value={reply}
          rows="3"
          aria-label="Your reply"
          placeholder="Your words land here"
          disabled={!installed}
        ></textarea>
      </div>
      {#if reply.trim() && pill !== "listening" && pill !== "finalising"}
        <button class="primary" onclick={() => (step = "ready")}>Continue</button>
      {:else if installed}
        <div class="capsule" role="status">
          <i class={{ on: pill === "listening" }}></i>
          {pill === "listening" ? "Listening" : pill === "finalising" ? "Writing" : "Not recording"}
        </div>
      {:else if !download}
        <button class="primary" onclick={() => start(lang)}>Download {languageName(lang)}</button>
      {/if}
      <button class="ghost" onclick={() => save({ shortcut: other })}>Use {keyName(other)} instead</button>
    {:else}
      <h1>{installed ? "Spooky is ready" : "Almost ready"}</h1>
      <p class="lead">Hold <Key label={keyName(shortcut)} {down} /> anywhere, then talk.</p>
      <div class="capsule">Lives quietly in your system tray</div>
      <div class="login">
        Open it when your PC starts?
        {#if app.launch_at_login}
          <span class="allowed" role="status"><Icon name="check" />On</span>
        {:else}
          <button onclick={() => call("launch_at_login", { on: true })}>Launch at login</button>
        {/if}
      </div>
      <div class="actions">
        <button
          onclick={() => {
            reply = "";
            step = "try";
          }}>Try again</button
        >
        <button class="primary" disabled={!installed} onclick={() => save({ set_up: true })}>
          Start using Spooky
        </button>
      </div>
    {/if}
  </main>
{/key}

<footer><Icon name="lock" />Your voice never leaves this computer.</footer>

<style>
  .top {
    position: fixed;
    inset: 0 0 auto;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    height: 48px;
  }

  .back {
    position: absolute;
    left: 16px;
  }

  .skip {
    position: absolute;
    right: 16px;
  }

  main {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: safe center;
    gap: 10px;
    height: 100vh;
    overflow-y: auto;
    padding: 56px 24px 64px;
    text-align: center;
    animation: arrive 320ms var(--ease-out) both;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .bird {
    margin-bottom: 10px;
  }

  .lead {
    margin-bottom: 14px;
    color: var(--muted);
    font-size: 15px;
    line-height: 26px;
  }

  .card,
  .message {
    width: min(440px, 100%);
    margin-bottom: 14px;
    border-radius: 8px;
    background: var(--panel);
    box-shadow:
      0 0 0 0.5px var(--ring),
      0 1px 3px rgb(0 0 0 / 0.12);
    text-align: left;
  }

  .card {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 60px;
    padding: 10px 14px 10px 16px;
  }

  .card p,
  .card label {
    display: grid;
    flex: 1;
    font-weight: 530;
  }

  .card small {
    font-weight: 440;
  }

  .card .problem {
    color: var(--danger);
  }

  .allowed {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--success);
    font-weight: 530;
  }

  .message {
    display: grid;
    grid-template-columns: 32px 1fr;
    gap: 12px;
    padding: 14px;
    border-radius: 14px;
    transition: box-shadow 160ms var(--ease-out);
  }

  .message p {
    display: grid;
  }

  .message strong {
    font-weight: 600;
  }

  .live {
    box-shadow:
      0 0 0 1px var(--accent),
      0 0 24px color-mix(in srgb, var(--accent) 22%, transparent);
  }

  .avatar {
    display: grid;
    height: 32px;
    border-radius: 8px;
    background: var(--accent);
    color: var(--panel);
    font-weight: 600;
    place-items: center;
  }

  textarea {
    grid-column: 1 / -1;
    padding: 8px 12px;
    font-size: 14px;
    line-height: 21px;
    resize: none;
  }

  .capsule {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 14px;
    border-radius: 14px;
    background: var(--panel);
    box-shadow: 0 0 0 0.5px var(--ring);
    color: var(--muted);
    font-size: 12px;
  }

  .capsule i {
    width: 7px;
    height: 7px;
    border: 1.5px solid currentColor;
    border-radius: 50%;
  }

  .capsule .on {
    border-color: var(--accent);
    background: var(--accent);
  }

  .login,
  .actions {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 10px;
  }

  footer {
    position: fixed;
    inset: auto 0 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--muted);
  }
</style>
