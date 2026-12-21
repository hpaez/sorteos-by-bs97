<script lang="ts">
  import {
    connectChat,
    openActivation,
    openStreamloots,
    setStreamlootsPage,
    streamlootsPage,
    setChannel,
    setLanguage,
    setTheme,
    showErrorLog,
    signInFinish,
    signInStart,
    signOut,
    type Language,
    type SignInCode,
    type Theme,
  } from "../lib/api";
  import { t } from "../lib/i18n";
  import { themeChoice } from "../lib/theme";

  interface Props {
    channel: string;
    user: string | null;
    /** The language choice; "system" follows Windows. */
    languageChoice: Language | "system";
    onChannel: (channel: string) => void;
    onUser: (login: string | null) => void;
    onLanguage: (choice: Language | "system") => void;
  }
  let { channel, user, languageChoice, onChannel, onUser, onLanguage }: Props = $props();

  let typed = $state("");
  let page = $state("");
  let typedPage = $state("");

  // The page follows the channel until another one is saved.
  $effect(() => {
    if (channel) void streamlootsPage().then((p) => (page = p));
  });
  let code = $state<SignInCode | null>(null);
  let notice = $state("");
  let error = $state("");

  async function attempt(action: () => Promise<string>): Promise<void> {
    try {
      notice = await action();
      error = "";
    } catch (message) {
      error = String(message);
      notice = "";
    }
  }

  async function chooseTheme(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value as Theme | "system";
    const theme = value === "system" ? null : value;
    themeChoice.set(theme);
    await attempt(async () => (await setTheme(theme), ""));
  }

  async function chooseLanguage(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value as Language | "system";
    onLanguage(value);
    await attempt(async () => (await setLanguage(value === "system" ? null : value), ""));
  }

  function changeChannel(event: SubmitEvent): void {
    event.preventDefault();
    void attempt(async () => {
      const saved = await setChannel(typed);
      onChannel(saved);
      typed = "";
      await connectChat();
      return $t("app-settings-channel-saved", { channel: saved });
    });
  }

  function changePage(event: SubmitEvent): void {
    event.preventDefault();
    void attempt(async () => {
      page = await setStreamlootsPage(typedPage);
      typedPage = "";
      return $t("app-settings-streamloots-saved", { page });
    });
  }

  const signIn = (): Promise<void> =>
    attempt(async () => {
      code = await signInStart();
      try {
        onUser(await signInFinish());
      } finally {
        code = null;
      }
      return "";
    });

  const leave = (): Promise<void> =>
    attempt(async () => {
      await signOut();
      onUser(null);
      return "";
    });
</script>

<div class="page">
  <section>
    <h3>{$t("app-settings-appearance")}</h3>
    <label>
      {$t("ui-theme")}
      <select value={$themeChoice ?? "system"} onchange={chooseTheme}>
        <option value="light">{$t("ui-theme-light")}</option>
        <option value="dark">{$t("ui-theme-dark")}</option>
        <option value="system">{$t("ui-theme-system")}</option>
      </select>
    </label>
    <label>
      {$t("ui-language")}
      <select value={languageChoice} onchange={chooseLanguage}>
        <option value="system">{$t("ui-language-system")}</option>
        <option value="en">English</option>
        <option value="es">Español</option>
      </select>
    </label>
  </section>

  <section>
    <h3>{$t("app-settings-channel")}</h3>
    <p class="hint">{$t("ui-reading-channel", { channel })}</p>
    <form onsubmit={changeChannel}>
      <input bind:value={typed} placeholder={channel} aria-label={$t("app-settings-channel")} required />
      <button type="submit">{$t("setup-save")}</button>
    </form>
  </section>

  <section>
    <h3>{$t("app-settings-account")}</h3>
    {#if user}
      <p>{$t("ui-signed-in-as", { login: user })}</p>
      <div><button onclick={leave}>{$t("ui-sign-out")}</button></div>
    {:else if code}
      <p>{$t("setup-code-steps")}</p>
      <p class="code">{code.userCode}</p>
      <div class="actions">
        <button class="primary" onclick={() => code && openActivation(code.verificationUri)}>
          {$t("setup-open-twitch")}
        </button>
      </div>
      <p class="hint">{$t("setup-waiting", { minutes: Math.round(code.expiresIn / 60) })}</p>
    {:else}
      <p class="hint">{$t("setup-sign-in-why")}</p>
      <div><button class="primary" onclick={signIn}>{$t("setup-sign-in")}</button></div>
    {/if}
  </section>

  <section>
    <h3>{$t("app-settings-streamloots")}</h3>
    <p class="hint">{$t("app-settings-streamloots-help")}</p>
    <form onsubmit={changePage}>
      <input bind:value={typedPage} placeholder={page} aria-label={$t("app-settings-streamloots")} />
      <button type="submit">{$t("setup-save")}</button>
    </form>
    <div>
      <button onclick={() => openStreamloots(`https://www.streamloots.com/${page}`)} disabled={!page}>
        {$t("chests-open-streamloots")}
      </button>
    </div>
  </section>

  <section>
    <h3>{$t("app-settings-help")}</h3>
    <p class="hint">{$t("app-settings-log-help")}</p>
    <div><button onclick={() => attempt(async () => (await showErrorLog(), ""))}>{$t("status-open-log")}</button></div>
  </section>

  {#if notice}<p class="hint">{notice}</p>{/if}
  {#if error}<p class="warning" role="alert">{error}</p>{/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
    gap: 1rem;
    align-items: start;
    max-width: 60rem;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    padding: 1rem;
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
  /* Name above the choice, as in Windows Settings, so long words never squeeze it. */
  label {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  form,
  .actions {
    display: flex;
    gap: 0.5rem;
  }
  form input {
    flex: 1;
    min-width: 0;
  }
  .code {
    font-size: 1.75rem;
    font-weight: 800;
    letter-spacing: 0.15em;
  }
  .hint {
    font-size: 0.85rem;
    color: var(--muted);
  }
</style>
