/**
 * The limit of announcements per channel, in a Durable Object.
 *
 * Cloudflare runs many copies of the Worker at once, so a count kept in memory is not a limit.
 * There is a single object per channel in the world, and its storage outlives restarts.
 */

/** At most this many announcements per channel per window. */
export const LIMIT = 10;
export const WINDOW_MS = 60_000;

const TIMES = "times";

/** Counts the announcements of one channel. Any request to it is an announcement to allow. */
export class AnnouncementLimit implements DurableObject {
  constructor(private readonly state: DurableObjectState) {}

  /** Sliding window: 204 and recorded if the channel is under the limit, 429 if not. */
  async fetch(): Promise<Response> {
    const now = Date.now();
    // No other request gets in between reading and writing: Durable Objects hold them back.
    const saved = (await this.state.storage.get<number[]>(TIMES)) ?? [];
    const times = saved.filter((t) => now - t < WINDOW_MS);
    if (times.length >= LIMIT) {
      return new Response(null, { status: 429 });
    }
    await this.state.storage.put(TIMES, [...times, now]);
    await this.state.storage.setAlarm(now + WINDOW_MS);
    return new Response(null, { status: 204 });
  }

  /** A window after the last announcement there is nothing left to count. */
  async alarm(): Promise<void> {
    await this.state.storage.deleteAll();
  }
}

/** Records an announcement in `channel`, unless it is over the limit. */
export async function allow(channel: string, limits: DurableObjectNamespace): Promise<boolean> {
  const answer = await limits.get(limits.idFromName(channel)).fetch("https://limit/");
  return answer.ok;
}
