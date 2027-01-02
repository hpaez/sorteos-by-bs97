//! What the app keeps while it runs. Only Rust changes it; the window asks through commands.
//!
//! The [`Giveaway`] engine owns the settings, the people in chat, the blacklist and the
//! history. `AppState` guards it with one lock and saves every change through the [`Store`]
//! port, so the window can never leave the engine and the files out of step.

use std::sync::{Mutex, MutexGuard, PoisonError};

use sorteo_core::clock::SystemClock;
use sorteo_core::giveaway::{CommandError, Giveaway};
use sorteo_core::models::HistoryEntry;
use sorteo_core::random::OsRandom;
use sorteo_core::rules::{DEFAULT_BOTS, parse_names};
use sorteo_core::settings::{Language, Settings, Theme};
use sorteo_core::storage::{Store, StoreError};
use sorteo_i18n::{Translator, pick_language};

use crate::problems::Problems;

/// Shared by every command (Tauri hands it out as `State<AppState<S>>`).
pub struct AppState<S> {
    store: S,
    giveaway: Mutex<Giveaway>,
    system_locale: Option<String>,
    load_errors: Vec<StoreError>,
    problems: Problems,
}

impl<S: Store> AppState<S> {
    /// Loads the saved files; problems are kept to show once in the window.
    pub fn load(store: S, system_locale: Option<String>) -> Self {
        let loaded = store.load();
        let giveaway = Giveaway::restore(loaded.state, Box::new(SystemClock), Box::new(OsRandom));
        Self {
            store,
            giveaway: Mutex::new(giveaway),
            system_locale,
            load_errors: loaded.errors,
            problems: Problems::default(),
        }
    }

    /// Where problems are logged (by default nowhere: they are only passed back).
    #[must_use]
    pub fn with_problems(mut self, problems: Problems) -> Self {
        self.problems = problems;
        self
    }

    pub fn problems(&self) -> &Problems {
        &self.problems
    }

    /// Logs a problem shown to the streamer and hands the message back.
    pub fn report(&self, message: String) -> String {
        self.problems.report(message)
    }

    /// Runs `f` with the engine locked. Commands use this for anything not covered below.
    pub fn with_giveaway<T>(&self, f: impl FnOnce(&mut Giveaway) -> T) -> T {
        f(&mut self.lock())
    }

    /// The streamer's choice, if any.
    pub fn chosen_language(&self) -> Option<Language> {
        self.lock().settings.language
    }

    /// The language in use: the streamer's choice, else Windows' language.
    pub fn language(&self) -> Language {
        pick_language(self.chosen_language(), self.system_locale.as_deref())
    }

    /// Text in the language in use.
    pub fn translator(&self) -> Translator {
        Translator::new(self.language())
    }

    pub fn load_errors(&self) -> &[StoreError] {
        &self.load_errors
    }

    /// Saves the choice (`None` follows Windows) and returns the language now in use.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the choice still applies until the app closes.
    pub fn set_language(&self, language: Option<Language>) -> Result<Language, StoreError> {
        self.update_settings(|s| s.language = language)
            .map(|()| self.language())
    }

    /// The streamer's colour choice; `None` follows Windows.
    pub fn theme(&self) -> Option<Theme> {
        self.lock().settings.theme
    }

    /// # Errors
    ///
    /// The settings file couldn't be written; the choice still applies until the app closes.
    pub fn set_theme(&self, theme: Option<Theme>) -> Result<(), StoreError> {
        self.update_settings(|s| s.theme = theme)
    }

    /// The channel whose chat is read. Empty until the first-run setup.
    pub fn channel(&self) -> String {
        self.lock().settings.channel.clone()
    }

    /// Saves the channel, written as the streamer typed it (`@Name`, `name`, or the channel's
    /// address); returns it normalized.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the channel still applies until the app closes.
    pub fn set_channel(&self, typed: &str) -> Result<String, StoreError> {
        let channel = normalize_channel(typed);
        self.update_settings(|s| s.channel.clone_from(&channel))
            .map(|()| channel)
    }

    /// After signing in: the streamer's own channel, unless one was already chosen.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written.
    pub fn adopt_channel(&self, login: &str) -> Result<(), StoreError> {
        if self.channel().is_empty() {
            self.set_channel(login)?;
        }
        Ok(())
    }

    /// The Streamloots page name: the one saved, or the channel's.
    pub fn streamloots_page(&self) -> String {
        let g = self.lock();
        if g.settings.streamloots.is_empty() {
            g.settings.channel.clone()
        } else {
            g.settings.streamloots.clone()
        }
    }

    /// Saves the Streamloots page, typed as a name or as its address; empty goes back to the
    /// channel's. Returns the page now in use.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the page still applies until the app closes.
    pub fn set_streamloots_page(&self, typed: &str) -> Result<String, StoreError> {
        let page = normalize_channel(typed);
        self.update_settings(|s| s.streamloots = page)?;
        Ok(self.streamloots_page())
    }

