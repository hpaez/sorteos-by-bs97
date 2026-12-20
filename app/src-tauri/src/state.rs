//! What the app keeps while it runs. Only Rust changes it; the window asks through commands.

use std::sync::{Mutex, MutexGuard, PoisonError};

use sorteo_core::models::HistoryEntry;
use sorteo_core::rules::{DEFAULT_BOTS, parse_names};
use sorteo_core::settings::{Language, Settings};
use sorteo_core::storage::{Store, StoreError};
use sorteo_i18n::{Translator, pick_language};

/// Shared by every command (Tauri hands it out as `State<AppState<S>>`).
pub struct AppState<S> {
    store: S,
    settings: Mutex<Settings>,
    /// Sorted, without repeats.
    blacklist: Mutex<Vec<String>>,
    history: Vec<HistoryEntry>,
    system_locale: Option<String>,
    load_errors: Vec<StoreError>,
}

impl<S: Store> AppState<S> {
    /// Loads the saved files; problems are kept to show once in the window.
    pub fn load(store: S, system_locale: Option<String>) -> Self {
        let loaded = store.load();
        Self {
            store,
            settings: Mutex::new(loaded.state.settings),
            blacklist: Mutex::new(sorted(loaded.state.blacklist)),
            history: loaded.state.history,
            system_locale,
            load_errors: loaded.errors,
        }
    }

    /// The streamer's choice, if any.
    pub fn chosen_language(&self) -> Option<Language> {
        self.settings().language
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
        self.update(|s| s.language = language)
            .map(|()| self.language())
    }

    /// The channel whose chat is read. Empty until the first-run setup.
    pub fn channel(&self) -> String {
        self.settings().channel.clone()
    }

    /// Saves the channel, written as the streamer typed it (`@Name`, `name`, or the channel's
    /// address); returns it normalized.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the channel still applies until the app closes.
    pub fn set_channel(&self, typed: &str) -> Result<String, StoreError> {
        let channel = normalize_channel(typed);
        self.update(|s| s.channel.clone_from(&channel))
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

    /// The giveaway settings, as the settings column shows them.
    pub fn giveaway_settings(&self) -> Settings {
        self.settings().clone()
    }

    /// Saves what the settings column edits. The channel and the language keep their own
    /// commands, so they are left as they are; values out of range are fixed. Returns the
    /// settings as saved.
    ///
    /// # Errors
    ///
    /// The settings file couldn't be written; the change still applies until the app closes.
    pub fn save_giveaway_settings(&self, edited: Settings) -> Result<Settings, StoreError> {
        let mut saved = Settings::default();
        self.update(|s| {
            let mut next = Settings {
                channel: std::mem::take(&mut s.channel),
                language: s.language,
                ..edited
            };
            next.normalize();
            *s = next;
            saved = s.clone();
        })
        .map(|()| saved)
    }

    /// The blacklist, sorted.
    pub fn blacklist(&self) -> Vec<String> {
        lock(&self.blacklist).clone()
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

    /// Past giveaways, newest first.
    pub fn history(&self) -> Vec<HistoryEntry> {
        let mut history = self.history.clone();
        history.sort_by_key(|e| std::cmp::Reverse(e.at));
        history
    }

    fn change_blacklist(&self, change: impl FnOnce(&mut Vec<String>)) -> Result<(), StoreError> {
        let mut list = lock(&self.blacklist);
        change(&mut list);
        *list = sorted(std::mem::take(&mut *list));
        self.store.save_blacklist(&list)
    }

    /// Changes the settings in memory first, then saves them.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), StoreError> {
        let mut settings = self.settings();
        change(&mut settings);
        self.store.save_settings(&settings)
    }

    fn settings(&self) -> MutexGuard<'_, Settings> {
        lock(&self.settings)
    }
}

/// A panic while holding a lock leaves plain data behind; keep using it.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names.dedup();
    names
}

/// `@BS97`, `bs97` or `https://www.twitch.tv/bs97` → `bs97`.
fn normalize_channel(typed: &str) -> String {
    let name = typed.trim().trim_end_matches('/');
    let name = name.rsplit('/').next().unwrap_or(name);
    name.trim_start_matches('@').to_lowercase()
}

/// `@BS97`, `bs97` or `https://www.twitch.tv/bs97` → `bs97`.
fn normalize_channel(typed: &str) -> String {
    let name = typed.trim().trim_end_matches('/');
    let name = name.rsplit('/').next().unwrap_or(name);
    name.trim_start_matches('@').to_lowercase()
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
