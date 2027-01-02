//! Every user-facing sentence, in English and Spanish.
//!
//! The domain returns values ([`Ineligible`], [`Response`], [`CommandError`], …); this crate
//! turns them into words with [Project Fluent](https://projectfluent.org). The `.ftl` files in
//! `locales/` are compiled into the binary, so the app ships as one file. Callers use the typed
//! methods of [`Translator`]; only the GPUI window's fixed labels are asked for by message id.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use sorteo_core::announce::AnnounceError;
use sorteo_core::chests::ChestWinner;
use sorteo_core::credentials::{SignInError, VaultError};
use sorteo_core::giveaway::CommandError;
use sorteo_core::models::PrizeLabel;
use sorteo_core::modes::Shortfall;
use sorteo_core::reroll::RerollError;
use sorteo_core::rules::Ineligible;
use sorteo_core::settings::Language;
use sorteo_core::storage::{Document, StoreError, StoreErrorKind};
use sorteo_core::update::UpdateError;
use sorteo_core::winners::{Response, WinnerGroup};
use unic_langid::{LanguageIdentifier, langid};

/// Room for the list in one chat line: Twitch takes 500 characters, minus the line's own words.
const CHAT_LIST_ROOM: usize = 440;

const EN: &str = include_str!("../../../locales/en/app.ftl");
const ES: &str = include_str!("../../../locales/es/app.ftl");

/// The streamer's Streamloots page, where viewers get the chests they won.
#[must_use]
pub fn streamloots_url(page: &str) -> String {
    format!("https://www.streamloots.com/{page}")
}

/// The streamer's choice wins; otherwise Spanish for a Spanish system, English for anything else.
#[must_use]
pub fn pick_language(chosen: Option<Language>, system_locale: Option<&str>) -> Language {
    chosen.unwrap_or_else(|| match system_locale {
        Some(tag) if tag.to_ascii_lowercase().starts_with("es") => Language::Es,
        _ => Language::En,
    })
}

/// The operating system's language, as a BCP 47 tag such as `es-CL`.
#[must_use]
pub fn system_locale() -> Option<String> {
    sys_locale::get_locale()
}

/// A value put into a window label, such as `{ $count }`.
#[derive(Debug, Clone, Copy)]
pub enum Arg<'a> {
    Text(&'a str),
    /// Numbers pick the plural form.
    Number(f64),
}

/// Formats text in one language. Cheap to share between threads.
pub struct Translator {
    language: Language,
    bundle: FluentBundle<FluentResource>,
}

impl Translator {
    /// Loads the messages of `language`.
    ///
    /// # Panics
    ///
    /// Only if a bundled `.ftl` file has a syntax error, which the tests rule out.
    #[must_use]
    pub fn new(language: Language) -> Self {
        let (source, id): (&str, LanguageIdentifier) = match language {
            Language::En => (EN, langid!("en")),
            Language::Es => (ES, langid!("es")),
        };
        let resource = FluentResource::try_new(source.to_owned())
            .unwrap_or_else(|(_, errors)| panic!("bundled {id} messages don't parse: {errors:?}"));
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // No invisible isolation marks: this text goes to Twitch chat and the clipboard.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .unwrap_or_else(|errors| panic!("duplicate message ids: {errors:?}"));
        Self { language, bundle }
    }

