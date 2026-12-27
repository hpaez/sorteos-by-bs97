/**
 * POST /oauth2/token: Twitch's token endpoint with the client secret added.
 *
 * The desktop app can't hold the secret, so it sends its token requests here instead of to
 * id.twitch.tv. Only the two grants the app needs pass through; anything else, such as
 * client_credentials, is refused so nobody can use the secret to mint app tokens.
 *
 * The Client ID is public, so anyone can start a sign-in in the app's name and ask for any
 * permission. Tokens that can do more than the app needs are revoked instead of handed out.
 */
import { readBody } from "./body";
import type { Env, Fetch } from "./env";
import { revoke, validate } from "./twitch";

export const TWITCH_TOKEN_URL = "https://id.twitch.tv/oauth2/token";

const ALLOWED_GRANTS = new Set([
  "refresh_token",
  "urn:ietf:params:oauth:grant-type:device_code",
]);

/** What the app asks for: `STREAMER_SCOPES` in crates/twitch/src/auth.rs. Change both together. */
export const ALLOWED_SCOPES = new Set(["user:read:chat", "moderator:read:chatters", "channel:bot"]);

/** Fields the app may send; everything else is dropped. */
const FORWARDED_FIELDS = ["grant_type", "refresh_token", "device_code", "scopes"];

export async function handleToken(request: Request, env: Env, fetchFn: Fetch): Promise<Response> {
  if (request.method !== "POST") {
    return error(405, "method not allowed");
  }
  if (!env.TWITCH_CLIENT_SECRET) {
    return error(500, "server not configured");
  }
  const bytes = await readBody(request);
  if (!bytes) {
    return error(413, "body too large");
  }
  let form: FormData;
  try {
    form = await new Response(bytes, {
      headers: { "Content-Type": request.headers.get("Content-Type") ?? "" },
    }).formData();
  } catch {
    return error(400, "expected a form body");
  }
  const grant = form.get("grant_type");
  if (typeof grant !== "string" || !ALLOWED_GRANTS.has(grant)) {
    return error(400, "unsupported grant_type");
  }

  const body = new URLSearchParams();
  for (const field of FORWARDED_FIELDS) {
    const value = form.get(field);
    if (typeof value === "string") {
      body.set(field, value);
    }
  }
  body.set("client_id", env.TWITCH_CLIENT_ID);
  body.set("client_secret", env.TWITCH_CLIENT_SECRET);

  let upstream: Response;
  let answer: string;
  try {
    upstream = await fetchFn(TWITCH_TOKEN_URL, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body,
    });
    answer = await upstream.text();
    if (upstream.ok) {
      const refusal = await checkScopes(answer, env, fetchFn);
      if (refusal) {
        return refusal;
      }
    }
  } catch {
    return error(502, "twitch unreachable");
  }
  // Twitch's answer goes back as is, so the app handles it like a direct call.
  return new Response(answer, {
    status: upstream.status,
    headers: { "Content-Type": "application/json", "Cache-Control": "no-store" },
  });
}

/**
 * An error if the token in Twitch's answer can do more than the app needs. Asks Twitch about the
 * token itself, because the answer's own `scope` is documented as the scopes that were requested.
 */
async function checkScopes(answer: string, env: Env, fetchFn: Fetch): Promise<Response | null> {
  const { access_token: token } = JSON.parse(answer) as { access_token?: string };
  const owner = token ? await validate(token, fetchFn) : null;
  if (!token || !owner) {
    return error(502, "token could not be checked");
  }
  if (owner.scopes.every((scope) => ALLOWED_SCOPES.has(scope))) {
    return null;
  }
  // Nobody gets the token, so a failure here changes nothing.
  await revoke(token, env, fetchFn).catch(() => undefined);
  return error(403, "scopes not allowed");
}

/** Same shape as Twitch's error bodies. */
export function error(status: number, message: string): Response {
  return Response.json({ status, message }, { status, headers: { "Cache-Control": "no-store" } });
}
