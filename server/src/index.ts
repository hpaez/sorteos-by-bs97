/**
 * Sorteos by BS97 bot server.
 *
 * Routes:
 * - GET  /health        → 200, to check a deployment.
 * - POST /oauth2/token  → Twitch's token endpoint with the client secret added.
 * - POST /announce      → a message in a channel's chat as the bot.
 */
import type { Env, Fetch } from "./env";
import { handleAnnounce } from "./announce";
import { error, handleToken } from "./token";

export { AnnouncementLimit } from "./limit";

export async function route(request: Request, env: Env, fetchFn: Fetch): Promise<Response> {
  const { pathname } = new URL(request.url);
  switch (pathname) {
    case "/health":
      return Response.json({ ok: true });
    case "/oauth2/token":
      return handleToken(request, env, fetchFn);
    case "/announce":
      return handleAnnounce(request, env, fetchFn);
    default:
      return error(404, "not found");
  }
}

export default {
  fetch(request: Request, env: Env): Promise<Response> {
    return route(request, env, (input, init) => fetch(input, init));
  },
} satisfies ExportedHandler<Env>;
