## Chat announcement ("Copy for chat" and the bot)

# $count: number of different winners; $list: the winners, already joined.
winners-announcement = { $count ->
    [one] 🎉 Giveaway winner: { $list }
   *[other] 🎉 Giveaway winners: { $list }
}
# A winner with several prizes: "Ana × 3".
winner-with-count = { $name } × { $count }
chests-winners = 🎁 Streamloots chests: { $list }
chests-claim = Winners: open { $url } with your Twitch account to get your chests. No Streamloots account yet? Create one there with Twitch, it takes a minute.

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
prize-numbered = Prize { $number }
draw-shortfall = Only { $awarded } of { $requested } prizes could be given: not enough people take part.
error-no-eligible-entrants = Nobody can take part yet. Check the rules or wait for chat.
error-not-a-winner = That person is no longer among the winners.
error-no-other-entrants = There are no other eligible people left.
error-not-enough-entrants = { $available ->
    [0] Everyone left has already won.
   *[other] Only { $available } people who haven't won are left, for { $needed } prizes.
}
error-no-log = Nothing has gone wrong yet, so there is no error log.
error-chat-not-found = The channel { $channel } doesn't exist on Twitch. Check its name in the settings.
error-chat-refused = Twitch refused to show the chat of { $channel }.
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
ui-language-system = Use system setting
ui-theme = App theme
ui-theme-system = Use system setting
ui-theme-dark = Dark
ui-theme-light = Light
ui-version = Version { $version }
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

## Settings column

settings-who = Who takes part
settings-entry-active = Active in chat
settings-entry-keyword = Keyword
settings-window = Chatted in the last
settings-window-all = Whole stream
settings-minutes = { $count } min
settings-seconds = { $count } s
settings-entry-active-hint = Anyone who chatted within that time takes part.
settings-keyword = Keyword
settings-keyword-anywhere = Count it anywhere in the message
settings-entry-keyword-hint = Only people who type { $keyword } while entries are open take part.
settings-prizes = Prizes
settings-prize-count = Number of prizes
settings-dist-question = How are prizes handed out?
settings-prize-names = Prize names (optional, one per line)
settings-rules = Rules
settings-luck = Sub luck: { $luck }×
settings-subs-only = Subscribers only
settings-no-owner = Leave out the streamer
settings-no-mods = Leave out moderators
settings-exclude-prev = Leave out winners of earlier giveaways
settings-include-viewers = Include people watching without chatting
settings-needs-sign-in = Sign in with Twitch to use this.
settings-announce = The bot announces in chat
settings-reply-time = Time to reply
settings-reply-unlimited = No limit

## Blacklist and history

blacklist-title = Blacklist ({ $count })
blacklist-empty = Nobody is blocked.
blacklist-remove = Remove selected
blacklist-restore-bots = Restore known bots
blacklist-bots-restored = Known bots added to the blacklist.
blacklist-placeholder = name1, name2…
blacklist-block = Block
blacklist-invalid = Not valid Twitch names, left out: { $names }
history-title = History
history-empty = No giveaways yet.

## Prize modes (0 Single, 1 Normal, 2 Even, 3 Chaotic, 4 Biased)

