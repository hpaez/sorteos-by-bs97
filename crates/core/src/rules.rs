//! Entry rules: who may take part in the current round, and why not.
//!
//! These are pure functions over a [`ChatUser`] and an [`EntryContext`]. They never format
//! text for people: the reason someone is left out is an [`Ineligible`] value that the UI
//! translates.

use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;

use crate::models::{ChatUser, Millis};
use crate::settings::{EntryMode, Settings};

/// How long someone from Twitch's viewer list counts as present after the last refresh.
pub const VIEWER_FRESH_MS: Millis = 3 * 60_000;
/// Longest Twitch user name.
pub const MAX_LOGIN_LEN: usize = 25;

/// Why someone is not taking part right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ineligible {
    Blacklisted,
    Banned,
    Streamer,
    Moderator,
    PreviousWinner,
    NotSubscriber,
    NoKeyword,
    Inactive,
    NoMessages,
    LeftChat,
    ChattedAfterClose,
}

/// Everything the rules need besides the user.
#[derive(Debug, Clone, Copy)]
pub struct EntryContext<'a> {
    pub settings: &'a Settings,
    pub blacklist: &'a HashSet<String>,
    pub previous_winners: &'a HashSet<String>,
    /// Whether entries are open.
    pub open: bool,
    /// Moment activity is measured against: now while open, the closing time once closed.
    pub reference: Millis,
}

/// Checks whether `user` takes part. `Ok(())` means they are in.
///
/// # Errors
///
/// Returns the first rule that leaves the user out, in the order the streamer sees them.
pub fn check(user: &ChatUser, ctx: &EntryContext<'_>) -> Result<(), Ineligible> {
    let s = ctx.settings;
    if ctx.blacklist.contains(&user.login) {
        return Err(Ineligible::Blacklisted);
    }
    if user.banned {
        return Err(Ineligible::Banned);
    }
    if s.no_owner && user.owner {
        return Err(Ineligible::Streamer);
    }
    if s.no_mods && user.moderator {
        return Err(Ineligible::Moderator);
    }
    if s.exclude_prev && ctx.previous_winners.contains(&user.login) {
        return Err(Ineligible::PreviousWinner);
    }
    if s.subs_only && !user.sub && !user.manual {
        return Err(Ineligible::NotSubscriber);
    }
    if user.manual {
        return Ok(());
    }
    if s.entry == EntryMode::Keyword {
        return if user.keyword_at > 0 {
            Ok(())
        } else {
            Err(Ineligible::NoKeyword)
        };
    }
    check_activity(user, ctx)
}

fn check_activity(user: &ChatUser, ctx: &EntryContext<'_>) -> Result<(), Ineligible> {
    let window_ms = Millis::from(ctx.settings.window_min) * 60_000;
    let chatted =
        user.active_at > 0 && (window_ms == 0 || user.active_at >= ctx.reference - window_ms);
    let watching = ctx.settings.include_viewers
        && user.viewer_at > 0
        && user.viewer_at >= ctx.reference - VIEWER_FRESH_MS;
    if chatted || watching {
        Ok(())
    } else if user.active_at == 0 && user.msgs > 0 && !ctx.open {
        Err(Ineligible::ChattedAfterClose)
    } else if user.active_at == 0 && user.viewer_at > 0 {
        Err(Ineligible::LeftChat)
    } else if user.active_at == 0 {
        Err(Ineligible::NoMessages)
    } else {
        Err(Ineligible::Inactive)
    }
}

/// Lowercases and strips accents, so "¡SORTEO!", "!Sórteo" and "!sorteo" compare equal.
#[must_use]
pub fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a chat message enters with `keyword`: as its first word, or anywhere when `anywhere` is set.
#[must_use]
pub fn keyword_matches(keyword: &str, text: &str, anywhere: bool) -> bool {
    let k = fold(keyword.trim());
    if k.is_empty() {
        return false;
    }
    let t = fold(text);
    if anywhere {
        t.split_whitespace().any(|w| w == k) || (k.contains(' ') && t.contains(&k))
    } else {
        t.split_whitespace().next() == Some(k.as_str())
            || (k.contains(' ') && t.trim_start().starts_with(&k))
    }
}

/// Twitch user names: 1–25 characters, lowercase letters, digits and `_`.
#[must_use]
pub fn is_valid_login(s: &str) -> bool {
    (1..=MAX_LOGIN_LEN).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Turns `https://twitch.tv/Channel`, `@channel` or `#channel` into `channel`.
#[must_use]
pub fn normalize_channel(input: &str) -> Option<String> {
    let mut v = input.trim().to_lowercase();
    if let Some(i) = v.find("twitch.tv/") {
        v = v[i + "twitch.tv/".len()..].to_owned();
    }
    let v = v.trim_start_matches(['@', '#']);
    let v = v.split(['/', '?', '#']).next().unwrap_or_default();
    is_valid_login(v).then(|| v.to_owned())
}

/// Splits a hand-typed list by spaces, commas or semicolons into valid and invalid names.
#[must_use]
pub fn parse_names(text: &str) -> (Vec<String>, Vec<String>) {
    let mut valid: Vec<String> = Vec::new();
    let mut invalid = Vec::new();
    for raw in text
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|s| !s.is_empty())
    {
        let name = raw.trim_start_matches('@').to_lowercase();
        if !is_valid_login(&name) {
            invalid.push(raw.to_owned());
        } else if !valid.contains(&name) {
            valid.push(name);
        }
    }
    (valid, invalid)
}

/// Well-known chat bots, the blacklist of a fresh install.
pub const DEFAULT_BOTS: [&str; 19] = [
    "nightbot",
    "streamelements",
    "streamlabs",
    "moobot",
    "fossabot",
    "wizebot",
    "sery_bot",
    "soundalerts",
    "kofistreambot",
    "tangiabot",
    "frostytools",
    "streamstickers",
    "pokemoncommunitygame",
    "botrixoficial",
    "commanderroot",
    "blerp",
    "own3d",
    "lumiastream",
    "perkinazobot",
];

/// Bot-like names (`…bot`, `bot_…`), suggested for the blacklist.
#[must_use]
pub fn looks_like_bot(login: &str) -> bool {
    login.starts_with("bot")
        || login.ends_with("bot")
        || login.contains("_bot")
        || login.contains("bot_")
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
