<script lang="ts">
  import { onMount } from "svelte";

  import { appInfo, onLanguageChanged, setLanguage, type Language } from "./lib/api";
  import { language, t } from "./lib/i18n";

  let version = $state("");
  let chosen = $state<Language | "system">("system");
  let problems = $state<string[]>([]);

  onMount(() => {
    const unlisten = onLanguageChanged((lang) => language.set(lang));
    appInfo().then((info) => {
      version = info.version;
      language.set(info.language);
      chosen = info.languageChosen ? info.language : "system";
      problems = info.loadErrors;
    });
    return () => void unlisten.then((stop) => stop());
  });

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
  <p>{$t("ui-coming-soon")}</p>
</main>

<footer>{$t("ui-version", { version })}</footer>
