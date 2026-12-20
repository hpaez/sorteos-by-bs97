//! Tauri commands: the window's requests. Each one is thin; the work lives in [`AppState`] and
//! the crates below it. Errors come back already translated, ready to show.

// Tauri hands commands their `State` and `AppHandle` by value.
#![allow(clippy::needless_pass_by_value)]

use serde::Serialize;
use sorteo_core::settings::Language;
use sorteo_storage::JsonStore;
use tauri::{AppHandle, Emitter, State};

use crate::state::AppState;

/// Event sent to the window when the language in use changes.
pub const LANGUAGE_CHANGED: &str = "language-changed";

type Shared<'a> = State<'a, AppState<JsonStore>>;

/// What the window needs at start-up.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    language: Language,
    language_chosen: bool,
    load_errors: Vec<String>,
}

#[tauri::command]
pub fn app_info(state: Shared<'_>) -> AppInfo {
    let text = state.translator();
    AppInfo {
        version: sorteo_core::VERSION,
        language: state.language(),
        language_chosen: state.chosen_language().is_some(),
        load_errors: state
            .load_errors()
            .iter()
            .map(|e| text.store_error(*e))
            .collect(),
    }
}

/// Saves the language choice (`None` follows Windows) and tells every window.
///
/// # Errors
///
/// The settings file couldn't be written; the message is translated.
#[tauri::command]
pub fn set_language(
    app: AppHandle,
    state: Shared<'_>,
    language: Option<Language>,
) -> Result<Language, String> {
    let in_use = state
        .set_language(language)
        .map_err(|e| state.translator().store_error(e))?;
    // Only fails if no window listens, which is harmless.
    let _ = app.emit(LANGUAGE_CHANGED, in_use);
    Ok(in_use)
}
