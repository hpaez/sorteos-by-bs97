## Chat announcement ("Copy for chat" and the bot)

# $count: number of different winners; $list: the winners, already joined.
winners-announcement = { $count ->
    [one] 🎉 Giveaway winner: { $list }
   *[other] 🎉 Giveaway winners: { $list }
}
# A winner with several prizes: "Ana × 3".
winner-with-count = { $name } × { $count }

## Why someone is not taking part

ineligible-blacklisted = On the blacklist
ineligible-banned = Banned
ineligible-streamer = Streamer
ineligible-moderator = Moderator
ineligible-previous-winner = Already won before
ineligible-not-subscriber = Not a sub
ineligible-no-keyword = Didn't type { $keyword }
ineligible-inactive = Inactive
ineligible-no-messages = No messages
ineligible-left-chat = No longer in chat
ineligible-chatted-after-close = Chatted after entries closed

## Winner reply status

response-waiting = Must reply: { $minutes }:{ $seconds }
response-waiting-no-limit = Waiting for a reply…
response-responded = Replied in chat ✓
response-late = Replied late
response-no-response = No reply · you can reroll
response-rerolled = (rerolled { $count })

## Bot announcements in chat

announce-keyword-open = 🎟️ Giveaway open! Type { $keyword } in chat to enter.
announce-keyword-closed = ⏹️ Entries are closed. Good luck!

## Errors

error-draw-in-progress = Wait for the current draw to finish.
error-entries-already-open = Entries are already open.
error-entries-not-open = Entries are not open.
error-no-draw-pending = There is no draw in progress.
error-no-eligible-entrants = Nobody can take part yet. Check the rules or wait for chat.
error-not-a-winner = That person is no longer among the winners.
error-no-other-entrants = There are no other eligible people left.
error-not-enough-entrants = { $available ->
    [0] Everyone left has already won.
   *[other] Only { $available } people who haven't won are left, for { $needed } prizes.
}
error-store-unreadable = Couldn't read { $file }; using the defaults.
error-store-corrupt = { $file } was damaged; it was kept as { $file }.corrupt and the defaults are in use.
error-store-unwritable = Couldn't save { $file }. Your previous copy is intact.
error-vault-unavailable = Windows Credential Manager is not available. Sign in again next time.
error-vault-corrupt = The saved Twitch sign-in was damaged. Please sign in again.
error-sign-in-network = Couldn't reach Twitch. Check your connection and try again.
error-sign-in-expired = The code expired before it was approved. Ask for a new one.
error-sign-in-failed = Twitch didn't accept the sign-in. Try again in a moment.
error-announce-signed-out = Sign in with Twitch so the bot can post in chat.
error-announce-not-allowed = The bot can't post in this channel. Sign in as the streamer or a moderator and allow the bot.
error-announce-dropped = Twitch held the bot's message: { $reason }
error-announce-rate-limited = Too many announcements in a row; wait a minute.
error-announce-unavailable = The bot can't be reached right now. The giveaway goes on without announcements.

## Window

ui-title = Sorteos by BS97
ui-language = Language
ui-language-system = Same as Windows
ui-version = Version { $version }
ui-coming-soon = The giveaway screen is on its way.
ui-reading-channel = Reading the chat of { $channel }.
ui-signed-in-as = Signed in as { $login }.
ui-sign-out = Sign out

## First-run assistant

setup-welcome = Welcome to Sorteos by BS97
setup-intro = Let's connect the app to your channel. It only takes a minute.
setup-sign-in-why = Signing in with Twitch lets the app see who is watching and lets the Sorteos_by_BS97 bot announce winners. Your password never goes through the app.
setup-sign-in = Sign in with Twitch
setup-skip = Continue without signing in
setup-code-title = Approve the app on Twitch
setup-code-steps = Open twitch.tv/activate, sign in if asked, and type this code:
setup-open-twitch = Open Twitch
setup-waiting = Waiting for your approval… The code works for { $minutes } minutes.
setup-new-code = Get a new code
setup-back = Back
setup-channel-title = Your channel
setup-channel-help = Type the name of the channel whose chat the app should read. You can sign in later.
setup-save = Save
