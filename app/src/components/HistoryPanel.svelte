<script lang="ts">
  import { onMount } from "svelte";

  import { history, type HistoryEntry } from "../lib/api";
  import { language, t } from "../lib/i18n";

  let entries = $state<HistoryEntry[]>([]);

  onMount(() => {
    history().then((list) => (entries = list));
  });

  const when = (at: number): string =>
    new Intl.DateTimeFormat($language, { dateStyle: "medium", timeStyle: "short" }).format(at);
</script>

<section>
  <h3>{$t("history-title")}</h3>
  {#each entries as entry (entry.At)}
    <article>
      <header>
        <span>{when(entry.At)}</span>
        <span class="hint">#{entry.Channel}</span>
      </header>
      <ul>
        {#each entry.Items as item, i (i)}
          <li>
            <strong>{item.Display}</strong>
            {#if item.Prize}<span class="hint"> · {item.Prize}</span>{/if}
          </li>
        {/each}
      </ul>
    </article>
  {:else}
    <p class="hint">{$t("history-empty")}</p>
  {/each}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 1rem;
    border-radius: 10px;
    background: var(--surface);
    max-height: 24rem;
    overflow-y: auto;
  }
  h3 {
    margin: 0;
    font-size: 1rem;
  }
  article header {
    display: flex;
    justify-content: space-between;
    padding: 0;
    background: none;
    font-size: 0.85rem;
  }
  ul {
    margin: 0.25rem 0 0;
    padding-left: 1.1rem;
  }
  .hint {
    margin: 0;
    color: var(--muted);
  }
</style>
