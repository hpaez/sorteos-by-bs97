//! What the app keeps while it runs. Only Rust changes it; the window asks through commands.

use std::sync::Mutex;

use sorteo_core::settings::{Language, Settings};
use sorteo_core::storage::{Store, StoreError};
use sorteo_i18n::{Translator, pick_language};

/// Shared by every command (Tauri hands it out as `State<AppState<S>>`).
pub struct AppState<S> {
    store: S,
    settings: Mutex<Settings>,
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

    /// Changes the settings in memory first, then saves them.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), StoreError> {
        let mut settings = self.settings();
        change(&mut settings);
        self.store.save_settings(&settings)
    }

    fn settings(&self) -> std::sync::MutexGuard<'_, Settings> {
        // A panic while holding the lock leaves plain data behind; keep using it.
        self.settings
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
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
