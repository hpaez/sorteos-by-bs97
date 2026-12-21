<script lang="ts" module>
  import type { IconName } from "./Icon.svelte";

  /** The window's pages, in menu order. Each page's icon has the same name. */
  export const PAGES = ["giveaway", "chests", "rules", "blacklist", "history", "settings"] as const satisfies readonly IconName[];
  export type Page = (typeof PAGES)[number];
</script>

<script lang="ts">
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";

  interface Props {
    current: Page;
    channel: string;
    user: string | null;
    onSelect: (page: Page) => void;
  }
  let { current, channel, user, onSelect }: Props = $props();
</script>

<nav aria-label={$t("nav-label")}>
  <h1>{$t("ui-title")}</h1>
  <ul>
    {#each PAGES as page (page)}
      <li>
        <button
          class={{ active: page === current }}
          aria-current={page === current ? "page" : undefined}
          onclick={() => onSelect(page)}
        >
          <Icon name={page} />
          <span>{$t(`nav-${page}`)}</span>
        </button>
      </li>
    {/each}
  </ul>
  <p class="who">
    <span class="channel">#{channel}</span>
    <span>{user ? $t("ui-signed-in-as", { login: user }) : $t("nav-signed-out")}</span>
  </p>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    overflow-y: auto;
    padding: 1.25rem 0.75rem;
    border-right: 1px solid var(--border);
    background: var(--chrome);
  }
  h1 {
    padding: 0 0.5rem;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    width: 100%;
    border: none;
    background: none;
    color: var(--muted);
    text-align: left;
  }
  button:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  button.active {
    background: var(--surface-2);
    color: var(--accent-text);
    font-weight: 600;
    box-shadow: inset 3px 0 0 var(--accent);
  }
  .who {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    margin: auto 0 0;
    padding: 0 0.5rem;
    font-size: 0.8rem;
    color: var(--muted);
  }
  .channel {
    font-weight: 600;
    color: var(--text);
  }
  /* Narrow windows: icons only. */
  @media (max-width: 900px) {
    h1,
    button span,
    .who {
      display: none;
    }
    button {
      justify-content: center;
    }
  }
</style>
