//! Giveaway settings. Stored as JSON with the same field names as the C# version
//! (`PascalCase`, enums as numbers), so settings saved by version 2.1 load without losses.

use serde::{Deserialize, Serialize};

/// Who can enter the giveaway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub enum EntryMode {
    /// Anyone who chatted within the activity window.
    #[default]
    Active,
    /// Only people who type the keyword while entries are open.
    Keyword,
}

impl From<i64> for EntryMode {
    fn from(v: i64) -> Self {
        if v == 1 { Self::Keyword } else { Self::Active }
    }
}

impl From<EntryMode> for i64 {
    fn from(v: EntryMode) -> Self {
        match v {
            EntryMode::Active => 0,
            EntryMode::Keyword => 1,
        }
    }
}

/// How prizes are handed out. The numbers match saved settings from earlier versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub enum DistMode {
    /// One person takes every prize.
    #[default]
    Single,
    /// Each prize goes to a different person, all with the same odds.
    Normal,
    /// Even split: nobody gets more than one prize above anyone else.
    Even,
    /// Each prize is drawn on its own; the same person can win several.
    Chaotic,
    /// Different winners, with extra tickets for people who chat more.
    Biased,
}

impl From<i64> for DistMode {
    /// An unknown number (corrupt settings or a future version) falls back to Single.
    fn from(v: i64) -> Self {
        match v {
            1 => Self::Normal,
            2 => Self::Even,
            3 => Self::Chaotic,
            4 => Self::Biased,
            _ => Self::Single,
        }
    }
}

impl From<DistMode> for i64 {
    fn from(v: DistMode) -> Self {
        match v {
            DistMode::Single => 0,
            DistMode::Normal => 1,
            DistMode::Even => 2,
            DistMode::Chaotic => 3,
            DistMode::Biased => 4,
        }
    }
}

/// Language of the app and of the bot's chat announcements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

/// Colours of the window. `None` in [`Settings::theme`] follows Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

/// Keyword suggested on first run. The streamer can use any other.
pub const DEFAULT_KEYWORD: &str = "!sorteo";
/// Most prizes in one giveaway.
pub const MAX_PRIZES: u32 = 50;
/// Highest sub luck multiplier.
pub const MAX_LUCK: u32 = 10;

/// Giveaway settings, in `%AppData%\SorteosByBS97\settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the saved format from version 2.1 uses one bool per rule"
)]
pub struct Settings {
    pub channel: String,
    pub entry: EntryMode,
    /// Minutes of activity that count. 0 = the whole stream.
    pub window_min: u32,
    pub keyword: String,
    /// The keyword counts anywhere in the message, not only at the start.
    pub keyword_anywhere: bool,
    pub prizes: u32,
    /// Prize names, one per line (there may be fewer names than prizes).
    pub prize_names: String,
    pub dist: DistMode,
    /// Only read from version 1 settings ("split" + "allow repeats" = Chaotic).
    #[serde(skip_serializing)]
    pub repeat: bool,
    /// Ticket multiplier for subscribers (1 to 10).
    pub luck: u32,
    pub subs_only: bool,
    pub no_mods: bool,
    pub no_owner: bool,
    pub exclude_prev: bool,
    /// Include people on Twitch's viewer list even if they don't chat (requires sign-in).
    pub include_viewers: bool,
    /// Seconds a winner has to reply in chat. 0 = no limit.
    pub respond_sec: u32,
    /// The bot announces the keyword and the winners in chat.
    pub announce: bool,
    /// `None` follows the Windows display language.
    pub language: Option<Language>,
    /// `None` follows Windows' light or dark mode.
    pub theme: Option<Theme>,
    /// The streamer's Streamloots page (`streamloots.com/<name>`). Empty = same as the channel.
    pub streamloots: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            channel: String::new(),
            entry: EntryMode::Active,
            window_min: 10,
            keyword: DEFAULT_KEYWORD.to_owned(),
            keyword_anywhere: false,
            prizes: 1,
            prize_names: String::new(),
            dist: DistMode::Single,
            repeat: false,
            luck: 1,
            subs_only: false,
            no_mods: false,
            no_owner: true,
            exclude_prev: false,
            include_viewers: true,
            respond_sec: 60,
            announce: true,
            language: None,
            theme: None,
            streamloots: String::new(),
        }
    }
}

