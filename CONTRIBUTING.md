# Contributing to Sorteos by BS97

Thanks for helping. This guide covers how to report problems, set up the project, and what a pull
request needs before it can be merged.

## Reporting a bug or asking for a feature

Open an [issue](https://github.com/hpaez/sorteos-by-bs97/issues) with:

- what you did, what you expected and what happened;
- the app version (bottom right of the window) and your Windows version;
- the error log if there is one: **Settings → Help → Error log** opens `errors.log`.

Never paste a Twitch token, client secret or password in an issue. Security problems go to the
maintainer privately through GitHub, not in a public issue.

## Setting up

Follow [Build from source](README.md#build-from-source) in the README. In short: Rust stable, mise,
then `mise install && mise run install && mise run dev` inside `app/`. You don't need a Twitch
developer app or the client secret: the app uses the project's public Client ID and its bot server,
and **Try a demo** on the Giveaway page runs whole giveaways without a stream.

Only touch `server/` if your change needs it; see [server/README.md](server/README.md).

## Making a change

1. Fork the repository and create a branch from `main` with a short English name, such as
   `fix/keyword-case` or `feature/viewer-list`.
2. Keep the change focused. A pull request adds or changes **at most 500 lines** of code and tests
   (lock files don't count) and builds on its own. Split bigger work into several pull requests,
   each on top of the previous one.
3. Write tests next to the code you change. The engine in `crates/core` has no I/O, so its rules can
   be tested with the fake clock and random source.
4. Run the same checks as CI before you push:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cd app && mise run check       # svelte-check, no warnings allowed
   cd ../server && mise run check && mise run test   # only if you changed server/
   ```

5. Open the pull request against `main`. Say what changes and why, how you tested it, and add a
   screenshot for anything visible in the window. CI must be green before review.

The maintainer merges with *squash*, so the pull request title becomes the commit on `main`. Write it
in the imperative, starting with the area: `Chat: reconnect after Twitch restarts`.

You don't edit [CHANGELOG.md](CHANGELOG.md) for your line: the Changelog workflow commits it to your
branch, under the version that merging will publish, and moves it if the title or the version
changes. Pull before you push again. If CHANGELOG.md conflicts when you bring your branch up to
date, keep `main`'s file and push; the workflow adds your line back. To change the wording of a
release, edit its section by hand.

## Project rules

- **English for development.** Code, identifiers, comments, commits, pull requests and docs are in
  English.
- **No hardcoded UI text.** Every sentence a user sees lives in `locales/en/app.ftl` and
  `locales/es/app.ftl` ([Project Fluent](https://projectfluent.org)), with the same ids in both. A
  test fails if one language misses a message. If you don't speak Spanish, add your best attempt
  and say so in the pull request.
- **Clean architecture.** `sorteo-core` holds the rules and the ports (traits) and knows nothing
  about Twitch, files, the window or the clock. Adapters live in the other crates; `app/src-tauri`
  wires them together. Read [ARCHITECTURE.md](ARCHITECTURE.md) before moving code between layers.
- **Lints are errors.** Clippy runs with `pedantic` and `-D warnings`; `unwrap()` is only allowed in
  tests. `unsafe` code is forbidden. If a lint truly doesn't fit, allow it locally with a `reason`.
- **The domain doesn't format text.** It returns values (enums, numbers); `sorteo-i18n` turns them
  into words.
- **Secrets stay out.** The Twitch client secret lives only in the Cloudflare Worker. Never commit
  tokens, secrets or `.env` files.
- **Tools on LTS.** Node.js and other tools use their current LTS line, pinned in `mise.toml`.

## Translations

To improve a translation, edit the message in `locales/<language>/app.ftl` and keep the `{ $name }`
placeholders as they are. To add a language, copy `locales/en/app.ftl` to a new folder and open an
issue first, since the window and installer need a few changes too.

## License

By contributing you agree that your work is released under the [MIT License](LICENSE.md).
