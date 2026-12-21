<script lang="ts">
  import { onMount } from "svelte";

  import {
    addManual,
    block,
    clearChat,
    connectChat,
    disconnectChat,
    onChatStatus,
    onParticipantsChanged,
    participants,
    removeManual,
    startDemo,
    type ChatStatus,
    type ParticipantRow,
    type Participants,
  } from "../lib/api";
  import { t } from "../lib/i18n";

  let list = $state<Participants>({ eligible: 0, tickets: 0, seen: 0, rows: [] });
  let status = $state<ChatStatus>("off");
  let search = $state("");
  let onlyEligible = $state(false);
  let typed = $state("");
  let notice = $state("");
  let error = $state("");
  /** The row whose menu is open, and where. */
  let demo = $state(false);
  let menu = $state<{ row: ParticipantRow; x: number; y: number } | null>(null);

  const shown = $derived(
    list.rows.filter(
      (r) =>
        (!onlyEligible || r.leftOut === null) &&
        (search === "" || r.display.toLowerCase().includes(search.trim().toLowerCase())),
    ),
  );
  const reading = $derived(status === "live" || status === "connecting" || status === "reconnecting");

  // Chat can bring many messages a second; reload at most a few times a second.
  let pending = false;
  function refreshSoon(): void {
    if (pending) return;
    pending = true;
    setTimeout(() => {
      pending = false;
      void refresh();
    }, 250);
  }

  const refresh = async (): Promise<void> => {
    list = await participants();
  };

  onMount(() => {
    const stops = [
      onChatStatus((s) => {
        status = s;
        if (s !== "off") demo = false;
      }),
      onParticipantsChanged(refreshSoon),
    ];
    void refresh();
    void connectChat();
    return () => stops.forEach((stop) => void stop.then((f) => f()));
  });

  async function run(change: () => Promise<string>): Promise<void> {
    menu = null;
    try {
      notice = await change();
      error = "";
    } catch (message) {
      error = String(message);
    }
    await refresh();
  }

  function add(event: SubmitEvent): void {
    event.preventDefault();
    void run(async () => {
      const { added, invalid } = await addManual(typed);
      typed = "";
      const parts = [$t("participants-added", { count: added })];
      if (invalid.length > 0) parts.push($t("blacklist-invalid", { names: invalid.join(", ") }));
      return parts.join(" ");
    });
  }

  function openMenu(event: MouseEvent, row: ParticipantRow): void {
    event.preventDefault();
    // Keep the menu inside the window.
    menu = { row, x: Math.min(event.clientX, window.innerWidth - 220), y: event.clientY };
  }

  /** Runs a menu action on the row whose menu is open. */
  function onRow(action: (login: string) => Promise<unknown>): void {
    const login = menu?.row.login;
    if (login === undefined) return;
    void run(async () => {
      await action(login);
      return "";
    });
  }

  const percent = (chance: number): number => Math.round(chance * 1000) / 10;
</script>

<svelte:window onclick={() => (menu = null)} onkeydown={(e) => e.key === "Escape" && (menu = null)} />

