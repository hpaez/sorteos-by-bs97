<script lang="ts">
  import { onMount } from "svelte";

  import { blacklist, block, restoreBots, unblock } from "../lib/api";
  import { t } from "../lib/i18n";

  let names = $state<string[]>([]);
  let selected = $state<string[]>([]);
  let typed = $state("");
  let notice = $state("");
  let error = $state("");

  const refresh = async (): Promise<void> => {
    names = await blacklist();
    selected = selected.filter((n) => names.includes(n));
  };

  onMount(refresh);

  /** Runs a change, then shows the list as saved (or the translated error). */
  async function run(change: () => Promise<string>): Promise<void> {
    try {
      notice = await change();
      error = "";
    } catch (message) {
      error = String(message);
    }
    await refresh();
  }

  function add(event: SubmitEvent): void {
    event.preventDefault();
    void run(async () => {
      const invalid = await block(typed);
      typed = "";
      return invalid.length > 0 ? $t("blacklist-invalid", { names: invalid.join(", ") }) : "";
    });
  }

  const remove = (): Promise<void> =>
    run(async () => {
      await unblock(selected);
      return "";
    });

  const restore = (): Promise<void> =>
    run(async () => {
      await restoreBots();
      return $t("blacklist-bots-restored");
    });
</script>

<section>
  <h3>{$t("blacklist-title", { count: names.length })}</h3>
  <ul class="list">
    {#each names as name (name)}
      <li><label><input type="checkbox" bind:group={selected} value={name} />{name}</label></li>
    {:else}
      <li class="hint">{$t("blacklist-empty")}</li>
    {/each}
  </ul>
  <div class="actions">
    <button onclick={remove} disabled={selected.length === 0}>{$t("blacklist-remove")}</button>
    <button onclick={restore}>{$t("blacklist-restore-bots")}</button>
  </div>
  <form onsubmit={add}>
    <input bind:value={typed} placeholder={$t("blacklist-placeholder")} aria-label={$t("blacklist-placeholder")} />
    <button type="submit" disabled={typed.trim() === ""}>{$t("blacklist-block")}</button>
  </form>
  {#if notice}<p class="hint">{notice}</p>{/if}
  {#if error}<p class="warning" role="alert">{error}</p>{/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 1rem;
    border-radius: 10px;
    background: var(--surface);
  }
  h3 {
    margin: 0;
    font-size: 1rem;
  }
  .list {
    max-height: 10rem;
    margin: 0;
    padding: 0.25rem 0.5rem;
    overflow-y: auto;
    list-style: none;
    border-radius: 6px;
    background: var(--surface-2);
  }
  label {
    display: flex;
    gap: 0.5rem;
  }
  .actions,
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  form input {
    flex: 1;
    min-width: 0;
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
    color: var(--muted);
  }
</style>
