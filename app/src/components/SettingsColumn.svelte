<script lang="ts">
  import { onMount } from "svelte";

  import { giveawaySettings, saveGiveawaySettings, type DistMode, type Settings } from "../lib/api";
  import { t } from "../lib/i18n";

  interface Props {
    /** Whether the streamer is signed in (some rules need it). */
    signedIn: boolean;
  }
  const { signedIn }: Props = $props();

  let settings = $state<Settings | null>(null);
  let error = $state("");

  const windows = [5, 10, 15, 30, 60, 0];
  const replyTimes = [0, 30, 60, 120, 300];
  const modes: DistMode[] = [0, 1, 2, 3, 4];

  onMount(() => {
    giveawaySettings().then((s) => (settings = s));
  });

  /** Every change is saved at once, like version 2.1. */
  async function save(): Promise<void> {
    if (!settings) return;
    try {
      settings = await saveGiveawaySettings($state.snapshot(settings));
      error = "";
    } catch (message) {
      error = String(message);
    }
  }

  function minutes(value: number): string {
    return value === 0 ? $t("settings-window-all") : $t("settings-minutes", { count: value });
  }

  function replyTime(seconds: number): string {
    if (seconds === 0) return $t("settings-reply-unlimited");
    return seconds < 60
      ? $t("settings-seconds", { count: seconds })
      : $t("settings-minutes", { count: seconds / 60 });
  }
</script>

{#if settings}
  <aside class="column">
    <section>
      <h3>{$t("settings-who")}</h3>
      <label><input type="radio" bind:group={settings.Entry} value={0} onchange={save} />{$t("settings-entry-active")}</label>
      <label><input type="radio" bind:group={settings.Entry} value={1} onchange={save} />{$t("settings-entry-keyword")}</label>
      {#if settings.Entry === 0}
        <label class="row">
          {$t("settings-window")}
          <select bind:value={settings.WindowMin} onchange={save}>
            {#each windows as value (value)}<option {value}>{minutes(value)}</option>{/each}
          </select>
        </label>
        <p class="hint">{$t("settings-entry-active-hint")}</p>
      {:else}
        <label class="row">
          {$t("settings-keyword")}
          <input bind:value={settings.Keyword} onchange={save} maxlength="25" />
        </label>
        <label><input type="checkbox" bind:checked={settings.KeywordAnywhere} onchange={save} />{$t("settings-keyword-anywhere")}</label>
        <p class="hint">{$t("settings-entry-keyword-hint", { keyword: settings.Keyword })}</p>
      {/if}
    </section>

    <section>
      <h3>{$t("settings-prizes")}</h3>
      <label class="row">
        {$t("settings-prize-count")}
        <input type="number" min="1" max="50" bind:value={settings.Prizes} onchange={save} />
      </label>
      <p class="label">{$t("settings-dist-question")}</p>
      {#each modes as mode (mode)}
        <label>
          <input type="radio" bind:group={settings.Dist} value={mode} onchange={save} />
          {$t(`dist-${mode}-title`)}<span class="hint"> · {$t(`dist-${mode}-short`)}</span>
        </label>
      {/each}
      <p class="hint box">{$t(`dist-${settings.Dist}-hint`)}</p>
      <label class="stack">
        <span class="hint">{$t("settings-prize-names")}</span>
        <textarea rows="3" bind:value={settings.PrizeNames} onchange={save}></textarea>
      </label>
    </section>

    <section>
      <h3>{$t("settings-rules")}</h3>
      <label class="row">
        {$t("settings-luck", { luck: settings.Luck })}
        <input type="range" min="1" max="10" bind:value={settings.Luck} onchange={save} />
      </label>
      <label><input type="checkbox" bind:checked={settings.SubsOnly} onchange={save} />{$t("settings-subs-only")}</label>
      <label><input type="checkbox" bind:checked={settings.NoOwner} onchange={save} />{$t("settings-no-owner")}</label>
      <label><input type="checkbox" bind:checked={settings.NoMods} onchange={save} />{$t("settings-no-mods")}</label>
      <label><input type="checkbox" bind:checked={settings.ExcludePrev} onchange={save} />{$t("settings-exclude-prev")}</label>
      <label title={signedIn ? "" : $t("settings-needs-sign-in")}>
        <input type="checkbox" bind:checked={settings.IncludeViewers} onchange={save} disabled={!signedIn} />
        {$t("settings-include-viewers")}
      </label>
      <label><input type="checkbox" bind:checked={settings.Announce} onchange={save} />{$t("settings-announce")}</label>
      <label class="row">
        {$t("settings-reply-time")}
        <select bind:value={settings.RespondSec} onchange={save}>
          {#each replyTimes as value (value)}<option {value}>{replyTime(value)}</option>{/each}
        </select>
      </label>
    </section>

    {#if error}<p class="warning" role="alert">{error}</p>{/if}
  </aside>
{/if}

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    overflow-y: auto;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 1rem;
    border-radius: 10px;
    background: var(--surface);
  }
  h3 {
    margin: 0 0 0.25rem;
    font-size: 1rem;
  }
  label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .row {
    justify-content: space-between;
  }
  .stack {
    flex-direction: column;
    align-items: stretch;
  }
  .label {
    margin: 0.5rem 0 0;
    font-weight: 600;
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
    color: var(--muted);
  }
  .box {
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
    background: var(--surface-2);
  }
  .row input:not([type]) {
    width: 9rem;
  }
  input[type="number"] {
    width: 4.5rem;
    text-align: center;
  }
</style>
