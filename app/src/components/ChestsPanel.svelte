<script lang="ts">
  import { onMount } from "svelte";

  import {
    chestRound,
    clearChests,
    drawChests,
    markChestsGiven,
    openStreamloots,
    type ChestPool,
    type ChestRound,
  } from "../lib/api";
  import { t } from "../lib/i18n";

  const MAX_CHESTS = 500;

  let count = $state(10);
  let pool = $state<ChestPool>("everyone");
  let drawn = $state<ChestRound | null>(null);
  let busy = $state(false);
  let error = $state("");
  /** What was just copied: a login, or "message" for the chat lines. */
  let copied = $state("");

  onMount(() => {
    chestRound().then((last) => (drawn = last));
  });

  async function run(action: () => Promise<ChestRound | null>): Promise<void> {
    busy = true;
    try {
      drawn = await action();
      error = "";
    } catch (message) {
      error = String(message);
    } finally {
      busy = false;
    }
  }

  function draw(event: SubmitEvent): void {
    event.preventDefault();
    void run(() => drawChests(Math.min(Math.max(1, Math.round(count)), MAX_CHESTS), pool));
  }

  async function copy(text: string, what: string): Promise<void> {
    await navigator.clipboard.writeText(text);
    copied = what;
    setTimeout(() => (copied = copied === what ? "" : copied), 2000);
  }

  const clear = (): Promise<void> => run(async () => (await clearChests(), null));
</script>

<div class="page">
  <section class="setup">
    <p class="hint">{$t("chests-intro")}</p>
    <form onsubmit={draw}>
      <label>
        {$t("chests-count")}
        <input type="number" min="1" max={MAX_CHESTS} bind:value={count} required />
      </label>
      <label>
        {$t("chests-pool")}
        <select bind:value={pool}>
          <option value="everyone">{$t("chests-pool-everyone")}</option>
          <option value="subs">{$t("chests-pool-subs")}</option>
        </select>
      </label>
      <button class="primary" type="submit" disabled={busy}>{$t("chests-draw")}</button>
    </form>
    {#if error}<p class="warning" role="alert">{error}</p>{/if}
  </section>

  {#if drawn}
    <section class="result">
      <div class="head">
        <h3>{$t("chests-progress", { given: drawn.given, total: drawn.total })}</h3>
        <progress max={drawn.total} value={drawn.given}></progress>
      </div>
      <p class="hint">{$t("chests-how-to-gift")}</p>
      <ul>
        {#each drawn.winners as row (row.login)}
          <li class={{ given: row.given }}>
            <label class="tick">
              <input
                type="checkbox"
                checked={row.given}
                disabled={busy}
                onchange={(e) => run(() => markChestsGiven(row.login, e.currentTarget.checked))}
              />
              <strong style:color={row.color || null}>{row.display}</strong>
            </label>
            <span class="count">{$t("chests-count-of", { count: row.chests })}</span>
            <button class="small" onclick={() => copy(row.login, row.login)}>
              {copied === row.login ? $t("winner-copied") : $t("chests-copy-name")}
            </button>
          </li>
        {/each}
      </ul>
      <div class="actions">
        <button class="primary" onclick={() => drawn && openStreamloots(drawn.pageUrl)}>
          {$t("chests-open-streamloots")}
        </button>
        <button onclick={() => drawn && copy(drawn.message.join("\n"), "message")}>
          {copied === "message" ? $t("winner-copied") : $t("chests-copy-message")}
        </button>
        <button onclick={clear} disabled={busy}>{$t("chests-clear")}</button>
      </div>
      <details>
        <summary>{$t("chests-message-preview")}</summary>
        {#each drawn.message as line, i (i)}<p class="line">{line}</p>{/each}
      </details>
    </section>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    max-width: 48rem;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 1rem;
    border-radius: 10px;
    background: var(--surface);
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 1rem;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0.75rem;
  }
  form label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.85rem;
    color: var(--muted);
  }
  form input {
    width: 7rem;
  }
  .head {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  progress {
    width: 100%;
    height: 0.5rem;
    accent-color: var(--accent);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 0.75rem;
    padding: 0.4rem 0.6rem;
    border-radius: 8px;
    background: var(--surface-2);
  }
  li.given {
    opacity: 0.55;
  }
  li.given strong {
    text-decoration: line-through;
  }
  .tick {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-width: 0;
  }
  .tick strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    font-weight: 700;
    color: var(--accent-text);
  }
  .small {
    padding: 0.2rem 0.6rem;
    font-size: 0.8rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .hint,
  summary {
    font-size: 0.85rem;
    color: var(--muted);
  }
  .line {
    margin-top: 0.4rem;
    padding: 0.5rem;
    border-radius: 6px;
    background: var(--sunken);
    font-size: 0.85rem;
  }
</style>
