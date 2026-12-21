<script lang="ts">
  import type { Card } from "../lib/api";
  import { t } from "../lib/i18n";

  interface Props {
    cards: Card[];
    announcement: string;
    busy: boolean;
    onReroll: (login: string) => void;
  }

  let { cards, announcement, busy, onReroll }: Props = $props();
  let copied = $state(false);

  async function copy(): Promise<void> {
    await navigator.clipboard.writeText(announcement);
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }

  const percent = (chance: number): number => Math.round(chance * 1000) / 10;
</script>

<div class="cards">
  {#each cards as card (card.login)}
    <article class={["card", card.reply]}>
      <div class="title">
        <strong style:color={card.color || null}>{card.display}</strong>
        {#if card.count > 1}<span class="count">× {card.count}</span>{/if}
      </div>
      {#if card.namedPrizes.length > 0}
        <p class="prizes">{card.namedPrizes.join(", ")}</p>
      {/if}
      <p class="hint">{$t("winner-chance", { chance: percent(card.chance) })}</p>
      <p class="reply">{card.replyText}</p>
      {#if card.chat.length > 0}
        <ul class="chat">
          {#each card.chat as line, i (i)}<li>{line}</li>{/each}
        </ul>
      {/if}
      <button onclick={() => onReroll(card.login)} disabled={busy} class={{ urgent: card.reply === "noResponse" }}>
        {$t("winner-reroll")}
      </button>
    </article>
  {/each}
</div>

{#if announcement}
  <div class="copy">
    <code>{announcement}</code>
    <button onclick={copy}>{$t(copied ? "winner-copied" : "winner-copy")}</button>
  </div>
{/if}

<style>
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: 0.75rem;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    padding: 0.9rem;
    border-radius: 10px;
    border: 2px solid var(--border);
    background: var(--surface-2);
    animation: pop 300ms ease-out;
  }
  .card.waiting {
    border-color: var(--wait);
  }
  .card.responded {
    border-color: var(--ok);
  }
  .card.late,
  .card.noResponse {
    border-color: var(--bad);
  }
  .title {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
    font-size: 1.35rem;
  }
  .count {
    font-size: 1rem;
    color: var(--accent-text);
  }
  p {
    margin: 0;
  }
  .prizes {
    color: var(--accent-text);
  }
  .reply {
    font-weight: 600;
  }
  .chat {
    margin: 0;
    padding: 0.4rem 0.6rem;
    list-style: none;
    border-radius: 6px;
    background: var(--sunken);
    font-size: 0.85rem;
  }
  .card button {
    align-self: flex-start;
    margin-top: auto;
  }
  .urgent {
    border-color: var(--bad);
  }
  .copy {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  code {
    flex: 1;
    padding: 0.4rem 0.6rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-radius: 6px;
    background: var(--sunken);
  }
  .hint {
    font-size: 0.85rem;
    color: var(--muted);
  }
  @keyframes pop {
    from {
      transform: scale(0.9);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .card {
      animation: none;
    }
  }
</style>
