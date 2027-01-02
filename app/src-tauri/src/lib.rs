//! Composition root: builds the adapters, hands them to the engine, and serves the window.
//! Nothing below this crate knows about Tauri.

mod commands;
mod events;
mod updates;

use std::sync::Arc;

use sorteo_storage::{ErrorLog, JsonStore, KeyringVault};
use tauri::{Emitter, Manager};

use crate::updates::Updates;
use sorteo_session::chat::ChatRunner;
use sorteo_session::chests::Chests;
use sorteo_session::demo::DemoRunner;
use sorteo_session::problems::Problems;
use sorteo_session::sign_in::SignIn;
use sorteo_session::state::AppState;

/// Event: a problem was shown and logged; payload is its message.
const PROBLEM_LOGGED: &str = "problem-logged";

/// Starts the app. Panics only if the window can't be created at all.
///
/// # Panics
///
/// If `%AppData%` can't be used (the app can't save anything) or Tauri fails to start.
pub fn run() {
    let store = JsonStore::open_default().expect("the settings folder in %AppData% is usable");
    let log = ErrorLog::open(store.dir());
    let state =
        AppState::load(store, sorteo_i18n::system_locale()).with_problems(Problems::with_log(log));
    for problem in state.load_errors() {
        state.report(state.translator().store_error(*problem));
    }
    // Without Credential Manager the app still works; the sign-in lasts until it closes.
    let vault = KeyringVault::for_platform()
        .or_else(|_| KeyringVault::in_memory())
        .expect("an in-memory credential store can always be created");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            app.state::<Arc<AppState<JsonStore>>>()
                .problems()
                .on_problem(move |message| {
                    // Only fails when no window listens, which is harmless.
                    let _ = handle.emit(PROBLEM_LOGGED, message);
                });
            Ok(())
        })
        .manage(Arc::new(state))
        .manage(SignIn::for_app(vault))
        .manage(ChatRunner::default())
        .manage(DemoRunner::default())
        .manage(Chests::default())
        .manage(Updates::default())
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::set_language,
            commands::set_theme,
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
            commands::new_round,
            commands::draw_chests,
            commands::chest_round,
            commands::mark_chests_given,
            commands::clear_chests,
            commands::streamloots_page,
            commands::set_streamloots_page,
            commands::recent_problems,
            commands::show_error_log,
            commands::check_update,
            commands::install_update
        ])
        .run(tauri::generate_context!())
        .expect("Tauri starts");
}
