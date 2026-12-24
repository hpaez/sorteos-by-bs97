<script lang="ts">
  import { onMount } from "svelte";

  import { checkUpdate, installUpdate, type NewVersion } from "../lib/api";
  import { t } from "../lib/i18n";

  let found = $state<NewVersion | null>(null);
  let busy = $state(false);
  let error = $state("");

  onMount(() => {
    void checkUpdate().then((update) => (found = update));
  });

  async function install(): Promise<void> {
    busy = true;
    error = "";
    try {
      await installUpdate();
    } catch (message) {
      error = String(message);
      busy = false;
    }
  }
</script>

{#if found}
  <section aria-labelledby="update-title">
    <h3 id="update-title">{$t("update-available", { version: found.version })}</h3>
    {#if found.notes}<p class="notes">{found.notes}</p>{/if}
    <p class="hint">{$t("update-restart-hint")}</p>
    {#if error}<p class="warning" role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="primary" onclick={install} disabled={busy}>
        {$t(busy ? "update-installing" : "update-install")}
      </button>
      <button onclick={() => (found = null)} disabled={busy}>{$t("update-later")}</button>
    </div>
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    margin-bottom: 1.25rem;
    padding: 1rem;
    border-left: 3px solid var(--accent);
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
  .notes {
    max-height: 9rem;
    overflow-y: auto;
    white-space: pre-line;
  }
  .hint {
    font-size: 0.85rem;
    color: var(--muted);
  }
  .actions {
    display: flex;
    gap: 0.5rem;
  }
</style>