<section>
  <div class="head">
    <h3>{$t("participants-title")}</h3>
    {#if demo}
      <span class="status demo">{$t("demo-running")}</span>
    {:else}
      <span class="status {status}">{$t(`chat-status-${status}`)}</span>
    {/if}
    {#if reading}
      <button onclick={() => disconnectChat()}>{$t("chat-disconnect")}</button>
    {:else}
      <button onclick={() => connectChat()}>{$t("chat-connect")}</button>
      {#if !demo}
        <button onclick={() => startDemo().then(() => (demo = true))}>{$t("demo-start")}</button>
      {/if}
    {/if}
  </div>
  <p class="hint">{$t("participants-counters", { eligible: list.eligible, seen: list.seen, tickets: list.tickets })}</p>
  <div class="filters">
    <input type="search" bind:value={search} placeholder={$t("participants-search")} aria-label={$t("participants-search")} />
    <label><input type="checkbox" bind:checked={onlyEligible} />{$t("participants-only-eligible")}</label>
  </div>
  <ul class="list">
    {#each shown as row (row.login)}
      <li class={{ out: row.leftOut !== null }} oncontextmenu={(e) => openMenu(e, row)}>
        <span class="name" style:color={row.color || null}>{row.display}</span>
        <span class="badges">
          {#if row.owner}👑{/if}{#if row.moderator}🗡️{/if}{#if row.vip}💎{/if}{#if row.sub}⭐{/if}
          {#if row.manual}<em>{$t("participants-manual")}</em>{/if}
        </span>
        <span class="odds">
          {row.leftOut ?? $t("participants-tickets", { tickets: row.tickets, chance: percent(row.chance) })}
        </span>
        <button class="more" aria-label="…" onclick={(e) => { e.stopPropagation(); openMenu(e, row); }}>⋯</button>
      </li>
    {:else}
      <li class="hint">{$t("participants-empty")}</li>
    {/each}
  </ul>
  <form onsubmit={add}>
    <input bind:value={typed} placeholder={$t("participants-add-placeholder")} aria-label={$t("participants-add-placeholder")} />
    <button type="submit" disabled={typed.trim() === ""}>{$t("participants-add")}</button>
    <button type="button" onclick={() => run(async () => (await clearChat(), ""))}>{$t("participants-clear-chat")}</button>
  </form>
  {#if notice}<p class="hint">{notice}</p>{/if}
  {#if error}<p class="warning" role="alert">{error}</p>{/if}
</section>

{#if menu}
  <div class="menu" role="menu" style:left="{menu.x}px" style:top="{menu.y}px">
    <button role="menuitem" onclick={() => onRow((login) => block(login))}>
      {$t("participants-block")}
    </button>
    {#if menu.row.manual}
      <button role="menuitem" onclick={() => onRow(removeManual)}>
        {$t("participants-remove-manual")}
      </button>
    {/if}
  </div>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding: 1rem;
    border-radius: 10px;
    background: var(--surface);
  }
  .head,
  .filters,
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  h3 {
    margin: 0;
    font-size: 1rem;
  }
  .status {
    margin-left: auto;
    font-size: 0.85rem;
    color: var(--muted);
  }
  .status::before {
    content: "● ";
  }
  .status.live::before {
    color: var(--ok);
  }
  .status.connecting::before,
  .status.reconnecting::before {
    color: var(--wait);
  }
  .status.demo::before {
    color: var(--accent-text);
  }
  .status.channelNotFound::before,
  .status.refused::before {
    color: var(--bad);
  }
  .filters input[type="search"] {
    flex: 1 1 12rem;
    min-width: 0;
  }
  /* The add box gets a whole row; its buttons wrap below it in narrow columns. */
  form input {
    flex: 1 1 100%;
    min-width: 0;
  }
  .list {
    max-height: 20rem;
    margin: 0;
    padding: 0.25rem 0.5rem;
    overflow-y: auto;
    list-style: none;
    border-radius: 6px;
    background: var(--surface-2);
  }
  .list li {
    display: grid;
    grid-template-columns: 1fr auto auto auto;
    align-items: center;
    gap: 0.5rem;
    padding: 0.2rem 0;
  }
  .out {
    opacity: 0.55;
  }
  .name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .badges em,
  .odds,
  .hint {
    font-size: 0.85rem;
    color: var(--muted);
  }
  .hint {
    margin: 0;
  }
  .more {
    padding: 0 0.4rem;
  }
  .menu {
    position: fixed;
    z-index: 10;
    display: flex;
    flex-direction: column;
    padding: 0.25rem;
    border-radius: 6px;
    background: var(--surface-3);
    box-shadow: 0 4px 16px var(--shadow);
  }
  .menu button {
    text-align: left;
    white-space: nowrap;
  }
  form button {
    white-space: nowrap;
  }
</style>
