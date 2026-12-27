# Bot server

A small [Cloudflare Worker](https://developers.cloudflare.com/workers/) that holds the Twitch
app's **client secret**, so the desktop app never does. The free plan is enough.

| Route | What it does |
|---|---|
| `GET /health` | Answers `{"ok":true}` to check a deployment. |
| `POST /oauth2/token` | Twitch's token endpoint with the secret added. Only `refresh_token` and the device code grant pass, and only for tokens limited to the app's own scopes: any other is revoked and answered with a 403. The rest of Twitch's answers come back unchanged. |
| `POST /announce` | Posts a message in a channel's chat as the `Sorteos_by_BS97` bot (below). |

### Announcements

The app sends `{"broadcaster_id": "...", "message": "..."}` with the streamer's own token as
`Authorization: Bearer`. The server only speaks when:

- Twitch confirms the token was issued to this app (`/oauth2/validate`), and
- its owner is the channel's broadcaster or one of its moderators.

It then sends the message with an app access token, as Twitch's *Cloud Chatbot* model expects.
Each channel gets at most 10 announcements a minute, counted by a
[Durable Object](https://developers.cloudflare.com/durable-objects/) shared by every copy of the
Worker; `wrangler deploy` creates it the first time. The app writes the text in the streamer's
language; the server never changes it.

Both `POST` routes refuse bodies over 8 KB with a 413.

## Develop

The Node.js version is pinned in `mise.toml`. With [mise](https://mise.jdx.dev):

```sh
cd server
mise install       # the pinned Node.js
mise run install   # npm ci
mise run check     # TypeScript
mise run test      # Vitest, with a fake Twitch
mise run deploy    # checks and tests, then wrangler deploy
```

Without mise, use Node.js 26 and the matching `npm` scripts (`npm ci`, `npm run check`, `npm test`).
`package.json` lists the two dependencies allowed to run install scripts (`esbuild` and `workerd`,
both needed by Wrangler) under `allowScripts`, so npm 11 doesn't skip them.

## Deploy (once, by the app owner)

1. `npx wrangler login` and pick the Cloudflare account.
2. Put the app's public Client ID in `wrangler.toml` (`TWITCH_CLIENT_ID`), and the bot's
   user id in `BOT_USER_ID` (see below).
3. In the Twitch developer console, press **New Secret** and paste it straight into:
   `npx wrangler secret put TWITCH_CLIENT_SECRET`
   Never paste it anywhere else, and never commit it.
4. `npx wrangler deploy` prints the Worker's URL; the desktop app is configured with it.

### The bot account

1. Create the Twitch account `Sorteos_by_BS97` (any email; turn on 2FA).
2. Find its numeric user id, for example with the
   [Twitch CLI](https://dev.twitch.tv/docs/cli/): `twitch api get users -q login=sorteos_by_bs97`.
3. Signed in as the bot, authorize the app once with the `user:bot` and `user:write:chat`
   scopes. Streamers then grant `channel:bot` when they sign in to the desktop app; that is what
   lets the bot speak in their channel without being a moderator.

To rotate the secret, repeat step 3: the old secret stops working at once.
