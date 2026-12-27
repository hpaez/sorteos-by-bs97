import { describe, expect, it } from "vitest";

import type { Env, Fetch } from "../src/env";
import { route } from "../src/index";
import { TWITCH_TOKEN_URL } from "../src/token";
import { fakeLimits } from "./limits";

const env: Env = { TWITCH_CLIENT_ID: "cid", TWITCH_CLIENT_SECRET: "shh", BOT_USER_ID: "99", ANNOUNCEMENT_LIMIT: fakeLimits() };

interface Call {
  url: string;
  body: URLSearchParams;
}

const APP_SCOPES = ["user:read:chat", "moderator:read:chatters", "channel:bot"];

/** A fake Twitch that records what it receives. Its tokens have `scopes`, or aren't valid. */
function twitch(
  status: number,
  answer: unknown,
  scopes: string[] | null = APP_SCOPES,
): { fetchFn: Fetch; calls: Call[] } {
  const calls: Call[] = [];
  const fetchFn: Fetch = async (url, init) => {
    calls.push({ url, body: new URLSearchParams(String(init?.body ?? "")) });
    if (url.endsWith("/validate")) {
      return scopes
        ? Response.json({ user_id: "7", client_id: "cid", scopes })
        : Response.json({}, { status: 401 });
    }
    return Response.json(answer, { status });
  };
  return { fetchFn, calls };
}

function post(fields: Record<string, string>, path = "/oauth2/token"): Request {
  return new Request(`https://bot.example${path}`, {
    method: "POST",
    body: new URLSearchParams(fields),
  });
}

describe("POST /oauth2/token", () => {
  it("adds the client secret to a refresh and returns Twitch's answer", async () => {
    const { fetchFn, calls } = twitch(200, { access_token: "new", refresh_token: "next" });
    const res = await route(
      post({ grant_type: "refresh_token", refresh_token: "old", client_id: "spoofed", extra: "x" }),
      env,
      fetchFn,
    );
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual({ access_token: "new", refresh_token: "next" });
    expect(calls).toHaveLength(2);
    expect(calls[0]?.url).toBe(TWITCH_TOKEN_URL);
    const sent = Object.fromEntries(calls[0]?.body ?? []);
    expect(sent).toEqual({
      grant_type: "refresh_token",
      refresh_token: "old",
      client_id: "cid",
      client_secret: "shh",
    });
  });

  it("passes the device code grant and Twitch's errors through", async () => {
    const { fetchFn, calls } = twitch(400, { status: 400, message: "authorization_pending" });
    const res = await route(
      post({
        grant_type: "urn:ietf:params:oauth:grant-type:device_code",
        device_code: "dev",
        scopes: "user:read:chat",
      }),
      env,
      fetchFn,
    );
    expect(res.status).toBe(400);
    expect(await res.json()).toEqual({ status: 400, message: "authorization_pending" });
    expect(calls[0]?.body.get("device_code")).toBe("dev");
  });

  it("revokes a token with scopes the app doesn't use, whatever the answer says", async () => {
    const answer = { access_token: "wide", refresh_token: "r", scope: APP_SCOPES };
    const { fetchFn, calls } = twitch(200, answer, [...APP_SCOPES, "channel:manage:broadcast"]);
    const grants = [
      { grant_type: "urn:ietf:params:oauth:grant-type:device_code", device_code: "dev" },
      { grant_type: "refresh_token", refresh_token: "old" },
    ];
    for (const grant of grants) {
      const res = await route(post(grant), env, fetchFn);
      expect(res.status).toBe(403);
      expect(await res.text()).not.toContain("wide");
      expect(calls.at(-1)?.url).toBe("https://id.twitch.tv/oauth2/revoke");
      expect(calls.at(-1)?.body.get("token")).toBe("wide");
    }
  });

  it("doesn't hand out a token it can't check", async () => {
    const { fetchFn } = twitch(200, { access_token: "odd", refresh_token: "r" }, null);
    const res = await route(post({ grant_type: "refresh_token", refresh_token: "old" }), env, fetchFn);
    expect(res.status).toBe(502);
    expect(await res.text()).not.toContain("odd");
  });

  it("refuses a huge form", async () => {
    const { fetchFn, calls } = twitch(200, {});
    const res = await route(post({ grant_type: "refresh_token", x: "x".repeat(9000) }), env, fetchFn);
    expect(res.status).toBe(413);
    expect(calls).toHaveLength(0);
  });

  it("refuses other grants without calling Twitch", async () => {
    const { fetchFn, calls } = twitch(200, {});
    const res = await route(post({ grant_type: "client_credentials" }), env, fetchFn);
    expect(res.status).toBe(400);
    expect(calls).toHaveLength(0);
  });

  it("refuses wrong methods, unknown paths and a missing secret", async () => {
    const { fetchFn } = twitch(200, {});
    const get = new Request("https://bot.example/oauth2/token");
    expect((await route(get, env, fetchFn)).status).toBe(405);
    expect((await route(post({}, "/nope"), env, fetchFn)).status).toBe(404);
    const unconfigured = { ...env, TWITCH_CLIENT_SECRET: "" };
    const res = await route(post({ grant_type: "refresh_token" }), unconfigured, fetchFn);
    expect(res.status).toBe(500);
  });

  it("reports Twitch being unreachable", async () => {
    const fetchFn: Fetch = async () => {
      throw new Error("offline");
    };
    const res = await route(post({ grant_type: "refresh_token", refresh_token: "r" }), env, fetchFn);
    expect(res.status).toBe(502);
  });
});

describe("GET /health", () => {
  it("answers ok", async () => {
    const res = await route(new Request("https://bot.example/health"), env, twitch(200, {}).fetchFn);
    expect(await res.json()).toEqual({ ok: true });
  });
});
