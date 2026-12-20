//! Composition root: builds the adapters, hands them to the engine, and serves the window.
//! Nothing below this crate knows about Tauri.

mod commands;
mod state;

use sorteo_storage::JsonStore;

use crate::state::AppState;

/// Starts the app. Panics only if the window can't be created at all.
///
/// # Panics
///
/// If `%AppData%` can't be used (the app can't save anything) or Tauri fails to start.
pub fn run() {
    let store = JsonStore::open_default().expect("the settings folder in %AppData% is usable");
    let state = AppState::load(store, sorteo_i18n::system_locale());
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::set_language
        ])
        .run(tauri::generate_context!())
        .expect("Tauri starts");
}
