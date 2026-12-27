/**
 * POST /announce: posts the app's message in a channel's chat as the Sorteos_by_BS97 bot.
 *
 * Body: `{"broadcaster_id": "...", "message": "..."}`, with the streamer's (or a moderator's)
 * own Twitch token as `Authorization: Bearer`. The server checks that the token was issued to
 * this app and that its owner can moderate the channel, so nobody can make the bot speak in
 * a channel they don't run. A per-channel limit keeps a misbehaving client from spamming.
 */
import { readBody } from "./body";
import type { Env, Fetch } from "./env";
import { allow } from "./limit";
import { canModerate, sendAsBot, validate } from "./twitch";
import { error } from "./token";

/** Twitch's chat message limit. */
export const MAX_MESSAGE_LENGTH = 500;

export async function handleAnnounce(request: Request, env: Env, fetchFn: Fetch): Promise<Response> {
  if (request.method !== "POST") {
    return error(405, "method not allowed");
  }
  const token = request.headers.get("Authorization")?.match(/^Bearer (.+)$/)?.[1];
  if (!token) {
    return error(401, "missing token");
  }
  const bytes = await readBody(request);
  if (!bytes) {
    return error(413, "body too large");
  }
  const body = parse(bytes);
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
  if (!(await allow(broadcasterId, env.ANNOUNCEMENT_LIMIT))) {
    return error(429, "too many announcements");
  }

  const result = await sendAsBot(broadcasterId, message, env, fetchFn);
  if (result.sent) {
    return Response.json({ sent: true });
  }
  return error(result.status, result.reason);
}

function parse(bytes: Uint8Array): { broadcaster_id?: unknown; message?: unknown } | null {
  try {
    return JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    return null;
  }
}
