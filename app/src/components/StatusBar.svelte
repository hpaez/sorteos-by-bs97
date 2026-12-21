<script lang="ts">
  import { onMount } from "svelte";

  import { onProblemLogged, recentProblems, showErrorLog, type Problem } from "../lib/api";
  import { language, t } from "../lib/i18n";

  interface Props {
    version: string;
  }

  let { version }: Props = $props();
  let latest = $state<Problem | null>(null);
  let note = $state("");

  onMount(() => {
    recentProblems().then((all) => (latest = all[0] ?? latest));
    const stop = onProblemLogged((message) => (latest = { at: Date.now(), message }));
    return () => void stop.then((f) => f());
  });

  const time = (at: number): string =>
    new Date(at).toLocaleTimeString($language, { hour: "2-digit", minute: "2-digit" });

  async function openLog(): Promise<void> {
    try {
      await showErrorLog();
      note = "";
    } catch (message) {
      note = String(message);
    }
  }
</script>

<footer>
  <span class="problem" role="status">
    {#if note}
      {note}
    {:else if latest}
      <span class="dot bad">●</span>
      {time(latest.at)} · {latest.message}
      <button class="link" onclick={() => (latest = null)} aria-label={$t("status-dismiss")}>✕</button>
    {:else}
      <span class="dot ok">●</span>
      {$t("status-ok")}
    {/if}
  </span>
  <span class="right">
    <button class="link" onclick={openLog}>{$t("status-open-log")}</button>
    {$t("ui-version", { version })}
  </span>
</footer>

<style>
  /* Always visible, even when the page scrolls. */
  footer {
    position: sticky;
    bottom: 0;
    z-index: 5;
    gap: 1rem;
    border-top: 1px solid var(--surface-2);
  }
  .problem {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .right {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 1rem;
  }
  .dot.ok {
    color: var(--ok);
  }
  .dot.bad {
    color: var(--bad);
  }
  .link {
    padding: 0 0.25rem;
    border: none;
    background: none;
    color: var(--accent-text);
    font-size: inherit;
    cursor: pointer;
  }
</style>
