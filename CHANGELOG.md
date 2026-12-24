# Changelog

Every version of Sorteos by BS97 with the pull requests that went into it, newest first.

Each pull request into `main` adds its own line here: the [Changelog workflow](.github/workflows/changelog.yml)
writes it under the version that merging it will publish (the next patch, such as 3.0.2, or the
version in `Cargo.toml` when that one starts a new line). Pull requests that don't publish a new
installer (docs, the bot server, CI) wait under **Unreleased** and join the next version.

## Unreleased

- Dependencies: Bump typescript from 5.9.3 to 6.0.3 in /server ([#63](https://github.com/hpaez/sorteos-by-bs97/pull/63))

## [3.0.4](https://github.com/hpaez/sorteos-by-bs97/releases/tag/v3.0.4)

- Dependencies: Dependabot updates for the app, the server and the actions ([#60](https://github.com/hpaez/sorteos-by-bs97/pull/60))
- Dependencies: Bump the "app" group with 2 updates across multiple ecosystems ([#62](https://github.com/hpaez/sorteos-by-bs97/pull/62))
- Dependencies: Bump the actions group with 2 updates ([#61](https://github.com/hpaez/sorteos-by-bs97/pull/61))
- Release: use tauri-action v1's name for the updater option ([#64](https://github.com/hpaez/sorteos-by-bs97/pull/64))

## [3.0.3](https://github.com/hpaez/sorteos-by-bs97/releases/tag/v3.0.3)

- App: offer new versions from GitHub and install them in one click ([#59](https://github.com/hpaez/sorteos-by-bs97/pull/59))

## [3.0.2](https://github.com/hpaez/sorteos-by-bs97/releases/tag/v3.0.2)

- Changelog: every merged pull request, written on each pull request into main ([#58](https://github.com/hpaez/sorteos-by-bs97/pull/58))

## [3.0.1](https://github.com/hpaez/sorteos-by-bs97/releases/tag/v3.0.1)

Light, dark or system theme, a side menu, chest giveaways for Streamloots, and an installer published
on every merge.

- Light, dark or system theme, saved in Settings, with the wording Windows uses.
- Side menu with Giveaway, Rules, Blacklist, History and Settings.
- Streamloots chests: one person can win several chests, a checklist of what was gifted, and a claim
  message for the chat.
- README, CONTRIBUTING and the MIT license.
- Every merge to `main` that changes the app publishes the Windows installers.

### Pull requests

- Settings: save a light, dark or system theme ([#48](https://github.com/hpaez/sorteos-by-bs97/pull/48))
- Window: light and dark palettes ([#49](https://github.com/hpaez/sorteos-by-bs97/pull/49))
- Window: side menu with Giveaway, Rules, Blacklist, History and Settings ([#50](https://github.com/hpaez/sorteos-by-bs97/pull/50))
- Core: chest giveaways where one person can win several chests ([#51](https://github.com/hpaez/sorteos-by-bs97/pull/51))
- App: chest draw commands, gifted checklist and claim message ([#52](https://github.com/hpaez/sorteos-by-bs97/pull/52))
- UI: Streamloots chests page and Streamloots page in Settings ([#53](https://github.com/hpaez/sorteos-by-bs97/pull/53))
- Settings: Windows wording for the theme and language choices ([#54](https://github.com/hpaez/sorteos-by-bs97/pull/54))
- Docs: README for users and contributors, CONTRIBUTING and MIT license ([#55](https://github.com/hpaez/sorteos-by-bs97/pull/55))
- Docs: README in the style of the quiltro projects ([#56](https://github.com/hpaez/sorteos-by-bs97/pull/56))
- Release: publish the installers on every merge to main ([#57](https://github.com/hpaez/sorteos-by-bs97/pull/57))

## [3.0.0](https://github.com/hpaez/sorteos-by-bs97/releases/tag/v3.0.0)

A rewrite of Sorteos by BS97 2.1 (C#, WinForms) in Rust with a Tauri window. Your settings,
blacklist, history and hand-added people are picked up from version 2.1 on first start.

### New

- Sign in with Twitch by typing a code on twitch.tv/activate. No developer app of your own, and your
  password never goes through the app. The sign-in is kept in Windows Credential Manager.
- Keyword giveaways with any keyword you choose (`!sorteo` is only a suggestion), anywhere in the message
  or only at the start.
- A small server holds the Twitch secret and renews sign-ins, so the app never holds a secret.
- English and Spanish, following Windows unless you pick one.
- Participant list with search, an "only those taking part" filter, tickets and chances, the reason
  someone is left out, and a menu to block or remove people.
- Animated drum, winner cards with a reply countdown, reroll, and "Copy for chat".
- Demo mode with made-up viewers, to try a whole giveaway without going live.
- Status bar with the latest problem and an error log (`errors.log`) you can send along.
- Windows installer in English and Spanish.

### Fixed (from 2.1)

1. An error during the animation left the Draw button disabled for good; now the draw is cancelled and
   can simply be tried again.
2. Winner replies were compared against Twitch's clock, so a slow or fast PC clock marked them late or on
   time wrongly; everything now uses this PC's clock.
3. "New giveaway" or "Reopen" during the animation mixed two rounds; both wait until the draw ends.
4. "Draw again" dropped the previous winners from the history and from "already won"; they are kept.
5. Drawing with nobody eligible still closed entries; a failed draw now changes nothing.
6. Two token renewals could run at once and sign you out; renewal now happens once, however many ask.

### Known limits

- The Sorteos_by_BS97 bot doesn't announce from the app yet: the server side is ready, but it needs the
  bot's Twitch account id (`BOT_USER_ID`) and the button in the window. Use "Copy for chat" meanwhile.

### Pull requests

- Phase 0: Cargo workspace, architecture doc and Windows CI ([#1](https://github.com/hpaez/sorteos-by-bs97/pull/1))
- Phase 1: settings and models compatible with the C# version ([#2](https://github.com/hpaez/sorteos-by-bs97/pull/2))
- Phase 1: cryptographic random port and ticket picking ([#3](https://github.com/hpaez/sorteos-by-bs97/pull/3))
- Phase 1: clock port and entry rules with a free-text keyword ([#4](https://github.com/hpaez/sorteos-by-bs97/pull/4))
- Phase 1: tickets, Biased activity and exact win odds ([#5](https://github.com/hpaez/sorteos-by-bs97/pull/5))
- Phase 1: the five prize distribution modes ([#6](https://github.com/hpaez/sorteos-by-bs97/pull/6))
- Phase 1: giveaway aggregate, chat intake and entry gates ([#7](https://github.com/hpaez/sorteos-by-bs97/pull/7))
- Phase 1: drawing commands of the round state machine (fixes bugs 1-5) ([#8](https://github.com/hpaez/sorteos-by-bs97/pull/8))
- Phase 1: winners read model and reply countdown ([#9](https://github.com/hpaez/sorteos-by-bs97/pull/9))
- Phase 1: reroll a single winner ([#10](https://github.com/hpaez/sorteos-by-bs97/pull/10))
- Add JSON storage compatible with the C# version's files ([#11](https://github.com/hpaez/sorteos-by-bs97/pull/11))
- Phase 2: Twitch sign-in in Windows Credential Manager ([#12](https://github.com/hpaez/sorteos-by-bs97/pull/12))
- Phase 2: English and Spanish messages with Project Fluent ([#13](https://github.com/hpaez/sorteos-by-bs97/pull/13))
- Add sorteo-twitch with the IRC chat parser and reconnect backoff ([#14](https://github.com/hpaez/sorteos-by-bs97/pull/14))
- Phase 3: live anonymous chat connection with reconnection ([#15](https://github.com/hpaez/sorteos-by-bs97/pull/15))
- Phase 3: sign in with Twitch's device code flow ([#16](https://github.com/hpaez/sorteos-by-bs97/pull/16))
- Phase 3: single-flight token renewal (fixes bug 6) ([#17](https://github.com/hpaez/sorteos-by-bs97/pull/17))
- Phase 3: Helix client with the viewer list ([#18](https://github.com/hpaez/sorteos-by-bs97/pull/18))
- Phase 3: EventSub messages and chat subscription ([#19](https://github.com/hpaez/sorteos-by-bs97/pull/19))
- Phase 3: live chat through EventSub ([#20](https://github.com/hpaez/sorteos-by-bs97/pull/20))
- Phase 3: bot server Worker with the token endpoint ([#21](https://github.com/hpaez/sorteos-by-bs97/pull/21))
- Worker: announcements as the bot ([#22](https://github.com/hpaez/sorteos-by-bs97/pull/22))
- App: token requests and announcements through the bot server ([#23](https://github.com/hpaez/sorteos-by-bs97/pull/23))
- Drop the sorteo- prefix from crate folders ([#24](https://github.com/hpaez/sorteos-by-bs97/pull/24))
- Remove the leftover crates/sorteo-twitch folder ([#25](https://github.com/hpaez/sorteos-by-bs97/pull/25))
- Set the Twitch app's public Client ID for the bot server ([#26](https://github.com/hpaez/sorteos-by-bs97/pull/26))
- Server: mise with Node.js 26 LTS and allow Wrangler install scripts ([#27](https://github.com/hpaez/sorteos-by-bs97/pull/27))
- Add the Tauri app skeleton: state, commands and events ([#28](https://github.com/hpaez/sorteos-by-bs97/pull/28))
- Window: language selector with shared Fluent labels ([#29](https://github.com/hpaez/sorteos-by-bs97/pull/29))
- Re-land #30: Twitch sign-in and channel commands, and the footer fix ([#32](https://github.com/hpaez/sorteos-by-bs97/pull/32))
- Re-land #31: first-run assistant in the window ([#33](https://github.com/hpaez/sorteos-by-bs97/pull/33))
- Window: settings column (who takes part, prizes, rules) ([#34](https://github.com/hpaez/sorteos-by-bs97/pull/34))
- Window: blacklist and history ([#35](https://github.com/hpaez/sorteos-by-bs97/pull/35))
- App: keep the giveaway engine in memory and list participants ([#36](https://github.com/hpaez/sorteos-by-bs97/pull/36))
- App: read the channel's chat into the engine ([#37](https://github.com/hpaez/sorteos-by-bs97/pull/37))
- Window: participants panel with live chat status ([#38](https://github.com/hpaez/sorteos-by-bs97/pull/38))
- Window: giveaway stage with an animated drum ([#40](https://github.com/hpaez/sorteos-by-bs97/pull/40))
- Window: winner cards with countdown, reroll and copy for chat ([#41](https://github.com/hpaez/sorteos-by-bs97/pull/41))
- App: demo mode and a one-column layout for narrow windows ([#42](https://github.com/hpaez/sorteos-by-bs97/pull/42))
- App: log every problem shown to errors.log ([#43](https://github.com/hpaez/sorteos-by-bs97/pull/43))
- Window: status bar with the latest problem and the error log ([#44](https://github.com/hpaez/sorteos-by-bs97/pull/44))
- Installer: product details and English/Spanish MSI ([#45](https://github.com/hpaez/sorteos-by-bs97/pull/45))
- CI: release workflow that builds the installers on a version tag ([#46](https://github.com/hpaez/sorteos-by-bs97/pull/46))
- Release 3.0.0: version and changelog ([#47](https://github.com/hpaez/sorteos-by-bs97/pull/47))

#30 and #31 were merged into a stacked branch and landed on `main` again as #32 and #33; #39 landed
together with #38.
