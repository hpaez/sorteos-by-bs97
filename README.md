# Sorteos by BS97

Desktop app for Windows that reads a Twitch chat and runs giveaways among the people taking part.
This is version 3, rewritten in Rust. It is a work in progress and does not replace the 2.1 C# version yet.
The app itself is available in English and Spanish.

## Layout

```
app/                The window: Svelte + TypeScript in src/, the Tauri app crate in src-tauri/
crates/
  core/             Giveaway engine: entry rules, tickets, prize modes, rerolls (no Twitch, no UI)
  i18n/             User-facing text in English and Spanish, from locales/{en,es}/app.ftl (Project Fluent)
  twitch/           Twitch chat (anonymous IRC and EventSub), sign-in, API calls and the bot server client
  storage/          Settings, blacklist and history as JSON in %AppData%\SorteosByBS97, same files as the C# version
server/            Cloudflare Worker that keeps the Twitch client secret (see server/README.md)
.github/workflows/  Build and test on Windows (Rust) and Linux (Worker) for every pull request
```

The window's screens come next, one pull request at a time.

## Build

Requires stable [Rust](https://rustup.rs) (on Windows, with Visual Studio Build Tools and "Desktop development with C++")
and [mise](https://mise.jdx.dev), which installs the pinned Node.js LTS. WebView2 already ships with Windows 10 and 11.

```
cd app
mise install && mise run install
mise run dev       # opens the app with live reload
mise run build     # builds the window; needed once before the cargo commands below
cd ..
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

`mise run installer` (inside `app/`) builds the Windows installers, one in English and one in Spanish,
into `target/release/bundle/msi/`. Windows Installer only accepts numeric versions, so the workspace version
must be a release one (for example `3.0.0`, never `3.0.0-dev`). The installer fetches WebView2 if a PC lacks it, and its
upgrade code is fixed in `tauri.conf.json` so new versions replace old ones instead of installing twice.

To release, set the version in the root `Cargo.toml`, merge, and push a matching tag (`git tag v3.0.0 && git push
origin v3.0.0`). The Release workflow builds both installers and opens a draft GitHub release with them.

## Project rules

- Code, comments, commits, pull requests and docs are written in English.
- Every user-facing string lives in `locales/` in both English and Spanish; the code never hardcodes UI text.
- Each pull request adds or changes at most 500 lines of code and tests, and builds on its own.
- The Twitch client secret never enters this repository: it lives only in the Cloudflare Worker.
- The 2.1 C# version stays outside this repository, as a reference only.

See [ARCHITECTURE.md](ARCHITECTURE.md) for layers, ports and coding rules.