dist-0-title = One winner takes all
dist-0-short = everything to one person
dist-0-hint = One person is drawn and takes every prize. Sub luck counts.
dist-1-title = Normal
dist-1-short = different winners
dist-1-hint = Each prize goes to a different person and nobody wins twice. Everyone has the same odds (except sub luck, if on). With more prizes than people, some prizes are left over.
dist-2-title = Even
dist-2-short = fair split
dist-2-hint = Splits the prizes as evenly as possible: nobody gets more than one prize more than anyone else. With more prizes than people, everyone wins something; who gets the extra ones is random. Sub luck doesn't apply.
dist-3-title = Chaotic
dist-3-short = winners can repeat
dist-3-hint = Each prize is drawn separately among everyone. The same person can win several times, or even every prize. Sub luck counts.
dist-4-title = Biased
dist-4-short = more chances for the most active
dist-4-hint = Each prize goes to a different person, but those who chat more get more tickets: 1 base ticket plus 1 for each different minute they chatted (up to 10). Many messages in the same minute don't add more, so spam gives no edge. Sub luck multiplies those tickets.
chat-connect = Connect to chat
chat-disconnect = Disconnect
chat-status-connecting = Connecting…
chat-status-live = Reading chat
chat-status-reconnecting = Reconnecting…
chat-status-channelNotFound = That channel doesn't exist
chat-status-refused = Twitch refused the connection
chat-status-off = Not reading chat
participants-title = Participants
participants-counters = { $eligible } of { $seen } can take part · { $tickets } tickets
participants-search = Search by name
participants-only-eligible = Only those taking part
participants-empty = Nobody here yet. Connect to chat or add people by hand.
participants-tickets = { $tickets } tickets · { NUMBER($chance, maximumFractionDigits: 1) }%
participants-manual = by hand
participants-block = Block
participants-remove-manual = Remove from the list
participants-clear-chat = Clear chat activity
participants-add-placeholder = Add by hand: name1, name2…
participants-add = Add
participants-added = { $count ->
    [one] 1 person added.
   *[other] { $count } people added.
}
stage-open = Entries are open
stage-closed = Entries are closed
stage-drawing = Drawing…
stage-revealed = And the winners are…
stage-entrants = { $count ->
    [one] 1 person in the drum
   *[other] { $count } people in the drum
}
stage-close = Close entries
stage-reopen = Open entries again
stage-draw = Draw
stage-draw-again = Draw again
stage-new-round = New giveaway
stage-skip = Skip animation
stage-empty = The drum is empty. Wait for chat or add people by hand.
winner-chance = { NUMBER($chance, maximumFractionDigits: 1) }% chance
winner-reroll = Reroll
winner-copy = Copy for chat
winner-copied = Copied ✓
demo-start = Try a demo
demo-running = Demo: made-up viewers are chatting
status-ok = All good
status-dismiss = Hide
status-open-log = Error log
nav-label = Sections
nav-giveaway = Giveaway
nav-rules = Giveaway rules
nav-blacklist = Blacklist
nav-history = History
nav-settings = Settings
nav-signed-out = Not signed in
app-settings-appearance = Appearance and language
app-settings-channel = Channel
app-settings-channel-saved = Now reading the chat of { $channel }.
app-settings-account = Twitch account
app-settings-help = Help
app-settings-log-help = Every problem the app showed is saved with its time. Send this file along when you report one.
nav-chests = Streamloots chests
chests-intro = Draw Streamloots chests among the people taking part. Everyone can win more than one; the giveaway rules and the blacklist still apply.
chests-count = Chests to give
chests-pool = Who can win
chests-pool-everyone = Everyone taking part
chests-pool-subs = Subscribers only
chests-draw = Draw chests
chests-progress = { $given } of { $total } chests gifted
chests-how-to-gift = Streamloots doesn't let apps gift chests, so gift each one from your Streamloots dashboard and tick it here. If a winner can't be found there, they don't have a Streamloots account yet: post the chat message so they create one with Twitch.
chests-count-of = { $count ->
    [one] 1 chest
   *[other] { $count } chests
}
chests-copy-name = Copy name
chests-open-streamloots = Open Streamloots
chests-copy-message = Copy chat message
chests-clear = Clear list
chests-message-preview = See the chat message
app-settings-streamloots = Streamloots
app-settings-streamloots-help = Your Streamloots page, where winners get their chests. It's your channel's name unless you type another. Streamloots has no sign-in for apps yet, so there's nothing to connect.
app-settings-streamloots-saved = Streamloots page: streamloots.com/{ $page }

## Updates

update-available = Version { $version } is available
update-restart-hint = Installing closes the app and opens it again. Your settings stay; the chat read so far starts over.
update-install = Update and restart
update-installing = Downloading…
update-later = Later
error-update-giveaway = A giveaway is in progress or there are chests still to gift. Finish first, or update the next time you open the app.
error-update-download = The new version couldn't be downloaded. Check your connection and try again.
error-update-install = The new version couldn't be installed. Try again, or download it from GitHub.
