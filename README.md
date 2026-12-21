# Sorteos by BS97

Desktop app for Windows that reads a Twitch chat and runs giveaways among the people taking part.
It is free, open source ([MIT](LICENSE)) and available in English and Spanish.

Version 3 is a rewrite of the 2.1 C# app in Rust, with a [Tauri](https://tauri.app) window.
Settings, blacklist, history and hand-added people from 2.1 are picked up on first start.

## Features

- **Sign in with Twitch by code.** You type a code on twitch.tv/activate. Your password never goes
  through the app, and the app never holds a Twitch secret. The sign-in is kept in Windows
  Credential Manager.
- **Two ways to enter:** everyone active in chat in the last minutes, or a keyword you choose
  (`!sorteo` is only a suggestion), at the start of a message or anywhere in it.
- **Rules:** subscribers only, sub luck (up to ×10 tickets), leave out mods or the channel owner,
  leave out last giveaway's winners, a blacklist (common bots included), and people added by hand.
- **Five prize modes:** one winner takes all, different winners, an even split, winners can
  repeat, or more chances for those who chat the most.
- **The draw:** an animated drum, winner cards with a reply countdown, reroll, and "Copy for chat".
- **Streamloots chests:** draw any number of chests where one person can win several, then tick
  off each one as you gift it. Streamloots has no public API, so the gifting itself is done on
  Streamloots; the app gives you the list and the chat message for winners.
- **Try a demo** with made-up viewers, to run a whole giveaway without going live.
- Side menu, light, dark or system theme, English or Spanish, a status bar, and an error log you
  can send along when something fails.

## Install

1. Download the installer from the [latest release](https://github.com/hpaez/sorteos-by-bs97/releases/latest):
   `..._en-US.msi` in English or `..._es-ES.msi` in Spanish. Both install the same app.
2. Run it. Windows 10 and 11 already include WebView2; if a PC lacks it, the installer fetches it.
3. New versions install over the old one; your settings stay.

Requirements: Windows 10 or 11, 64-bit, and an internet connection while streaming.

## Set up

On first start a short assistant asks for:

1. **Your channel**, as `name`, `@name` or the channel's address.
2. **Twitch sign-in** (optional but recommended). Press *Sign in with Twitch*, open the page it
   shows and type the code. Without it the app still reads chat anonymously, but can't see who
   is watching.

Everything can be changed later in **Settings**:

| Setting | What it does |
| --- | --- |
| App theme | Light, dark or "Use system setting". |
| Language | English, Spanish or "Use system setting". |
| Channel | The chat the app reads. Saving it reconnects. |
| Twitch account | Sign in or out. |
| Streamloots | Your Streamloots page (your channel's name unless you type another). |
| Help | Opens the error log. |

Giveaway rules (entry mode, keyword, prizes, luck, exclusions, reply time) are under
**Giveaway rules** in the side menu.

Files are kept in `%AppData%\SorteosByBS97`: `settings.json`, `blacklist.json`, `history.json`,
`manual.json` and `errors.log`. Delete the folder to start from scratch.

## Use

1. **Giveaway**: the chat connects on its own. People appear in the list as they chat (or type the
   keyword). Search them, check why someone is left out, block or add people by hand.
2. Press **Close entries**, then **Draw**. The drum spins and the winners show up as cards.
3. Winners have the reply time you set to answer in chat; their messages show on the card. Use
   **Reroll** for anyone who doesn't answer, and **Copy for chat** to announce the winners.
4. Every finished giveaway is saved under **History**.

For chests, open **Streamloots chests**, choose how many and who can win, and press
**Draw chests**. Gift each winner from your Streamloots dashboard and tick them off. If you can't
find a winner there, they don't have a Streamloots account yet: **Copy chat message** tells them
where to get their chests and to sign up with Twitch.

## Build from source

You need:

- [Rust](https://rustup.rs) stable (the version is pinned in `rust-toolchain.toml`). On Windows,
  install Visual Studio Build Tools with "Desktop development with C++".
- [mise](https://mise.jdx.dev), which installs the pinned Node.js LTS for `app/` and `server/`.

```sh
cd app
mise install          # the pinned Node.js
mise run install      # npm ci
mise run dev          # opens the app with live reload
mise run build        # builds the window; needed once before the cargo commands below
cd ..
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

`mise run installer` (inside `app/`) builds both Windows installers into
`target/release/bundle/msi/`. Windows Installer only accepts numeric versions, so the workspace
version must be a release one (`3.0.0`, never `3.0.0-dev`).

The bot server in `server/` has its own guide: [server/README.md](server/README.md).

## Project layout

```
app/                The window: Svelte + TypeScript in src/, the Tauri app crate in src-tauri/
crates/
  core/             Giveaway engine: entry rules, tickets, prize modes, rerolls, chests (no Twitch, no UI)
  i18n/             User-facing text, from locales/{en,es}/app.ftl (Project Fluent)
  twitch/           Twitch chat (anonymous IRC and EventSub), sign-in, API calls and the bot server client
  storage/          JSON files in %AppData%\SorteosByBS97, error log, Windows Credential Manager
locales/            English and Spanish text, shared by the window and the bot
server/             Cloudflare Worker that keeps the Twitch client secret
.github/workflows/  CI for every pull request, and the release workflow
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for layers, ports and coding rules.

## Releases

Set the version in the root `Cargo.toml`, add it to [CHANGELOG.md](CHANGELOG.md), merge, and push a
matching tag (`git tag v3.1.0 && git push origin v3.1.0`). The Release workflow checks that the tag
matches, builds both installers and opens a draft GitHub release with them.

## Contributing

Bug reports, translations and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md)
first: it covers the setup, the checks every pull request must pass, and the project rules.

## Security

The Twitch client secret lives only in the Cloudflare Worker and never in this repository, an issue
or a chat. If you find a security problem, please don't open a public issue: contact the maintainer
through GitHub first.

## License

[MIT](LICENSE) © Hugo Páez. Not affiliated with Twitch or Streamloots.
