<script lang="ts">
  import { call, keyName, type Snapshot } from "./api";
  import Bird from "./Bird.svelte";
  import Icon from "./Icon.svelte";

  let { app, openRetention }: { app: Snapshot; openRetention: () => void } = $props();

  let query = $state("");
  let selected = $state<number>();
  let copied = $state(false);

  const found = $derived(app.history.filter((d) => d.text.toLowerCase().includes(query.trim().toLowerCase())));
  const current = $derived(found.find((d) => d.id === selected) ?? found[0]);
  const when = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

  function ago(at: number) {
    const minutes = Math.floor((Date.now() - at) / 6e4);
    if (minutes < 1) return "now";
    if (minutes < 60) return `${minutes}m ago`;
    if (minutes < 1440) return `${Math.floor(minutes / 60)}h ago`;
    return `${Math.floor(minutes / 1440)}d ago`;
  }

  async function copy(text: string) {
    await call("copy", { text });
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function move(e: KeyboardEvent) {
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!step || !current) return;
    e.preventDefault();
    selected = found[Math.min(found.length - 1, Math.max(0, found.indexOf(current) + step))]?.id;
  }
</script>

<header>
  <h2>History</h2>
  <button onclick={openRetention}>Retention</button>
</header>

{#if app.history.length === 0}
  <div class="empty">
    <Bird size={84} />
    {#if app.settings.keep_days === 0}
      <h2>History is off</h2>
      <p>New dictations aren't saved</p>
    {:else}
      <h2>Nothing here yet</h2>
      <p>Hold {keyName(app.settings.shortcut)} in any text field and speak</p>
    {/if}
  </div>
{:else}
  <div class="split">
    <div class="list">
      <div class="search">
        <Icon name="search" />
        <input type="search" aria-label="Search history" placeholder="Search history" bind:value={query} onkeydown={move} />
      </div>
      <ul>
        {#each found as d (d.id)}
          <li>
            <button
              class="item"
              aria-current={d === current ? "true" : undefined}
              onmousedown={() => (selected = d.id)}
              onclick={() => (selected = d.id)}
              onkeydown={move}
            >
              <span>{d.text}</span><small>{ago(d.at)}</small><small class="from">{d.app || "Unknown app"}</small>
            </button>
          </li>
        {:else}
          <li class="none">
            <p>No dictations match "{query}"</p>
            <button onclick={() => (query = "")}>Clear search</button>
          </li>
        {/each}
      </ul>
    </div>
    {#if current}
      <article>
        <div class="title">
          <h2>Dictation</h2>
          <button class="ghost icon" aria-label={copied ? "Copied" : "Copy"} title="Copy" onclick={() => copy(current.text)}>
            <span class={{ copied }}><Icon name={copied ? "check" : "copy"} /></span>
          </button>
          <button
            class="ghost icon"
            aria-label="Delete"
            title="Delete"
            onclick={() => call("delete_dictation", { id: current.id })}
          >
            <Icon name="trash" />
          </button>
        </div>
        <small>{ago(current.at)}</small>
        <p class="text">{current.text}</p>
        <dl>
          <dt>Application</dt>
          <dd>{current.app || "Unknown"}</dd>
          <dt>Date</dt>
          <dd>{when.format(current.at)}</dd>
        </dl>
      </article>
    {/if}
  </div>
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 56px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line);
  }

  .split {
    display: grid;
    grid-template-columns: 2fr 3fr;
    height: calc(100vh - 72px);
  }

  .list {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border-right: 1px solid var(--line);
  }

  .search {
    position: relative;
    margin: 10px 16px;
    color: var(--muted);
  }

  .search :global(svg) {
    position: absolute;
    top: 7px;
    left: 10px;
  }

  .search input {
    width: 100%;
    padding-left: 32px;
    color: var(--text);
  }

  ul {
    flex: 1;
    margin: 0;
    padding: 0 16px 16px;
    overflow-y: auto;
    list-style: none;
  }

  .item {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0 12px;
    width: 100%;
    min-height: 52px;
    padding: 6px 10px;
    background: transparent;
    box-shadow: none;
    font-weight: 440;
    text-align: left;
  }

  .item:active:not(:disabled) {
    transform: none;
  }

  .item[aria-current],
  .item[aria-current]:hover:not(:disabled) {
    background: var(--selected);
    font-weight: 530;
  }

  .item span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .item small {
    font-size: 11px;
    font-weight: 440;
    font-variant-numeric: tabular-nums;
  }

  .from {
    grid-column: 1 / -1;
  }

  .none {
    display: grid;
    justify-items: start;
    gap: 8px;
    padding: 8px 10px;
    color: var(--muted);
  }

  article {
    padding: 12px 16px 24px 24px;
    overflow-y: auto;
  }

  .title {
    display: flex;
    align-items: center;
  }

  .title h2 {
    flex: 1;
    font-size: 18px;
    line-height: 24px;
  }

  .icon {
    padding: 0 6px;
  }

  .copied {
    color: var(--success);
  }

  .text {
    margin: 16px 0 24px;
    font-size: 14px;
    line-height: 21px;
    overflow-wrap: anywhere;
    white-space: pre-line;
    user-select: text;
  }

  dl {
    display: grid;
    grid-template-columns: 100px 1fr;
    margin: 0;
  }

  dt,
  dd {
    margin: 0;
    padding: 6px 0;
    border-top: 1px solid var(--line);
  }

  dt {
    color: var(--muted);
  }

  .empty {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 4px;
    height: calc(100vh - 128px);
    color: var(--muted);
  }

  .empty h2 {
    margin-top: 12px;
    color: var(--text);
  }
</style>
