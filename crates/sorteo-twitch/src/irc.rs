//! Twitch chat over IRC: parsing lines and turning them into domain events.
//!
//! Pure functions only; the connection lives elsewhere. Reference:
//! <https://dev.twitch.tv/docs/chat/irc/> and the `IRCv3` message-tags spec.

use std::collections::{HashMap, HashSet};

use sorteo_core::models::{ChatMessage, Millis};

/// One parsed line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IrcMessage {
    pub tags: HashMap<String, String>,
    /// `nick!user@host`, or the server name.
    pub prefix: String,
    pub command: String,
    pub params: Vec<String>,
    /// The final `:`-prefixed parameter (the chat text for `PRIVMSG`).
    pub trailing: String,
}

impl IrcMessage {
    fn tag(&self, key: &str) -> &str {
        self.tags.get(key).map_or("", String::as_str)
    }

    /// The nick in the prefix (`ana` in `ana!ana@ana.tmi.twitch.tv`).
    #[must_use]
    pub fn nick(&self) -> &str {
        self.prefix.split('!').next().unwrap_or_default()
    }
}

/// What a line means for the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatEvent {
    /// Someone wrote in chat.
    Message(ChatMessage),
    /// The channel was joined (`ROOMSTATE` arrived).
    Joined,
    /// Permanent ban of this login (timeouts are ignored).
    Banned(String),
    /// The server asks to be answered with `PONG :<token>`.
    Ping(String),
    /// Twitch is restarting this server: reconnect now.
    Reconnect,
}

/// Parses one line (without the trailing `\r\n`).
#[must_use]
pub fn parse(line: &str) -> IrcMessage {
    let mut rest = line;
    let mut msg = IrcMessage::default();
    if let Some(tagged) = rest.strip_prefix('@') {
        let (tags, after) = tagged.split_once(' ').unwrap_or((tagged, ""));
        msg.tags = tags
            .split(';')
            .filter(|kv| !kv.is_empty())
            .map(|kv| match kv.split_once('=') {
                Some((k, v)) => (k.to_owned(), unescape(v)),
                None => (kv.to_owned(), String::new()),
            })
            .collect();
        rest = after;
    }
    if let Some(prefixed) = rest.strip_prefix(':') {
        let (prefix, after) = prefixed.split_once(' ').unwrap_or((prefixed, ""));
        prefix.clone_into(&mut msg.prefix);
        rest = after;
    }
    if let Some((head, trailing)) = rest.split_once(" :") {
        trailing.clone_into(&mut msg.trailing);
        rest = head;
    }
    let mut words = rest.split(' ').filter(|w| !w.is_empty());
    words
        .next()
        .unwrap_or_default()
        .clone_into(&mut msg.command);
    msg.params = words.map(str::to_owned).collect();
    msg
}

/// Reads a line as an event; `received_at` is this PC's clock when it arrived.
/// Lines the app doesn't need give `None`.
#[must_use]
pub fn interpret(line: &str, received_at: Millis) -> Option<ChatEvent> {
    let m = parse(line);
    match m.command.as_str() {
        "PRIVMSG" => Some(ChatEvent::Message(to_chat(&m, received_at))),
        "ROOMSTATE" => Some(ChatEvent::Joined),
        "PING" => Some(ChatEvent::Ping(if m.trailing.is_empty() {
            "tmi.twitch.tv".to_owned()
        } else {
            m.trailing
        })),
        "RECONNECT" => Some(ChatEvent::Reconnect),
        // No ban-duration means a permanent ban; a timeout carries one.
        "CLEARCHAT" if !m.trailing.is_empty() && !m.tags.contains_key("ban-duration") => {
            Some(ChatEvent::Banned(m.trailing.to_lowercase()))
        }
        _ => None,
    }
}

/// Turns a `PRIVMSG` into a chat message.
#[must_use]
pub fn to_chat(m: &IrcMessage, received_at: Millis) -> ChatMessage {
    let text = m
        .trailing
        .strip_prefix("\u{1}ACTION ")
        .map_or(m.trailing.as_str(), |t| t.trim_end_matches('\u{1}'));
    let badges: HashSet<String> = m
        .tag("badges")
        .split(',')
        .filter(|b| !b.is_empty())
        .map(|b| b.split('/').next().unwrap_or(b).to_owned())
        .collect();
    ChatMessage {
        login: m.nick().to_lowercase(),
        display: m.tag("display-name").trim().to_owned(),
        color: m.tag("color").to_owned(),
        badges,
        sub_tag: m.tag("subscriber") == "1",
        mod_tag: m.tag("mod") == "1",
        text: text.to_owned(),
        received_at,
        sent_at: m.tag("tmi-sent-ts").parse().unwrap_or(0),
    }
}

/// The lines that join `channel` anonymously (read-only, no account needed).
/// `nick_number` picks the `justinfan` nick; any number works.
#[must_use]
pub fn anonymous_login(channel: &str, nick_number: u32) -> [String; 4] {
    [
        "CAP REQ :twitch.tv/tags twitch.tv/commands".to_owned(),
        "PASS SCHMOOPIIE".to_owned(),
        format!("NICK justinfan{nick_number}"),
        format!("JOIN #{channel}"),
    ]
}

/// Undoes `IRCv3` tag escaping (`\s` space, `\:` semicolon, `\\`, `\r`, `\n`).
fn unescape(value: &str) -> String {
    if !value.contains('\\') {
        return value.to_owned();
    }
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some(':') => out.push(';'),
            Some('r') => out.push('\r'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

#[cfg(test)]
#[path = "irc_tests.rs"]
mod tests;
