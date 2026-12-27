/** The few Twitch calls the server makes. Every function takes `fetchFn` so tests stay offline. */
import type { Env, Fetch } from "./env";

export const ID_BASE = "https://id.twitch.tv/oauth2";
export const HELIX_BASE = "https://api.twitch.tv/helix";

/** Who a user token belongs to, and for which app. */
export interface TokenOwner {
  userId: string;
  clientId: string;
  scopes: string[];
}

/** `GET /oauth2/validate`; `null` when Twitch doesn't accept the token. */
export async function validate(token: string, fetchFn: Fetch): Promise<TokenOwner | null> {
  const res = await fetchFn(`${ID_BASE}/validate`, { headers: { Authorization: `OAuth ${token}` } });
  if (!res.ok) {
    return null;
  }
  const body = (await res.json()) as { user_id?: string; client_id?: string; scopes?: string[] | null };
  if (!body.user_id || !body.client_id) {
    return null;
  }
  return { userId: body.user_id, clientId: body.client_id, scopes: body.scopes ?? [] };
}

/** `POST /oauth2/revoke`: the token stops working. */
export async function revoke(token: string, env: Env, fetchFn: Fetch): Promise<void> {
  const body = new URLSearchParams({ client_id: env.TWITCH_CLIENT_ID, token });
  await fetchFn(`${ID_BASE}/revoke`, { method: "POST", body });
}

/**
 * Whether the token's owner is the broadcaster or one of their moderators.
 *
 * Twitch only lists a channel's chatters to those two, and the app already asks for the
 * `moderator:read:chatters` scope, so asking for one chatter answers the question without
 * any extra permission.
 */
export async function canModerate(
  token: string,
  userId: string,
  broadcasterId: string,
  env: Env,
  fetchFn: Fetch,
): Promise<boolean> {
  const query = new URLSearchParams({ broadcaster_id: broadcasterId, moderator_id: userId, first: "1" });
  const res = await fetchFn(`${HELIX_BASE}/chat/chatters?${query}`, {
    headers: { Authorization: `Bearer ${token}`, "Client-Id": env.TWITCH_CLIENT_ID },
  });
  return res.ok;
}

let cachedAppToken: { token: string; expiresAt: number } | null = null;

/** An app access token (client credentials), reused while it has more than a minute left. */
export async function appToken(env: Env, fetchFn: Fetch, now = Date.now()): Promise<string | null> {
  if (cachedAppToken && cachedAppToken.expiresAt - 60_000 > now) {
    return cachedAppToken.token;
  }
  const body = new URLSearchParams({
    client_id: env.TWITCH_CLIENT_ID,
    client_secret: env.TWITCH_CLIENT_SECRET,
    grant_type: "client_credentials",
  });
  const res = await fetchFn(`${ID_BASE}/token`, { method: "POST", body });
  if (!res.ok) {
    return null;
  }
  const answer = (await res.json()) as { access_token?: string; expires_in?: number };
  if (!answer.access_token) {
    return null;
  }
  cachedAppToken = { token: answer.access_token, expiresAt: now + (answer.expires_in ?? 0) * 1000 };
  return answer.access_token;
}

/** Forgets the cached app token (after Twitch rejects it, and between tests). */
export function forgetAppToken(): void {
  cachedAppToken = null;
}

/** Result of sending a chat message as the bot. */
export type SendResult = { sent: true } | { sent: false; status: number; reason: string };

/** `POST /helix/chat/messages` as the bot, with an app token (Twitch's "Cloud Chatbot"). */
export async function sendAsBot(
  broadcasterId: string,
  message: string,
  env: Env,
  fetchFn: Fetch,
): Promise<SendResult> {
  const token = await appToken(env, fetchFn);
  if (!token) {
    return { sent: false, status: 502, reason: "app token unavailable" };
  }
  const res = await fetchFn(`${HELIX_BASE}/chat/messages`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Client-Id": env.TWITCH_CLIENT_ID,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ broadcaster_id: broadcasterId, sender_id: env.BOT_USER_ID, message }),
  });
  if (res.status === 401) {
    forgetAppToken();
  }
  const answer = (await res.json().catch(() => ({}))) as {
    message?: string;
    data?: { is_sent?: boolean; drop_reason?: { message?: string } | null }[];
  };
  const first = answer.data?.[0];
  if (res.ok && first?.is_sent) {
    return { sent: true };
  }
  const reason = first?.drop_reason?.message ?? answer.message ?? "not sent";
  return { sent: false, status: res.ok ? 422 : res.status, reason };
}
