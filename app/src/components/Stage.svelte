<script lang="ts">
  import { onMount } from "svelte";

  import {
    cancelDraw,
    closeEntries,
    draw,
    newRound,
    reroll,
    onParticipantsChanged,
    reopenEntries,
    reveal,
    round as loadRound,
    type Round,
    type Winner,
  } from "../lib/api";
  import { nextName, sleep, spinDelays } from "../lib/drum";
  import { t } from "../lib/i18n";
  import WinnerCards from "./WinnerCards.svelte";

  let current = $state<Round>({
    phase: "open",
    entrants: [],
    winners: [],
    cards: [],
    announcement: "",
    notice: null,
  });
  /** Winners the drum has already stopped on during this draw. */
  let landed = $state<Winner[]>([]);
  let flashing = $state("");
  let busy = $state(false);
  let skipping = false;
  let error = $state("");

  const animating = $derived(current.phase === "drawing");

  const refresh = async (): Promise<void> => {
    if (!busy) current = await loadRound();
  };

  onMount(() => {
    void refresh();
    const stop = onParticipantsChanged(() => void refresh());
    // Keeps the reply countdowns moving while winners are shown.
    const tick = setInterval(() => current.phase === "revealed" && void refresh(), 1000);
    return () => {
      clearInterval(tick);
      void stop.then((f) => f());
    };
  });

  /** Runs a round command and shows its result or its (translated) refusal. */
  async function run(command: () => Promise<Round>): Promise<void> {
    busy = true;
    try {
      current = await command();
      error = "";
    } catch (message) {
      error = String(message);
    } finally {
      busy = false;
    }
  }

  const reducedMotion = (): boolean => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  async function spin(names: string[], winner: Winner): Promise<void> {
    if (!reducedMotion()) {
      for (const delay of spinDelays()) {
        if (skipping) break;
        flashing = nextName(names, flashing);
        await sleep(delay);
      }
    }
    flashing = winner.display;
    landed = [...landed, winner];
    if (!skipping) await sleep(700);
  }

  /** Draws, animates the drum for each prize, then reveals. A failure cancels the draw. */
  async function start(): Promise<void> {
    busy = true;
    skipping = false;
    landed = [];
    try {
      current = await draw();
      error = "";
      for (const winner of current.winners) await spin(current.entrants, winner);
      current = await reveal();
    } catch (message) {
      error = String(message);
      if (current.phase === "drawing") current = await cancelDraw().catch(() => current);
    } finally {
      busy = false;
      flashing = "";
    }
  }
</script>

<section class="stage">
  <div class="head">
    <h2>{$t(`stage-${current.phase}`)}</h2>
    <span class="hint">{$t("stage-entrants", { count: current.entrants.length })}</span>
  </div>

  <div class={["drum", { spinning: animating }]} aria-live="polite">
    {#if animating}
      <span class="flash">{flashing}</span>
    {:else if current.entrants.length === 0 && current.winners.length === 0}
      <span class="hint">{$t("stage-empty")}</span>
    {:else}
      <span class="names">{current.entrants.slice(0, 12).join(" · ")}{current.entrants.length > 12 ? " …" : ""}</span>
    {/if}
  </div>

  {#if animating && landed.length > 0}
    <ol class="winners">
      {#each landed as winner, i (i)}
        <li>
          <span class="prize">{winner.prize}</span>
          <strong style:color={winner.color || null}>{winner.display}</strong>
        </li>
      {/each}
    </ol>
  {:else if current.phase === "revealed"}
    <WinnerCards
      cards={current.cards}
      announcement={current.announcement}
      {busy}
      onReroll={(login) => run(() => reroll(login))}
    />
  {/if}

  <div class="actions">
    {#if animating}
      <button onclick={() => (skipping = true)}>{$t("stage-skip")}</button>
    {:else}
      {#if current.phase === "open"}
        <button onclick={() => run(closeEntries)} disabled={busy}>{$t("stage-close")}</button>
      {:else if current.phase === "closed"}
        <button onclick={() => run(reopenEntries)} disabled={busy}>{$t("stage-reopen")}</button>
      {/if}
      <button class="primary" onclick={start} disabled={busy || current.entrants.length === 0}>
        {$t(current.phase === "revealed" ? "stage-draw-again" : "stage-draw")}
      </button>
      {#if current.phase === "revealed"}
        <button onclick={() => run(newRound)} disabled={busy}>{$t("stage-new-round")}</button>
      {/if}
    {/if}
  </div>

  {#if current.notice}<p class="hint">{current.notice}</p>{/if}
  {#if error}<p class="warning" role="alert">{error}</p>{/if}
</section>

<style>
  .stage {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 1.25rem;
    border-radius: 10px;
    background: var(--surface);
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 1rem;
  }
  h2 {
    margin: 0;
    font-size: 1.25rem;
  }
  .drum {
    display: grid;
    place-items: center;
    min-height: 6rem;
    padding: 1rem;
    border-radius: 10px;
    background: radial-gradient(circle at 50% 40%, var(--drum-from), var(--sunken));
    border: 2px solid var(--drum-border);
    text-align: center;
  }
  .drum.spinning {
    border-color: var(--accent);
    box-shadow: 0 0 24px var(--glow);
  }
  .flash {
    font-size: 2.25rem;
    font-weight: 800;
    letter-spacing: 0.02em;
  }
  .names {
    color: var(--muted);
  }
  .winners {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    margin: 0;
    padding-left: 1.5rem;
  }
  .winners li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.5rem;
  }
  .prize {
    color: var(--accent-text);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: white;
    font-weight: 700;
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
    color: var(--muted);
  }
</style>
