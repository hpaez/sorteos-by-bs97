//! Composition root: builds the adapters, hands them to the engine, and serves the window.
//! Nothing below this crate knows about Tauri.

mod chat;
mod commands;
mod demo;
mod participants;
mod round;
mod sign_in;
mod state;

use sorteo_storage::{JsonStore, KeyringVault};

use crate::chat::ChatRunner;
use crate::demo::DemoRunner;
use crate::sign_in::SignIn;
use crate::state::AppState;

/// Starts the app. Panics only if the window can't be created at all.
///
/// # Panics
///
/// If `%AppData%` can't be used (the app can't save anything) or Tauri fails to start.
pub fn run() {
    let store = JsonStore::open_default().expect("the settings folder in %AppData% is usable");
    let state = AppState::load(store, sorteo_i18n::system_locale());
    // Without Credential Manager the app still works; the sign-in lasts until it closes.
    let vault = KeyringVault::for_platform()
        .or_else(|_| KeyringVault::in_memory())
        .expect("an in-memory credential store can always be created");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .manage(SignIn::for_app(vault))
        .manage(ChatRunner::default())
        .manage(DemoRunner::default())
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::set_language,
            commands::set_channel,
            commands::signed_in_user,
            commands::sign_in_start,
            commands::sign_in_finish,
            commands::sign_out,
            commands::giveaway_settings,
            commands::save_giveaway_settings,
            commands::blacklist,
            commands::block,
            commands::unblock,
            commands::restore_bots,
            commands::history,
            commands::connect_chat,
            commands::disconnect_chat,
            commands::start_demo,
            commands::participants,
            commands::add_manual,
            commands::remove_manual,
            commands::clear_chat,
            commands::round,
            commands::close_entries,
            commands::reopen_entries,
            commands::draw,
            commands::reveal,
            commands::cancel_draw,
            commands::reroll,
            commands::new_round
        ])
        .run(tauri::generate_context!())
        .expect("Tauri starts");
}
