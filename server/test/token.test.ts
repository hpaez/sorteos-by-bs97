import { describe, expect, it } from "vitest";

import type { Env, Fetch } from "../src/env";
import { route } from "../src/index";
import { TWITCH_TOKEN_URL } from "../src/token";

const env: Env = { TWITCH_CLIENT_ID: "cid", TWITCH_CLIENT_SECRET: "shh", BOT_USER_ID: "99" };

interface Call {
  url: string;
  body: URLSearchParams;
}

/** A fake Twitch that records what it receives. */
function twitch(status: number, answer: unknown): { fetchFn: Fetch; calls: Call[] } {
  const calls: Call[] = [];
  const fetchFn: Fetch = async (url, init) => {
    calls.push({ url, body: new URLSearchParams(String(init?.body ?? "")) });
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
    expect(calls).toHaveLength(1);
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
