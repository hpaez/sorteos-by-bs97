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
        let saved = {
            let mut settings = self.settings();
            settings.language = language;
            self.store.save_settings(&settings)
        };
        saved.map(|()| self.language())
    }

    fn settings(&self) -> std::sync::MutexGuard<'_, Settings> {
        // A panic while holding the lock leaves plain data behind; keep using it.
        self.settings
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
