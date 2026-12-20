# Changelog

## 3.0.0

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
