/**
 * POST /oauth2/token: Twitch's token endpoint with the client secret added.
 *
 * The desktop app can't hold the secret, so it sends its token requests here instead of to
 * id.twitch.tv. Only the two grants the app needs pass through; anything else, such as
 * client_credentials, is refused so nobody can use the secret to mint app tokens.
 */
import type { Env, Fetch } from "./env";

export const TWITCH_TOKEN_URL = "https://id.twitch.tv/oauth2/token";

const ALLOWED_GRANTS = new Set([
  "refresh_token",
  "urn:ietf:params:oauth:grant-type:device_code",
]);

/** Fields the app may send; everything else is dropped. */
const FORWARDED_FIELDS = ["grant_type", "refresh_token", "device_code", "scopes"];

export async function handleToken(request: Request, env: Env, fetchFn: Fetch): Promise<Response> {
  if (request.method !== "POST") {
    return error(405, "method not allowed");
  }
  if (!env.TWITCH_CLIENT_SECRET) {
    return error(500, "server not configured");
  }
  let form: FormData;
  try {
    form = await request.formData();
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
  try {
    upstream = await fetchFn(TWITCH_TOKEN_URL, {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body,
    });
  } catch {
    return error(502, "twitch unreachable");
  }
  // Twitch's answer goes back as is, so the app handles it like a direct call.
  return new Response(upstream.body, {
    status: upstream.status,
    headers: { "Content-Type": "application/json", "Cache-Control": "no-store" },
  });
}

/** Same shape as Twitch's error bodies. */
export function error(status: number, message: string): Response {
  return Response.json({ status, message }, { status, headers: { "Cache-Control": "no-store" } });
}
