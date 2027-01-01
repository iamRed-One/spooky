<script lang="ts">
  import { call, on, type Download, type Settings, type Snapshot } from "./api";
  import Bird from "./Bird.svelte";
  import General from "./General.svelte";
  import History from "./History.svelte";
  import Icon from "./Icon.svelte";
  import Setup from "./Setup.svelte";

  let app = $state<Snapshot>();
  let download = $state<Download>();
  let pane = $state<"general" | "history">("general");

  const refresh = async () => {
    app = await call("snapshot");
  };
  $effect(() => {
    void refresh();
    const stops = [on("changed", refresh), on("download", (d) => (download = d))];
    return () => stops.forEach((stop) => stop());
  });

  async function start(lang: string) {
    download = { lang, done: 0, total: 1, error: null };
    try {
      await call("download", { lang });
      await refresh();
      download = undefined;
    } catch (e) {
      download = { lang, done: 0, total: 1, error: String(e) };
    }
  }

  async function save(change: Partial<Settings>) {
    await call("save_settings", { settings: { ...app!.settings, ...change } });
    await refresh();
  }

  let systemDark = $state(matchMedia("(prefers-color-scheme: dark)").matches);
  matchMedia("(prefers-color-scheme: dark)").onchange = (e) => (systemDark = e.matches);
  const theme = $derived(app?.settings.theme ?? "system");
  const dark = $derived(theme === "dark" || (theme === "system" && systemDark));
  $effect(() => {
    document.documentElement.style.colorScheme = theme === "system" ? "light dark" : theme;
  });

  function keys(e: KeyboardEvent) {
    if (!e.ctrlKey || !app?.settings.set_up) return;
    if (e.key === "1" || e.key === ",") pane = "general";
    else if (e.key === "2") pane = "history";
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={keys} />

{#if app && !app.settings.set_up}
  <Setup {app} {download} {start} {save} />
{:else if app}
  <div class="window">
    <nav aria-label="Main">
      <div class="brand"><Bird size={34} />Spooky</div>
      <button aria-current={pane === "general" ? "page" : undefined} onclick={() => (pane = "general")}>
        <Icon name="general" />General
      </button>
      <button aria-current={pane === "history" ? "page" : undefined} onclick={() => (pane = "history")}>
        <Icon name="history" />History
      </button>
      <footer>
        <button
          class="ghost icon"
          aria-label={dark ? "Use light theme" : "Use dark theme"}
          title={dark ? "Light theme" : "Dark theme"}
          onclick={() => save({ theme: dark ? "light" : "dark" })}
        >
          <Icon name={dark ? "sun" : "moon"} />
        </button>
        <button class="ghost" onclick={() => call("quit")}>Quit</button>
      </footer>
    </nav>
    <main>
      {#if pane === "general"}
        <General {app} {download} {start} {save} />
      {:else}
        <History {app} openRetention={() => (pane = "general")} />
      {/if}
    </main>
  </div>
{/if}

<style>
  .window {
    display: grid;
    grid-template-columns: 200px 1fr;
    height: 100vh;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 12px 8px 0;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 8px 14px;
    font-size: 15px;
    font-weight: 600;
  }

  nav > button {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0 8px;
    border-radius: 8px;
    background: transparent;
    box-shadow: none;
    color: var(--muted);
    font-weight: 440;
  }

  nav > button[aria-current] {
    background: var(--selected);
    color: var(--text);
    font-weight: 530;
  }

  nav > button[aria-current] :global(svg) {
    color: var(--accent);
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: auto -8px 0;
    padding: 8px;
    border-top: 1px solid var(--line);
  }

  footer button {
    font-size: 12px;
    font-weight: 440;
  }

  footer .icon {
    padding: 0 8px;
  }

  main {
    margin: 8px 8px 8px 0;
    overflow: hidden;
    border-radius: 8px;
    background: var(--panel);
    box-shadow: 0 0 0 0.5px var(--ring);
  }
</style>
