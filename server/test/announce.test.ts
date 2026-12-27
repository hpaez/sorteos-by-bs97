import { beforeEach, describe, expect, it, vi } from "vitest";

import { MAX_BODY_BYTES } from "../src/body";
import type { Env, Fetch } from "../src/env";
import { route } from "../src/index";
import { LIMIT, WINDOW_MS } from "../src/limit";
import { forgetAppToken } from "../src/twitch";
import { fakeLimits } from "./limits";

let env: Env;

interface Twitch {
  validate?: { status: number; body: unknown };
  chatters?: number;
  appToken?: { status: number; body: unknown };
  send?: { status: number; body: unknown };
}

const sent = { data: [{ message_id: "m", is_sent: true, drop_reason: null }] };

/** A fake Twitch answering each endpoint the server uses; records the URLs and bodies it got. */
function twitch(answers: Twitch = {}): { fetchFn: Fetch; calls: { url: string; init?: RequestInit }[] } {
  const calls: { url: string; init?: RequestInit }[] = [];
  const fetchFn: Fetch = async (url, init) => {
    calls.push({ url, ...(init ? { init } : {}) });
    if (url.endsWith("/oauth2/validate")) {
      const v = answers.validate ?? { status: 200, body: { user_id: "7", client_id: "cid" } };
      return Response.json(v.body, { status: v.status });
    }
    if (url.includes("/chat/chatters")) {
      return Response.json({ data: [] }, { status: answers.chatters ?? 200 });
    }
    if (url.endsWith("/oauth2/token")) {
      const t = answers.appToken ?? { status: 200, body: { access_token: "app", expires_in: 3600 } };
      return Response.json(t.body, { status: t.status });
    }
    const s = answers.send ?? { status: 200, body: sent };
    return Response.json(s.body, { status: s.status });
  };
  return { fetchFn, calls };
}

function announce(body: unknown, token: string | null = "user-token"): Request {
  return new Request("https://bot.example/announce", {
    method: "POST",
    headers: token ? { Authorization: `Bearer ${token}` } : {},
    body: JSON.stringify(body),
  });
}

const ok = { broadcaster_id: "42", message: "  Giveaway open! Type !raffle  " };

