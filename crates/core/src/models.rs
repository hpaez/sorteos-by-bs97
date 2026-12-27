//! Data the engine works with: chat users, messages, results and history.

use std::collections::{BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::rules;

/// Milliseconds since the Unix epoch (UTC).
pub type Millis = i64;

/// What a person's badges say about them in the channel. It can change at any moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Roles {
    pub sub: bool,
    pub moderator: bool,
    pub vip: bool,
}

/// Someone seen in chat, on Twitch's viewer list, or added by hand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent fact Twitch reports about the user"
)]
pub struct ChatUser {
    /// Lowercase user name (unique).
    pub login: String,
    /// Name as shown, with capitals.
    pub display: String,
    /// Chat name colour, `#rrggbb` or empty.
    pub color: String,
    pub last_seen: Millis,
    /// Last message sent while entries were open.
    pub active_at: Millis,
    /// First message with the keyword in the current round.
    pub keyword_at: Millis,
    /// Last time they appeared on Twitch's viewer list.
    pub viewer_at: Millis,
    pub msgs: u32,
    pub sub: bool,
    pub moderator: bool,
    pub vip: bool,
    /// Roles seen after entries closed. They count once entries open again.
    pub later_roles: Option<Roles>,
    pub owner: bool,
    pub manual: bool,
    pub banned: bool,
    /// Minutes (since the epoch) in which they chatted while entries were open. Drives Biased mode.
    pub minutes: BTreeSet<i64>,
}

impl ChatUser {
    #[must_use]
    pub fn new(login: &str, display: &str) -> Self {
        Self {
            login: login.to_owned(),
            display: if display.is_empty() {
                login.to_owned()
            } else {
                display.to_owned()
            },
            ..Self::default()
        }
    }

    pub fn set_roles(&mut self, roles: Roles) {
        self.sub = roles.sub;
        self.moderator = roles.moderator;
        self.vip = roles.vip;
        self.later_roles = None;
    }
}

/// A chat message, already parsed from Twitch's protocol.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatMessage {
    pub login: String,
    pub display: String,
    pub color: String,
    /// Badge names without version: `subscriber`, `moderator`, `vip`, `broadcaster`, `founder`…
    pub badges: HashSet<String>,
    pub sub_tag: bool,
    pub mod_tag: bool,
    pub text: String,
    /// When it reached this PC. The engine uses this for everything, because it is compared
    /// against the same clock that stamps the draw. Mixing in Twitch's clock caused bug 2.
    pub received_at: Millis,
    /// Twitch's own timestamp (`tmi-sent-ts`). Informational only; 0 if missing.
    pub sent_at: Millis,
}

impl ChatMessage {
    #[must_use]
    pub fn has_badge(&self, badge: &str) -> bool {
        self.badges.contains(badge)
    }

    #[must_use]
    pub fn roles(&self) -> Roles {
        Roles {
            sub: self.has_badge("subscriber") || self.has_badge("founder") || self.sub_tag,
            moderator: self.has_badge("moderator") || self.mod_tag,
            vip: self.has_badge("vip"),
        }
    }
}

/// What a prize is called. Unnamed prizes are numbered and the UI words them ("Prize 3", "Premio 3").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrizeLabel {
    Named(String),
    Numbered(u32),
}

impl Default for PrizeLabel {
    fn default() -> Self {
        Self::Numbered(1)
    }
}

/// One prize given to one person.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawResult {
    pub prize: PrizeLabel,
    pub login: String,
    pub display: String,
    pub color: String,
    /// Odds this person had of winning this prize (0 to 1).
    pub chance: f64,
    /// When the result was revealed (0 = not yet).
    pub at: Millis,
    /// Winner's first message after `at` (0 = no reply yet).
    pub responded_at: Millis,
    /// Winner's latest messages (at most 5).
    pub chat: Vec<String>,
    /// Earlier winners of this prize, replaced by a reroll.
    pub excluded: Vec<String>,
}

/// A prize stored in the history. Same field names as the C# version, which had no `Login`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct HistoryItem {
    pub prize: String,
    pub display: String,
    /// Who won. Empty in rounds saved before it was kept.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub login: String,
}

impl HistoryItem {
    /// The winner's user name. Without one saved, the display name is the best clue: it is the
    /// same but for the capitals, unless it is a localized one ("安娜"), which gives no clue.
    #[must_use]
    pub fn winner(&self) -> Option<String> {
        let login = if self.login.is_empty() {
            self.display.to_lowercase()
        } else {
            self.login.clone()
        };
        rules::is_valid_login(&login).then_some(login)
    }
}

/// A finished giveaway, in `history.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct HistoryEntry {
    pub at: Millis,
    pub channel: String,
    pub items: Vec<HistoryItem>,
}

/// Someone added by hand, in `manual.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ManualUser {
    pub login: String,
    pub display: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_display_falls_back_to_login() {
        assert_eq!(ChatUser::new("ana", "").display, "ana");
        assert_eq!(ChatUser::new("ana", "Ana").display, "Ana");
    }

    #[test]
    fn history_is_compatible_with_the_csharp_version() {
        let json = r#"[{"At":1797656749000,"Channel":"bassote97","Items":[{"Prize":"Juego","Display":"Ana"}]}]"#;
        let h: Vec<HistoryEntry> = serde_json::from_str(json).unwrap();
        assert_eq!(h[0].channel, "bassote97");
        assert_eq!(
            h[0].items[0],
            HistoryItem {
                prize: "Juego".into(),
                display: "Ana".into(),
                login: String::new(),
            }
        );
        assert_eq!(serde_json::to_string(&h).unwrap(), json);
    }

    #[test]
    fn a_winner_is_known_by_login_whatever_their_display_name() {
        let item = |login: &str, display: &str| HistoryItem {
            login: login.into(),
            display: display.into(),
            ..HistoryItem::default()
        };
        assert_eq!(item("ana_cn", "安娜").winner(), Some("ana_cn".into()));
        assert_eq!(item("", "Ana").winner(), Some("ana".into()));
        assert_eq!(item("", "安娜").winner(), None);
    }

    #[test]
    fn manual_users_are_compatible() {
        let m: Vec<ManualUser> =
            serde_json::from_str(r#"[{"Login":"beto","Display":"Beto"}]"#).unwrap();
        assert_eq!(m[0].login, "beto");
    }
}