impl Settings {
    /// Fixes out-of-range values and migrates older settings. Always called after loading.
    pub fn normalize(&mut self) {
        if self.repeat && self.dist == DistMode::Normal {
            self.dist = DistMode::Chaotic;
        }
        self.repeat = false;
        self.prizes = self.prizes.clamp(1, MAX_PRIZES);
        self.luck = self.luck.clamp(1, MAX_LUCK);
        let kw = self.keyword.trim();
        self.keyword = if kw.is_empty() {
            DEFAULT_KEYWORD.to_owned()
        } else {
            kw.to_owned()
        };
    }

    /// Prize names typed by the streamer, without blank lines.
    #[must_use]
    pub fn custom_prize_names(&self) -> Vec<String> {
        self.prize_names
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_settings_saved_by_the_csharp_version() {
        // As JavaScriptSerializer writes them in version 2.1 (with ClientId, no longer used).
        let json = r#"{"Channel":"bassote97","Entry":1,"WindowMin":15,"Keyword":"!yo","Prizes":3,
            "PrizeNames":"Juego\nSub","Dist":2,"Repeat":false,"Luck":2,"SubsOnly":true,"NoMods":true,
            "NoOwner":false,"ExcludePrev":true,"IncludeViewers":false,"RespondSec":120,"ClientId":"abc"}"#;
        let s: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(s.channel, "bassote97");
        assert_eq!(s.entry, EntryMode::Keyword);
        assert_eq!(s.window_min, 15);
        assert_eq!(s.keyword, "!yo");
        assert_eq!(s.dist, DistMode::Even);
        assert_eq!((s.prizes, s.luck, s.respond_sec), (3, 2, 120));
        assert!(s.subs_only && s.no_mods && s.exclude_prev && !s.no_owner && !s.include_viewers);
        assert_eq!(s.custom_prize_names(), vec!["Juego", "Sub"]);
        // Fields the C# version didn't have take their defaults.
        assert!(!s.keyword_anywhere && s.announce && s.language.is_none());
    }

    #[test]
    fn missing_fields_take_defaults() {
        let s: Settings = serde_json::from_str(r#"{"Channel":"x"}"#).unwrap();
        assert_eq!(
            s,
            Settings {
                channel: "x".into(),
                ..Settings::default()
            }
        );
    }

    #[test]
    fn unknown_mode_falls_back_to_single() {
        let s: Settings = serde_json::from_str(r#"{"Dist":99,"Entry":7}"#).unwrap();
        assert_eq!(s.dist, DistMode::Single);
        assert_eq!(s.entry, EntryMode::Active);
    }

    #[test]
    fn migrates_split_with_repeats_to_chaotic() {
        let mut s: Settings = serde_json::from_str(r#"{"Dist":1,"Repeat":true}"#).unwrap();
        s.normalize();
        assert_eq!(s.dist, DistMode::Chaotic);
        assert!(!s.repeat);
    }

    #[test]
    fn normalize_clamps_ranges_and_blank_keyword() {
        let mut s = Settings {
            prizes: 0,
            luck: 99,
            keyword: "   ".into(),
            ..Settings::default()
        };
        s.normalize();
        assert_eq!((s.prizes, s.luck), (1, MAX_LUCK));
        assert_eq!(s.keyword, DEFAULT_KEYWORD);
        let mut s = Settings {
            prizes: 500,
            keyword: "  !gane ".into(),
            ..Settings::default()
        };
        s.normalize();
        assert_eq!(s.prizes, MAX_PRIZES);
        assert_eq!(s.keyword, "!gane");
    }

    #[test]
    fn saves_compatible_names_and_numbers() {
        let s = Settings {
            dist: DistMode::Biased,
            entry: EntryMode::Keyword,
            repeat: true,
            language: Some(Language::Es),
            theme: Some(Theme::Light),
            ..Settings::default()
        };
        let v: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(v["Theme"], "light");
        assert_eq!(v["Dist"], 4);
        assert_eq!(v["Entry"], 1);
        assert_eq!(v["Language"], "es");
        assert!(v.get("Repeat").is_none());
        let back: Settings = serde_json::from_value(v).unwrap();
        assert_eq!(back.dist, DistMode::Biased);
        assert_eq!(back.language, Some(Language::Es));
        assert_eq!(back.theme, Some(Theme::Light));
    }
}
