# Bot server

A small [Cloudflare Worker](https://developers.cloudflare.com/workers/) that holds the Twitch
app's **client secret**, so the desktop app never does. The free plan is enough.

| Route | What it does |
|---|---|
| `GET /health` | Answers `{"ok":true}` to check a deployment. |
| `POST /oauth2/token` | Twitch's token endpoint with the secret added. Only `refresh_token` and the device code grant pass; Twitch's answer comes back unchanged. |

Announcements as the `Sorteos_by_BS97` bot come in a later version.

## Develop

```sh
cd server
npm ci
npm run check   # TypeScript
npm test        # Vitest, with a fake Twitch
```

## Deploy (once, by the app owner)

1. `npx wrangler login` and pick the Cloudflare account.
2. Put the app's public Client ID in `wrangler.toml` (`TWITCH_CLIENT_ID`).
3. In the Twitch developer console, press **New Secret** and paste it straight into:
   `npx wrangler secret put TWITCH_CLIENT_SECRET`
   Never paste it anywhere else, and never commit it.
4. `npx wrangler deploy` prints the Worker's URL; the desktop app is configured with it.

To rotate the secret, repeat step 3: the old secret stops working at once.
