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

Run this once per clone, from the root of the repository:

```sh
cargo setup
```

It turns on the Git hooks and installs what they need. They check the format on each commit, and lint,
test and audit what changed on each push. On Windows they run in the shell that comes with Git.

1. Create a branch from the [lane](#lanes-and-the-release-train) of its theme with a short English
   name, such as `fix/keyword-case` or `feature/viewer-list`. From outside, fork the repository and
   start from `main`.
2. Keep the change focused. A pull request adds or changes **at most 500 lines** of code and tests
   (lock files don't count) and builds on its own. Split bigger work into several pull requests,
   each on top of the previous one.
3. Write tests next to the code you change. The engine in `crates/core` has no I/O, so its rules can
   be tested with the fake clock and random source.
4. Let the hooks pass. GitHub checks nothing until the release, so `git push --no-verify` leaves a
   mistake for that day. To check everything by hand: `sh tools/check.sh all`.
5. Say what changes and why, how you tested it, and add a screenshot for anything visible in the
   window.

Pull requests are merged into the lane with *squash*, so the title becomes a commit and a line in the
[changelog](CHANGELOG.md), which streamers read, also inside the app. Write it in plain words and in
the imperative, starting with the area: `Chat: reconnect after Twitch restarts`. The areas `CI`,
`Dependencies`, `Docs`, `Release`, `Server`, `Tests` and `Tools` are for what doesn't change the app,
and stay out of it. Nobody edits the changelog by hand: the release writes it.

## Lanes and the release train

```
feature/… ──squash──► lane/<theme> ──rebase──► main ──Fridays──► release
           (hooks)                                  (tests, installers and changelog)
```

- A **lane** is a branch that gathers the pull requests of one theme, such as `lane/chests`. One is
  enough most of the time; open a second one only for work that must not wait for the first.
- When the lane is complete, open its pull request to `main`. Merge it with **rebase**, not squash, so
  each change keeps its own line in the changelog.
- **Delete the lane after merging it** and start the next one from `main`. The merge writes new
  commits, so a lane that lives on would conflict with its own past.
- The **train** leaves every Friday at noon in Chile with what is in `main`. What isn't there waits for
  the next one. For an urgent fix, open a pull request straight to `main` and start the
  [Release](https://github.com/hpaez/sorteos-by-bs97/actions/workflows/release.yml) workflow by hand.
- That workflow is the only one, and nothing runs on pull requests or merges. After a risky change,
  rehearse it: start it on the lane with *Publish* unchecked. Only `main` signs its installers.
- Dependabot's pull requests go straight to `main` and are first tested by the train. Rehearse on
  their branch before merging one that worries you.
- The train doesn't touch the bot server: `mise run deploy` in `server/` checks and publishes it.
- Unfinished work stays in its lane. If part of it must reach `main` earlier, it goes in **switched
  off**: behind a constant that is `false`, with tests for both positions, removed once it is finished.

```sh
git switch -c lane/chests origin/main && git push -u origin lane/chests
gh pr create --base lane/chests                 # each change
gh pr create --base main --head lane/chests     # the lane is complete
gh pr merge lane/chests --rebase --delete-branch
```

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