    /// The language this translator writes.
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// The winners line for chat: "🎉 Giveaway winners: @Ana × 3 (Skin) | @Beto".
    /// Empty when there are no winners. Numbered prizes are left out.
    #[must_use]
    pub fn winners_announcement(&self, winners: &[WinnerGroup<'_>]) -> String {
        if winners.is_empty() {
            return String::new();
        }
        let list = winners
            .iter()
            .map(|w| {
                let name = format!("@{}", w.display);
                let mut label = if w.count > 1 {
                    let mut args = FluentArgs::new();
                    args.set("name", name);
                    args.set("count", w.count);
                    self.format("winner-with-count", Some(&args))
                } else {
                    name
                };
                if !w.named_prizes.is_empty() {
                    label = format!("{label} ({})", w.named_prizes.join(", "));
                }
                label
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let mut args = FluentArgs::new();
        args.set("count", winners.len());
        args.set("list", list);
        self.format("winners-announcement", Some(&args))
    }

    /// Chat lines naming the chest winners ("🎁 Streamloots chests: @Ana × 3 | @Beto"), each
    /// short enough for Twitch, then a line saying where to get them. Empty with no winners.
    #[must_use]
    pub fn chests_announcement(&self, winners: &[ChestWinner], page: &str) -> Vec<String> {
        if winners.is_empty() {
            return Vec::new();
        }
        let mut lines = Vec::new();
        let mut list = String::new();
        for w in winners {
            let name = format!("@{}", w.display);
            let name = if w.chests > 1 {
                let mut args = FluentArgs::new();
                args.set("name", name);
                args.set("count", w.chests);
                self.format("winner-with-count", Some(&args))
            } else {
                name
            };
            if !list.is_empty() && list.chars().count() + name.chars().count() + 3 > CHAT_LIST_ROOM
            {
                lines.push(self.chests_line(&std::mem::take(&mut list)));
            }
            if !list.is_empty() {
                list.push_str(" | ");
            }
            list.push_str(&name);
        }
        lines.push(self.chests_line(&list));
        let mut args = FluentArgs::new();
        args.set("url", streamloots_url(page));
        lines.push(self.format("chests-claim", Some(&args)));
        lines
    }

    fn chests_line(&self, list: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("list", list);
        self.format("chests-winners", Some(&args))
    }

    /// The bot's chat line when keyword entries open, e.g. "Type !raffle in chat to enter".
    #[must_use]
    pub fn keyword_opened(&self, keyword: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("keyword", keyword.trim());
        self.format("announce-keyword-open", Some(&args))
    }

    /// The bot's chat line when keyword entries close.
    #[must_use]
    pub fn keyword_closed(&self) -> String {
        self.format("announce-keyword-closed", None)
    }

    /// Why the bot didn't post.
    #[must_use]
    pub fn announce_error(&self, error: &AnnounceError) -> String {
        let id = match error {
            AnnounceError::SignedOut => "error-announce-signed-out",
            AnnounceError::NotAllowed => "error-announce-not-allowed",
            AnnounceError::RateLimited => "error-announce-rate-limited",
            AnnounceError::Unavailable => "error-announce-unavailable",
            AnnounceError::Dropped(reason) => {
                let mut args = FluentArgs::new();
                args.set("reason", reason.as_str());
                return self.format("error-announce-dropped", Some(&args));
            }
        };
        self.format(id, None)
    }

    /// Why someone is left out; `keyword` is the round's keyword.
    #[must_use]
    pub fn ineligible(&self, reason: Ineligible, keyword: &str) -> String {
        let id = match reason {
            Ineligible::Blacklisted => "ineligible-blacklisted",
            Ineligible::Banned => "ineligible-banned",
            Ineligible::Streamer => "ineligible-streamer",
            Ineligible::Moderator => "ineligible-moderator",
            Ineligible::PreviousWinner => "ineligible-previous-winner",
            Ineligible::NotSubscriber => "ineligible-not-subscriber",
            Ineligible::NoKeyword => {
                let mut args = FluentArgs::new();
                args.set("keyword", keyword.to_owned());
                return self.format("ineligible-no-keyword", Some(&args));
            }
            Ineligible::Inactive => "ineligible-inactive",
            Ineligible::NoMessages => "ineligible-no-messages",
            Ineligible::LeftChat => "ineligible-left-chat",
            Ineligible::ChattedAfterClose => "ineligible-chatted-after-close",
        };
        self.format(id, None)
    }

    /// A winner's reply status, with "(rerolled N)" when they replaced someone.
    /// Empty for a winner not revealed yet.
    #[must_use]
    pub fn response(&self, response: Response, rerolls: usize) -> String {
        let status = match response {
            Response::Hidden => return String::new(),
            Response::Waiting {
                seconds_left: Some(left),
            } => {
                let mut args = FluentArgs::new();
                args.set("minutes", left / 60);
                args.set("seconds", format!("{:02}", left % 60));
                self.format("response-waiting", Some(&args))
            }
            Response::Waiting { seconds_left: None } => {
                self.format("response-waiting-no-limit", None)
            }
            Response::Responded => self.format("response-responded", None),
            Response::Late => self.format("response-late", None),
            Response::NoResponse => self.format("response-no-response", None),
        };
        if rerolls == 0 {
            return status;
        }
        let mut args = FluentArgs::new();
        args.set("count", rerolls);
        format!(
            "{status}   {}",
            self.format("response-rerolled", Some(&args))
        )
    }

    /// A refused round command.
    #[must_use]
    pub fn command_error(&self, error: CommandError) -> String {
        let id = match error {
            CommandError::DrawInProgress => "error-draw-in-progress",
            CommandError::EntriesAlreadyOpen => "error-entries-already-open",
            CommandError::EntriesNotOpen => "error-entries-not-open",
            CommandError::NoDrawPending => "error-no-draw-pending",
            CommandError::NoEligibleEntrants => "error-no-eligible-entrants",
            CommandError::Reroll(e) => return self.reroll_error(e),
        };
        self.format(id, None)
    }

    /// A prize's name: the streamer's, or "Prize 3".
    #[must_use]
    pub fn prize(&self, label: &PrizeLabel) -> String {
        match label {
            PrizeLabel::Named(name) => name.clone(),
            PrizeLabel::Numbered(number) => {
                let mut args = FluentArgs::new();
                args.set("number", *number);
                self.format("prize-numbered", Some(&args))
            }
        }
    }

    /// A draw that couldn't give every prize.
    #[must_use]
    pub fn shortfall(&self, shortfall: Shortfall) -> String {
        let mut args = FluentArgs::new();
        args.set("awarded", shortfall.awarded);
        args.set("requested", shortfall.requested);
        self.format("draw-shortfall", Some(&args))
    }

    /// "Show error log" with nothing logged yet.
    #[must_use]
    pub fn no_error_log(&self) -> String {
        self.format("error-no-log", None)
    }

    /// A chat connection that ended for good, for the error log.
    #[must_use]
    pub fn chat_failed(&self, channel: &str, not_found: bool) -> String {
        let mut args = FluentArgs::new();
        args.set("channel", channel.to_owned());
        let id = if not_found {
            "error-chat-not-found"
        } else {
            "error-chat-refused"
        };
        self.format(id, Some(&args))
    }

    /// Why a reroll found nobody.
    #[must_use]
    pub fn reroll_error(&self, error: RerollError) -> String {
        match error {
            RerollError::NotAWinner => self.format("error-not-a-winner", None),
            RerollError::NoOtherEntrants => self.format("error-no-other-entrants", None),
            RerollError::NotEnoughEntrants { available, needed } => {
                let mut args = FluentArgs::new();
                args.set("available", available);
                args.set("needed", needed);
                self.format("error-not-enough-entrants", Some(&args))
            }
        }
    }

    /// A problem with one of the saved files.
    #[must_use]
    pub fn store_error(&self, error: StoreError) -> String {
        let file = match error.document {
            Document::Settings => "settings.json",
            Document::Blacklist => "blacklist.json",
            Document::Manual => "manual.json",
            Document::History => "history.json",
        };
        let id = match error.kind {
            StoreErrorKind::Unreadable => "error-store-unreadable",
            StoreErrorKind::Corrupt => "error-store-corrupt",
            StoreErrorKind::Unwritable => "error-store-unwritable",
        };
        let mut args = FluentArgs::new();
        args.set("file", file);
        self.format(id, Some(&args))
    }

    /// A problem with the saved Twitch sign-in.
    #[must_use]
    pub fn vault_error(&self, error: VaultError) -> String {
        match error {
            VaultError::Unavailable => self.format("error-vault-unavailable", None),
            VaultError::Corrupt => self.format("error-vault-corrupt", None),
        }
    }

    /// Why signing in with Twitch didn't finish.
    #[must_use]
    pub fn sign_in_error(&self, error: SignInError) -> String {
        let id = match error {
            SignInError::Network => "error-sign-in-network",
            SignInError::Expired => "error-sign-in-expired",
            SignInError::Failed => "error-sign-in-failed",
        };
        self.format(id, None)
    }

    /// Why the new version wasn't installed.
    #[must_use]
    pub fn update_error(&self, error: UpdateError) -> String {
        let id = match error {
            UpdateError::GiveawayInProgress => "error-update-giveaway",
            UpdateError::Download => "error-update-download",
            UpdateError::Install => "error-update-install",
        };
        self.format(id, None)
    }

    /// A label of the window, by its id in the `.ftl` files. The domain's values have their
    /// own typed methods above; this is for buttons, titles and other fixed text.
    #[must_use]
    pub fn label(&self, id: &str) -> String {
        self.format(id, None)
    }

    /// A label with values in it.
    #[must_use]
    pub fn label_with(&self, id: &str, args: &[(&str, Arg<'_>)]) -> String {
        let mut fluent = FluentArgs::new();
        for &(name, value) in args {
            match value {
                Arg::Text(text) => fluent.set(name, text),
                Arg::Number(number) => fluent.set(name, number),
            }
        }
        self.format(id, Some(&fluent))
    }

    /// Formats one message. A missing id shows up as the id itself, never as a crash.
    fn format(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        let Some(pattern) = self.bundle.get_message(id).and_then(|m| m.value()) else {
            debug_assert!(false, "missing message {id}");
            return id.to_owned();
        };
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, args, &mut errors);
        debug_assert!(errors.is_empty(), "{id}: {errors:?}");
        text.into_owned()
    }
}

#[cfg(test)]
mod tests;
