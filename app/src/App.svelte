<script lang="ts">
  import { onMount } from "svelte";

  import BlacklistPanel from "./components/BlacklistPanel.svelte";
  import HistoryPanel from "./components/HistoryPanel.svelte";
  import ParticipantsPanel from "./components/ParticipantsPanel.svelte";
  import SettingsColumn from "./components/SettingsColumn.svelte";
  import Setup from "./components/Setup.svelte";
  import Stage from "./components/Stage.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import {
    appInfo,
    onLanguageChanged,
    setLanguage,
    signOut,
    setTheme,
    signedInUser,
    type Language,
    type Theme,
  } from "./lib/api";
  import { language, t } from "./lib/i18n";
  import { themeChoice } from "./lib/theme";

  let version = $state("");
  let chosen = $state<Language | "system">("system");
  let problems = $state<string[]>([]);
  let loaded = $state(false);
  let channel = $state("");
  let user = $state<string | null>(null);

  onMount(() => {
    const unlisten = onLanguageChanged((lang) => language.set(lang));
    appInfo().then((info) => {
      version = info.version;
      language.set(info.language);
      chosen = info.languageChosen ? info.language : "system";
      themeChoice.set(info.theme);
      problems = info.loadErrors;
      channel = info.channel;
      loaded = true;
    });
    signedInUser().then((login) => (user = login));
    return () => void unlisten.then((stop) => stop());
  });

  function setupDone(chosen: string, login: string | null): void {
    channel = chosen;
    user = login;
  }

  async function leave(): Promise<void> {
    await signOut();
    user = null;
  }

  async function chooseTheme(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value as Theme | "system";
    const theme = value === "system" ? null : value;
    themeChoice.set(theme);
    await setTheme(theme);
  }

  async function choose(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value as Language | "system";
    chosen = value;
    await setLanguage(value === "system" ? null : value);
  }
</script>

<header>
  <h1>{$t("ui-title")}</h1>
  <div class="choices">
  <label>
    {$t("ui-theme")}
    <select value={$themeChoice ?? "system"} onchange={chooseTheme}>
      <option value="system">{$t("ui-theme-system")}</option>
      <option value="dark">{$t("ui-theme-dark")}</option>
      <option value="light">{$t("ui-theme-light")}</option>
    </select>
  </label>
  <label>
    {$t("ui-language")}
    <select value={chosen} onchange={choose}>
      <option value="system">{$t("ui-language-system")}</option>
      <option value="en">English</option>
      <option value="es">Español</option>
    </select>
  </label>
  </div>
</header>

<main>
  {#each problems as problem (problem)}
    <p class="warning" role="alert">{problem}</p>
  {/each}
  {#if loaded && !channel}
    <Setup onDone={setupDone} />
  {:else if loaded}
    <div class="status">
      <span>{$t("ui-reading-channel", { channel })}</span>
      {#if user}
        <span>
          {$t("ui-signed-in-as", { login: user })}
          <button onclick={leave}>{$t("ui-sign-out")}</button>
        </span>
      {/if}
    </div>
    <div class="columns">
      <div class="stack">
        <SettingsColumn signedIn={user !== null} />
        <BlacklistPanel />
      </div>
      <div class="stack">
        <Stage />
        <ParticipantsPanel />
        <HistoryPanel />
      </div>
    </div>
  {/if}
</main>

<StatusBar {version} />

<style>
  .choices {
    display: flex;
    gap: 1.25rem;
  }
  .status {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 1rem;
    color: var(--muted);
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(18rem, 22rem) 1fr;
    gap: 1.25rem;
    align-items: start;
  }
  /* Narrow windows: one column, the giveaway first. */
  @media (max-width: 900px) {
    .columns {
      grid-template-columns: 1fr;
    }
    .columns > .stack:last-child {
      order: -1;
    }
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
</style>
