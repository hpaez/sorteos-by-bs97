# Architecture

Sorteos by BS97 follows a clean (hexagonal) architecture: the giveaway rules sit in the
middle and know nothing about Twitch, files, the window or the clock. Everything outside
talks to them through small traits ("ports"), and each outside piece is an "adapter" that
implements a port. Dependencies only point inwards.

```
            app (Tauri window + commands)          server/ (Cloudflare Worker)
                         │
                   sorteo-session                       ← state and what is shown
        ┌────────────────┼─────────────────┐
  sorteo-twitch    sorteo-storage     sorteo-i18n         ← adapters
        └────────────────┼─────────────────┘
                     sorteo-core                          ← domain + use cases + ports
```

## Crates

| Crate | Layer | Owns | Depends on |
| --- | --- | --- | --- |
| `sorteo-core` | Domain and application | Entry rules, tickets, prize modes, the round state machine, rerolls, and the port traits (`RandomSource`, `Clock`, repositories, chat source, announcer) | `serde` only |
| `sorteo-storage` | Adapter | JSON files in `%AppData%\SorteosByBS97`, token in Windows Credential Manager | `sorteo-core` |
| `sorteo-twitch` | Adapter | Device code sign-in, token refresh, EventSub and anonymous IRC chat, Helix calls | `sorteo-core` |
| `sorteo-i18n` | Adapter | Loads `locales/{en,es}/*.ftl` and formats user-facing text | `sorteo-core` |
| `sorteo-session` | Application | The state holder (`AppState`), the chat, demo and sign-in runners, the views the window shows (participants, round, chests) and the problem log | `sorteo-core`, `sorteo-i18n`, `sorteo-storage`, `sorteo-twitch` |
| `sorteo-app` (`app/src-tauri`) | Composition root | Wires adapters into the engine and exposes Tauri commands and events; the window (`app/src`, Svelte) calls them through `src/lib/api.ts` and reads its labels from the same `locales/` files | everything above |
| `sorteo-desktop` (`crates/desktop`) | Composition root | The same app drawn with [GPUI](https://www.gpui.rs) through [GPUI Kit](https://gpui-kit.com). Being built to replace `sorteo-app`; not released yet | `sorteo-core`, `sorteo-i18n`, `sorteo-session`, `sorteo-storage` |
| `server/` | Separate deployable | Keeps the client secret, refreshes tokens, posts bot announcements | Twitch only |

Each crate lives in `crates/<name>` without the prefix (`crates/core` holds `sorteo-core`). The package
names keep it because a crate called `core` would clash with Rust's built-in `core` library.

## Rules

- **The domain never formats text for people.** It returns typed values and error enums
  (`DrawError::NoEligibleEntrants`, not `"No hay participantes"`). The UI and the bot turn them
  into English or Spanish through `sorteo-i18n`.
- **One owner of state.** Only the app's state holder mutates the engine. The window sends
  commands and receives events; it never keeps its own copy of the giveaway.
- **Explicit states.** A round is `Open`, `Drawing` or `Revealed`. Every command checks the
  state, so an action that makes no sense right now is rejected instead of corrupting data.
- **Time and randomness are injected.** The engine reads `Clock` and `RandomSource`, which
  keeps every rule testable with fixed values.
- **Errors are values.** Library crates return `Result` with `thiserror` enums; no
  `unwrap`/`expect` outside tests except for documented invariants. The app logs errors and
  shows them in the status bar; it never blocks on a modal dialog.
- **Small units.** Functions do one thing and are named for it; modules stay under ~400 lines.
- **Tests sit next to the code** (`#[cfg(test)]`), plus integration tests per crate for each
  use case. Every bug fix starts with a failing test.

## Languages

- Code, comments, commits, pull requests and docs: English.
- User-facing text: English and Spanish, as [Project Fluent](https://projectfluent.org)
  `.ftl` files under `locales/`. The window and the bot share the same files. The language
  follows Windows unless the streamer picks one in settings.

## Pull requests

At most 500 added or changed lines of code and tests each (lock files and generated files
excluded). Each one builds, passes `cargo fmt`, `cargo clippy -D warnings` and `cargo test`
on Windows, and leaves `main` releasable.
