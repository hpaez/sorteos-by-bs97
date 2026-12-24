<script lang="ts">
  import { onMount } from "svelte";

  import ChestsPanel from "./components/ChestsPanel.svelte";
  import BlacklistPanel from "./components/BlacklistPanel.svelte";
  import HistoryPanel from "./components/HistoryPanel.svelte";
  import ParticipantsPanel from "./components/ParticipantsPanel.svelte";
  import AppSettings from "./components/AppSettings.svelte";
  import SettingsColumn from "./components/SettingsColumn.svelte";
  import Setup from "./components/Setup.svelte";
  import Stage from "./components/Stage.svelte";
  import Sidebar, { type Page } from "./components/Sidebar.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import UpdateNotice from "./components/UpdateNotice.svelte";
  import {
    appInfo,
    onLanguageChanged,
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
  let page = $state<Page>("giveaway");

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

</script>

{#if loaded && !channel}
  <main class="first-run">
    {#each problems as problem (problem)}
      <p class="warning" role="alert">{problem}</p>
    {/each}
    <Setup onDone={setupDone} />
  </main>
{:else if loaded}
  <div class="shell">
    <Sidebar current={page} {channel} {user} onSelect={(p) => (page = p)} />
    <main>
      {#each problems as problem (problem)}
        <p class="warning" role="alert">{problem}</p>
      {/each}
      <UpdateNotice />
      <h2 class="title">{$t(`nav-${page}`)}</h2>
      <!-- Pages stay mounted so the chat connection and the drum keep running. -->
      <div class="giveaway" hidden={page !== "giveaway"}>
        <Stage />
        <ParticipantsPanel />
      </div>
      <div hidden={page !== "chests"}><ChestsPanel /></div>
      <div class="narrow" hidden={page !== "rules"}><SettingsColumn signedIn={user !== null} /></div>
      <div class="narrow" hidden={page !== "blacklist"}><BlacklistPanel /></div>
      <div class="narrow" hidden={page !== "history"}><HistoryPanel /></div>
      <div hidden={page !== "settings"}>
        <AppSettings
          {channel}
          {user}
          languageChoice={chosen}
          onChannel={(c) => (channel = c)}
          onUser={(login) => (user = login)}
          onLanguage={(c) => (chosen = c)}
        />
      </div>
    </main>
  </div>
{/if}

<StatusBar {version} />

<style>
  .shell {
    display: grid;
    grid-template-columns: 14rem minmax(0, 1fr);
    min-height: 0;
  }
  .title {
    margin: 0 0 1rem;
    font-size: 1.35rem;
  }
  .giveaway {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(20rem, 1fr);
    gap: 1.25rem;
    align-items: start;
  }
  .giveaway[hidden],
  [hidden] {
    display: none;
  }
  .narrow {
    max-width: 40rem;
  }
  .first-run {
    width: min(40rem, 100%);
    box-sizing: border-box;
    margin: 0 auto;
    padding-top: 2rem;
  }
  @media (max-width: 1100px) {
    .giveaway {
      grid-template-columns: 1fr;
    }
  }
  @media (max-width: 900px) {
    .shell {
      grid-template-columns: 4rem minmax(0, 1fr);
    }
  }
</style>
