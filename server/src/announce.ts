/**
 * POST /announce: posts the app's message in a channel's chat as the Sorteos_by_BS97 bot.
 *
 * Body: `{"broadcaster_id": "...", "message": "..."}`, with the streamer's (or a moderator's)
 * own Twitch token as `Authorization: Bearer`. The server checks that the token was issued to
 * this app and that its owner can moderate the channel, so nobody can make the bot speak in
 * a channel they don't run. A per-channel limit keeps a misbehaving client from spamming.
 */
import type { Env, Fetch } from "./env";
import { canModerate, sendAsBot, validate } from "./twitch";
import { error } from "./token";

/** Twitch's chat message limit. */
export const MAX_MESSAGE_LENGTH = 500;
/** At most this many announcements per channel per window. */
export const LIMIT = 10;
export const WINDOW_MS = 60_000;

/** Recent announcement times per channel. Lives as long as the Worker instance. */
const recent = new Map<string, number[]>();

export function resetLimits(): void {
  recent.clear();
}

export async function handleAnnounce(request: Request, env: Env, fetchFn: Fetch, now = Date.now()): Promise<Response> {
  if (request.method !== "POST") {
    return error(405, "method not allowed");
  }
  const token = request.headers.get("Authorization")?.match(/^Bearer (.+)$/)?.[1];
  if (!token) {
    return error(401, "missing token");
  }
  const body = (await request.json().catch(() => null)) as { broadcaster_id?: unknown; message?: unknown } | null;
  const broadcasterId = body?.broadcaster_id;
  const message = typeof body?.message === "string" ? body.message.trim() : "";
  if (typeof broadcasterId !== "string" || !/^\d+$/.test(broadcasterId) || !message) {
    return error(400, "expected broadcaster_id and message");
  }
  if (message.length > MAX_MESSAGE_LENGTH) {
    return error(400, "message too long");
  }

  const owner = await validate(token, fetchFn);
  if (!owner || owner.clientId !== env.TWITCH_CLIENT_ID) {
    return error(401, "invalid token");
  }
  if (!(await canModerate(token, owner.userId, broadcasterId, env, fetchFn))) {
    return error(403, "not the broadcaster or a moderator");
  }
  if (!allow(broadcasterId, now)) {
    return error(429, "too many announcements");
  }

  const result = await sendAsBot(broadcasterId, message, env, fetchFn);
  if (result.sent) {
    return Response.json({ sent: true });
  }
  return error(result.status, result.reason);
}

/** Sliding window: records and allows the call if the channel is under the limit. */
function allow(channel: string, now: number): boolean {
  const times = (recent.get(channel) ?? []).filter((t) => now - t < WINDOW_MS);
  if (times.length >= LIMIT) {
    recent.set(channel, times);
    return false;
  }
  times.push(now);
  recent.set(channel, times);
  return true;
}
