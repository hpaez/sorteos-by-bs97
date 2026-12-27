<div align="center">

# 🎁 Sorteos by BS97

**Twitch chat giveaways for Windows, in English and Spanish**

Reads your chat, picks fair winners and keeps track of everything, from one desktop app.

[**Download for Windows**](https://github.com/hpaez/sorteos-by-bs97/releases/latest) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

[![Release](https://github.com/hpaez/sorteos-by-bs97/actions/workflows/release.yml/badge.svg)](https://github.com/hpaez/sorteos-by-bs97/actions/workflows/release.yml)
![Rust](https://img.shields.io/badge/Rust-1.92%2B-DEA584?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

[Features](#-features) •
[Installation](#-installation) •
[Configuration](#%EF%B8%8F-configuration) •
[Usage](#-usage) •
[Development](#-development) •
[Contributing](#-contributing)

</div>

---

## ✨ Features

- 🔐 **Sign in with a code**: type a code on twitch.tv/activate. Your password never goes through the app, and the app never holds a Twitch secret. The sign-in is kept in Windows Credential Manager.
- 💬 **Two ways to enter**: everyone active in chat in the last minutes, or a keyword you choose (`!sorteo` is only a suggestion), at the start of a message or anywhere in it.
- ⚖️ **Fair rules**: subscribers only, sub luck (up to ×10 tickets), leave out mods, the channel owner or last giveaway's winners, a blacklist with common bots, and people added by hand.
- 🏆 **Five prize modes**: one winner takes all, different winners, an even split, winners can repeat, or more chances for those who chat the most.
- 🥁 **The draw**: an animated drum, winner cards with a reply countdown and their chat messages, reroll, and "Copy for chat".
- 📦 **Streamloots chests**: draw any number of chests where one person can win several, then tick off each one as you gift it.
- 🧪 **Demo**: made-up viewers chat so you can run a whole giveaway without going live.
- 🌐 **English and Spanish**: the app follows Windows unless you pick one; light, dark or system theme too.
- 🗂️ **Keeps your 2.1 data**: settings, blacklist, history and hand-added people from the C# version are picked up on first start.

## 📥 Installation

1. Download the installer from the [latest release](https://github.com/hpaez/sorteos-by-bs97/releases/latest): `…_en-US.msi` (English) or `…_es-ES.msi` (Spanish). Both install the same app.
2. Run it. Windows 10 and 11 already include WebView2; if a PC lacks it, the installer fetches it.
3. When a new version is out, the app says so when it opens and installs it in one click, never during a giveaway. Your settings stay. Versions up to 3.0.2 need one last manual download.

| | |
| --- | --- |
| **System** | Windows 10 or 11, 64-bit |
| **Network** | Internet while streaming (Twitch chat and sign-in) |
| **Account** | A Twitch account; signing in is optional but recommended |

## ⚙️ Configuration

On first start a short assistant asks for your **channel** (`name`, `@name` or its address) and offers **Sign in with Twitch**. Without signing in, the app still reads chat anonymously but can't see who is watching.

Everything else lives in the side menu:

| Section | Setting | Description |
| --- | --- | --- |
| **Settings** | App theme | Light, Dark or Use system setting |
| | Language | English, Español or Use system setting |
| | Channel | The chat the app reads; saving it reconnects |
| | Twitch account | Sign in or out |
| | Streamloots | Your Streamloots page (your channel's name unless you type another) |
| | Help | Opens the error log |
| **Giveaway rules** | Entry | Active in chat (with the minutes that count) or keyword |
| | Prizes | How many, their names and the prize mode |
| | Eligibility | Subs only, sub luck, mods, owner, last winners, viewer list |
| | Reply time | Seconds a winner has to answer in chat (0 = no limit) |
| **Blacklist** | | People who never take part; the common bots can be restored |

Files are kept in `%AppData%\SorteosByBS97`:

| File | Contents |
| --- | --- |
| `settings.json` | Channel, rules, language, theme and Streamloots page |
| `blacklist.json` | Blocked names |
| `history.json` | The last finished giveaways |
| `manual.json` | People added by hand |
| `errors.log` | Every problem shown, with its time (`errors.old.log` after 256 KB) |

Delete the folder to start from scratch.

## 🎮 Usage

### 🎁 Giveaway

1. The chat connects on its own. People show up in the list as they chat (or type the keyword); search them, see why someone is left out, block or add people by hand.
2. Press **Close entries**, then **Draw**. The drum spins and the winners appear as cards.
3. Each winner has the reply time to answer in chat, and their messages show on the card. **Reroll** anyone who doesn't answer, and **Copy for chat** to announce the winners.
4. Every finished giveaway is saved under **History**.

### 📦 Streamloots chests

1. Open **Streamloots chests**, choose how many chests and who can win (everyone or subscribers), and press **Draw chests**.
2. Gift each winner from your Streamloots dashboard and tick them off; the bar shows how many are left.
3. If you can't find a winner on Streamloots, they don't have an account yet: **Copy chat message** tells them where to get their chests and to sign up with Twitch.

Streamloots has no public API, so the app can't gift the chests itself.

## 🧱 Tech stack

| | |
| --- | --- |
| **Core** | Rust 2024 edition, clean (hexagonal) architecture, no `unsafe` |
| **Window** | [Tauri](https://tauri.app) 2 · [Svelte](https://svelte.dev) 5 · TypeScript · [Vite](https://vite.dev) |
| **Twitch** | Device code sign-in, EventSub and anonymous IRC chat, Helix |
| **Text** | [Project Fluent](https://projectfluent.org), shared by the window and the bot |
| **Storage** | JSON files compatible with 2.1, Windows Credential Manager |
| **Bot server** | [Cloudflare Worker](https://developers.cloudflare.com/workers/) in TypeScript, holds the Twitch secret |
| **Tests** | `cargo test`, [Vitest](https://vitest.dev) for the server |
| **Tooling** | Clippy (pedantic), rustfmt, svelte-check, [mise](https://mise.jdx.dev) |
| **Delivery** | Git hooks check every push; GitHub Actions publishes the `.msi` installers on demand |

## 🧑‍💻 Development

### Prerequisites

- [Rust](https://rustup.rs) stable (pinned in `rust-toolchain.toml`). On Windows, Visual Studio Build Tools with "Desktop development with C++".
- [mise](https://mise.jdx.dev), which installs the pinned Node.js LTS for `app/` and `server/`.

You don't need a Twitch developer app or its secret: the app uses the project's public Client ID and bot server, and **Try a demo** runs giveaways without a stream.

### Getting started

```bash
git clone https://github.com/hpaez/sorteos-by-bs97.git
cd sorteos-by-bs97/app
mise install
mise run install
mise run dev
```

### Commands

| Where | Command | Description |
| --- | --- | --- |
| root | `cargo setup` | Turn on the checks before each commit and push. Once per clone |
| root | `sh tools/check.sh all` | Run every check by hand |
| `app/` | `mise run dev` | Open the app with live reload |
| `app/` | `mise run build` | Build the window (needed once before the cargo commands) |
| `app/` | `mise run check` | Type-check the Svelte and TypeScript code |
| `app/` | `mise run installer` | Build both `.msi` installers into `target/release/bundle/msi/` |
| root | `cargo test --workspace` | Run every Rust test |
| root | `cargo clippy --workspace --all-targets -- -D warnings` | Lint |
| root | `cargo fmt --all` | Format the Rust code |
| `server/` | `mise run test` · `mise run deploy` | Test or publish the bot server ([guide](server/README.md)) |

### Project structure

```
sorteos-by-bs97/
├── .githooks/           # What runs before each commit and push
├── .github/workflows/   # The release, started by hand
├── app/
│   ├── src/             # The window: Svelte components, typed command calls, theme and i18n
│   └── src-tauri/       # Tauri app crate: wires the adapters and exposes the commands
├── crates/
│   ├── core/            # Giveaway engine: rules, tickets, prize modes, rerolls, chests (no I/O)
│   ├── i18n/            # Turns domain values into English or Spanish text
│   ├── storage/         # JSON files, error log and Windows Credential Manager
│   └── twitch/          # Chat, sign-in, Helix and the bot server client
├── locales/             # app.ftl in en/ and es/, shared by the window and the bot
├── server/              # Cloudflare Worker that keeps the Twitch client secret
├── tools/               # The checks of the hooks and `cargo setup`
├── ARCHITECTURE.md      # Layers, ports and coding rules
└── CHANGELOG.md
```

### Releasing

The **Release** workflow is started by hand from the [**Actions** tab](https://github.com/hpaez/sorteos-by-bs97/actions/workflows/release.yml), to publish or only to rehearse. If the app changed since the last release, it tests it, builds both installers, publishes them and writes the same news in the [changelog](CHANGELOG.md). Changes that only touch docs, the bot server or the tools don't release. See [Lanes and releases](CONTRIBUTING.md#lanes-and-releases).

[Dependabot](.github/dependabot.yml) opens the dependency updates: one pull request a week for the app and one for the bot server, and one a month for the workflows' actions. The app's one leaves in the next release; the bot server still has to be deployed by hand.

The version comes from the root `Cargo.toml`. When that version is already released, the next patch number is used (`3.0.1`, `3.0.2`…). To start a new line, raise it there (numeric only, such as `3.1.0`).

Installed apps only accept updates signed with the project's key. `npm run tauri signer generate` creates one: its public half goes in `plugins.updater.pubkey` in `app/src-tauri/tauri.conf.json`, and the private key and its password are the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep a copy of both somewhere safe: without them, installed apps can't update themselves any more. Each release carries a `latest.json` with one installer per language, and the app downloads the one in the language it is using.

## 🤝 Contributing

Bug reports, translations and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) covers the setup, the checks every pull request must pass and the project rules. In short: development in English, every visible text in both languages, at most 500 lines per pull request, and `cargo setup` before the first commit.

## 🔒 Security

The Twitch client secret lives only in the Cloudflare Worker, never in this repository. Report security problems privately to the maintainer through GitHub instead of opening a public issue.

## 📄 License

[MIT](LICENSE.md) © Hugo Páez. Not affiliated with Twitch or Streamloots.