describe("POST /announce", () => {
  beforeEach(() => {
    env = {
      TWITCH_CLIENT_ID: "cid",
      TWITCH_CLIENT_SECRET: "shh",
      BOT_USER_ID: "99",
      ANNOUNCEMENT_LIMIT: fakeLimits(),
    };
    forgetAppToken();
  });

  it("sends the trimmed message as the bot with an app token", async () => {
    const { fetchFn, calls } = twitch();
    const res = await route(announce(ok), env, fetchFn);
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual({ sent: true });

    const chatters = calls.find((c) => c.url.includes("/chat/chatters"));
    expect(chatters?.url).toContain("broadcaster_id=42");
    expect(chatters?.url).toContain("moderator_id=7");
    const message = calls.at(-1);
    expect(message?.url).toBe("https://api.twitch.tv/helix/chat/messages");
    expect(new Headers(message?.init?.headers).get("Authorization")).toBe("Bearer app");
    expect(JSON.parse(String(message?.init?.body))).toEqual({
      broadcaster_id: "42",
      sender_id: "99",
      message: "Giveaway open! Type !raffle",
    });
  });

  it("reuses the app token between announcements", async () => {
    const { fetchFn, calls } = twitch();
    await route(announce(ok), env, fetchFn);
    await route(announce(ok), env, fetchFn);
    expect(calls.filter((c) => c.url.endsWith("/oauth2/token"))).toHaveLength(1);
  });

  it("requires a bearer token", async () => {
    const res = await route(announce(ok, null), env, twitch().fetchFn);
    expect(res.status).toBe(401);
  });

  it.each([
    [{ broadcaster_id: "42" }],
    [{ broadcaster_id: "abc", message: "hi" }],
    [{ broadcaster_id: "42", message: "   " }],
    [{ broadcaster_id: "42", message: "x".repeat(501) }],
  ])("rejects a malformed body %j", async (body) => {
    const res = await route(announce(body), env, twitch().fetchFn);
    expect(res.status).toBe(400);
  });

  it("rejects a token Twitch doesn't accept", async () => {
    const { fetchFn } = twitch({ validate: { status: 401, body: {} } });
    expect((await route(announce(ok), env, fetchFn)).status).toBe(401);
  });

  it("rejects a token issued to another app", async () => {
    const { fetchFn } = twitch({ validate: { status: 200, body: { user_id: "7", client_id: "other" } } });
    expect((await route(announce(ok), env, fetchFn)).status).toBe(401);
  });

  it("refuses callers who don't moderate the channel, without sending anything", async () => {
    const { fetchFn, calls } = twitch({ chatters: 403 });
    expect((await route(announce(ok), env, fetchFn)).status).toBe(403);
    expect(calls.some((c) => c.url.endsWith("/chat/messages"))).toBe(false);
  });

  it("limits announcements per channel", async () => {
    const { fetchFn } = twitch();
    for (let i = 0; i < LIMIT; i += 1) {
      expect((await route(announce(ok), env, fetchFn)).status).toBe(200);
    }
    expect((await route(announce(ok), env, fetchFn)).status).toBe(429);
    const other = await route(announce({ ...ok, broadcaster_id: "43" }), env, fetchFn);
    expect(other.status).toBe(200);
  });

  it("allows announcements again once the window passes", async () => {
    vi.useFakeTimers();
    try {
      const { fetchFn } = twitch();
      for (let i = 0; i <= LIMIT; i += 1) {
        await route(announce(ok), env, fetchFn);
      }
      vi.advanceTimersByTime(WINDOW_MS);
      expect((await route(announce(ok), env, fetchFn)).status).toBe(200);
    } finally {
      vi.useRealTimers();
    }
  });

  it("refuses a huge body without asking Twitch, whatever its size header says", async () => {
    const { fetchFn, calls } = twitch();
    const huge = JSON.stringify({ ...ok, extra: "x".repeat(MAX_BODY_BYTES) });
    const headers = { Authorization: "Bearer any" };
    const honest = new Request("https://bot.example/announce", {
      method: "POST",
      headers: { ...headers, "Content-Length": String(huge.length) },
      body: huge,
    });
    const silent = new Request("https://bot.example/announce", { method: "POST", headers, body: huge });
    expect((await route(honest, env, fetchFn)).status).toBe(413);
    expect((await route(silent, env, fetchFn)).status).toBe(413);
    expect(calls).toHaveLength(0);
  });

  it("reports a message Twitch dropped", async () => {
    const dropped = { data: [{ is_sent: false, drop_reason: { message: "AutoMod held it" } }] };
    const { fetchFn } = twitch({ send: { status: 200, body: dropped } });
    const res = await route(announce(ok), env, fetchFn);
    expect(res.status).toBe(422);
    expect(await res.json()).toEqual({ status: 422, message: "AutoMod held it" });
  });

  it("passes on Twitch's refusal, e.g. when the bot isn't authorized in the channel", async () => {
    const { fetchFn } = twitch({ send: { status: 403, body: { message: "missing channel:bot" } } });
    const res = await route(announce(ok), env, fetchFn);
    expect(res.status).toBe(403);
    expect(await res.json()).toEqual({ status: 403, message: "missing channel:bot" });
  });

  it("forgets the app token after Twitch rejects it", async () => {
    const { fetchFn, calls } = twitch({ send: { status: 401, body: { message: "invalid token" } } });
    await route(announce(ok), env, fetchFn);
    await route(announce(ok), env, fetchFn);
    expect(calls.filter((c) => c.url.endsWith("/oauth2/token"))).toHaveLength(2);
  });

  it("answers 502 when no app token can be had", async () => {
    const { fetchFn } = twitch({ appToken: { status: 400, body: { message: "bad secret" } } });
    expect((await route(announce(ok), env, fetchFn)).status).toBe(502);
  });

  it("only accepts POST", async () => {
    const res = await route(new Request("https://bot.example/announce"), env, twitch().fetchFn);
    expect(res.status).toBe(405);
  });
});