    /// The giveaway settings, as the settings column shows them.
    pub fn giveaway_settings(&self) -> Settings {
        self.lock().settings.clone()
    }

    /// Saves what the settings column edits. The channel and the language keep their own
    /// commands, so they are left as they are; values out of range are fixed, and a new
    /// keyword makes everyone type it again. Returns the settings as saved.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the change still applies until the app closes.
    pub fn save_giveaway_settings(&self, edited: Settings) -> Result<Settings, StoreError> {
        let mut g = self.lock();
        let keyword_changed = edited.keyword.trim() != g.settings.keyword;
        let mut next = Settings {
            channel: std::mem::take(&mut g.settings.channel),
            language: g.settings.language,
            theme: g.settings.theme,
            streamloots: std::mem::take(&mut g.settings.streamloots),
            ..edited
        };
        next.normalize();
        let keyword = next.keyword.clone();
        g.settings = next;
        if keyword_changed {
            g.change_keyword(&keyword);
        }
        self.store.save_settings(&g.settings)?;
        Ok(g.settings.clone())
    }

    /// The blacklist, sorted.
    pub fn blacklist(&self) -> Vec<String> {
        sorted(&self.lock())
    }

    /// Adds the names typed by the streamer (spaces, commas or semicolons between them).
    /// Returns the names that aren't valid Twitch logins, which are left out.
    ///
    /// # Errors
    ///
    /// The blacklist file couldn't be written; the change still applies until the app closes.
    pub fn block(&self, typed: &str) -> Result<Vec<String>, StoreError> {
        let (valid, invalid) = parse_names(typed);
        self.change_blacklist(|list| list.extend(valid))
            .map(|()| invalid)
    }

    /// Removes these names.
    ///
    /// # Errors
    ///
    /// The blacklist file couldn't be written.
    pub fn unblock(&self, names: &[String]) -> Result<(), StoreError> {
        self.change_blacklist(|list| list.retain(|n| !names.contains(n)))
    }

    /// Adds back the well-known chat bots.
    ///
    /// # Errors
    ///
    /// The blacklist file couldn't be written.
    pub fn restore_bots(&self) -> Result<(), StoreError> {
        self.change_blacklist(|list| list.extend(DEFAULT_BOTS.map(str::to_owned)))
    }

    /// Adds hand-typed people; returns how many were new and the names that aren't valid.
    ///
    /// # Errors
    ///
    /// `manual.json` couldn't be written; the people still take part until the app closes.
    pub fn add_manual(&self, typed: &str) -> Result<(usize, Vec<String>), StoreError> {
        let mut g = self.lock();
        let added = g.add_manual(typed);
        self.store.save_manual(&g.manual_users())?;
        Ok(added)
    }

    /// # Errors
    ///
    /// `manual.json` couldn't be written.
    pub fn remove_manual(&self, login: &str) -> Result<(), StoreError> {
        let mut g = self.lock();
        g.remove_manual(login);
        self.store.save_manual(&g.manual_users())
    }

    /// Runs a round command. Finishing a round adds it to the history, which is saved then;
    /// a save that fails is returned beside the command's result, which still stands.
    ///
    /// # Errors
    ///
    /// The command doesn't fit the round's state.
    pub fn play<T>(
        &self,
        command: impl FnOnce(&mut Giveaway) -> Result<T, CommandError>,
    ) -> Result<(T, Option<StoreError>), CommandError> {
        let mut g = self.lock();
        // At most twenty entries: comparing them is cheaper than a needless write.
        let before = g.history.clone();
        let value = command(&mut g)?;
        let saved = if g.history == before {
            None
        } else {
            self.store.save_history(&g.history).err()
        };
        Ok((value, saved))
    }

    /// Past giveaways, newest first.
    pub fn history(&self) -> Vec<HistoryEntry> {
        let mut history = self.lock().history.clone();
        history.sort_by_key(|e| std::cmp::Reverse(e.at));
        history
    }

    fn change_blacklist(
        &self,
        change: impl FnOnce(&mut std::collections::HashSet<String>),
    ) -> Result<(), StoreError> {
        let mut g = self.lock();
        change(&mut g.blacklist);
        self.store.save_blacklist(&sorted(&g))
    }

    /// Changes the settings in memory first, then saves them.
    fn update_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<(), StoreError> {
        let mut g = self.lock();
        change(&mut g.settings);
        self.store.save_settings(&g.settings)
    }

    fn lock(&self) -> MutexGuard<'_, Giveaway> {
        // A panic while holding the lock leaves plain data behind; keep using it.
        self.giveaway.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn sorted(g: &Giveaway) -> Vec<String> {
    let mut names: Vec<String> = g.blacklist.iter().cloned().collect();
    names.sort();
    names
}

/// `@BS97`, `bs97` or `https://www.twitch.tv/bs97` → `bs97` (Streamloots addresses too).
fn normalize_channel(typed: &str) -> String {
    let name = typed.trim().trim_end_matches('/');
    let name = name.rsplit('/').next().unwrap_or(name);
    name.trim_start_matches('@').to_lowercase()
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
