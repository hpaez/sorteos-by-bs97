<script lang="ts">
  import { onMount } from "svelte";

  import Setup from "./components/Setup.svelte";
  import {
    appInfo,
    onLanguageChanged,
    setLanguage,
    signOut,
    signedInUser,
    type Language,
  } from "./lib/api";
  import { language, t } from "./lib/i18n";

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

  async function choose(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value as Language | "system";
    chosen = value;
    await setLanguage(value === "system" ? null : value);
  }
</script>

<header>
  <h1>{$t("ui-title")}</h1>
  <label>
    {$t("ui-language")}
    <select value={chosen} onchange={choose}>
      <option value="system">{$t("ui-language-system")}</option>
      <option value="en">English</option>
      <option value="es">Español</option>
    </select>
  </label>
</header>

<main>
  {#each problems as problem (problem)}
    <p class="warning" role="alert">{problem}</p>
  {/each}
  {#if loaded && !channel}
    <Setup onDone={setupDone} />
  {:else if loaded}
    <p>{$t("ui-reading-channel", { channel })}</p>
    {#if user}
      <p>
        {$t("ui-signed-in-as", { login: user })}
        <button onclick={leave}>{$t("ui-sign-out")}</button>
      </p>
    {/if}
    <p>{$t("ui-coming-soon")}</p>
  {/if}
</main>

<footer>{$t("ui-version", { version })}</footer>
