<script lang="ts">
  import {
    openActivation,
    setChannel,
    signInFinish,
    signInStart,
    type SignInCode,
  } from "../lib/api";
  import { t } from "../lib/i18n";

  interface Props {
    /** Called once a channel is set: by signing in, or typed by hand. */
    onDone: (channel: string, login: string | null) => void;
  }
  const { onDone }: Props = $props();

  type Step = "welcome" | "code" | "channel";
  let step = $state<Step>("welcome");
  let code = $state<SignInCode | null>(null);
  let error = $state("");
  let typed = $state("");
  let busy = $state(false);

  async function signIn(): Promise<void> {
    error = "";
    busy = true;
    try {
      code = await signInStart();
      step = "code";
      const login = await signInFinish();
      onDone(login.toLowerCase(), login);
    } catch (message) {
      error = String(message);
    } finally {
      busy = false;
    }
  }

  async function saveChannel(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    error = "";
    try {
      onDone(await setChannel(typed), null);
    } catch (message) {
      error = String(message);
    }
  }
</script>

<section class="setup">
  {#if step === "welcome"}
    <h2>{$t("setup-welcome")}</h2>
    <p>{$t("setup-intro")}</p>
    <p class="hint">{$t("setup-sign-in-why")}</p>
    <div class="actions">
      <button class="primary" onclick={signIn} disabled={busy}>{$t("setup-sign-in")}</button>
      <button onclick={() => (step = "channel")} disabled={busy}>{$t("setup-skip")}</button>
    </div>
  {:else if step === "code" && code}
    <h2>{$t("setup-code-title")}</h2>
    <p>{$t("setup-code-steps")}</p>
    <p class="code" aria-live="polite">{code.userCode}</p>
    <div class="actions">
      <button class="primary" onclick={() => code && openActivation(code.verificationUri)}>
        {$t("setup-open-twitch")}
      </button>
    </div>
    {#if busy}
      <p class="hint">{$t("setup-waiting", { minutes: Math.round(code.expiresIn / 60) })}</p>
    {:else if error}
      <div class="actions">
        <button onclick={signIn}>{$t("setup-new-code")}</button>
        <button onclick={() => (step = "welcome")}>{$t("setup-back")}</button>
      </div>
    {/if}
  {:else}
    <h2>{$t("setup-channel-title")}</h2>
    <p>{$t("setup-channel-help")}</p>
    <form onsubmit={saveChannel}>
      <input bind:value={typed} placeholder="bs97" aria-label={$t("setup-channel-title")} required />
      <div class="actions">
        <button class="primary" type="submit">{$t("setup-save")}</button>
        <button type="button" onclick={() => (step = "welcome")}>{$t("setup-back")}</button>
      </div>
    </form>
  {/if}

  {#if error}
    <p class="warning" role="alert">{error}</p>
  {/if}
</section>

<style>
  .setup {
    max-width: 34rem;
    margin: 3rem auto;
    padding: 2rem;
    border-radius: 12px;
    background: var(--surface);
  }
  h2 {
    margin-top: 0;
  }
  .hint {
    color: var(--muted);
  }
  .code {
    margin: 1.5rem 0;
    font-size: 2.5rem;
    font-weight: 700;
    letter-spacing: 0.2em;
    text-align: center;
    color: var(--accent-text);
  }
  .actions {
    display: flex;
    gap: 0.75rem;
    margin-top: 1.25rem;
  }
  input {
    width: 100%;
    box-sizing: border-box;
  }
</style>
