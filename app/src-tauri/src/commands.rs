//! Tauri commands: the window's requests. Each one is thin; the work lives in [`AppState`] and
//! the crates below it. Errors come back already translated, ready to show.

// Tauri hands commands their `State` and `AppHandle` by value.
#![allow(clippy::needless_pass_by_value)]

use std::sync::Arc;

use serde::Serialize;
use sorteo_core::chests::ChestPool;
use sorteo_core::clock::{Clock, SystemClock};
use sorteo_core::giveaway::{CommandError, Giveaway};
use sorteo_core::models::HistoryEntry;
use sorteo_core::settings::{Language, Settings, Theme};
use sorteo_core::update::UpdateError;
use sorteo_storage::{JsonStore, KeyringVault};
use tauri::{AppHandle, Emitter, State};

use crate::events::WindowEvents;
use crate::updates::{NewVersion, Updates};
use sorteo_session::chat::ChatRunner;
use sorteo_session::chests::{ChestRound, Chests};
use sorteo_session::demo::DemoRunner;
use sorteo_session::participants::{self, Participants};
use sorteo_session::problems::Problem;
use sorteo_session::round::{self, Round};
use sorteo_session::sign_in::{SignIn, SignInCode};
use sorteo_session::state::AppState;
use sorteo_session::update;

/// Event sent to the window when the language in use changes.
pub const LANGUAGE_CHANGED: &str = "language-changed";

type Shared<'a> = State<'a, Arc<AppState<JsonStore>>>;
type Twitch<'a> = State<'a, SignIn<KeyringVault>>;

/// What the window needs at start-up.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    language: Language,
    language_chosen: bool,
    /// `None` follows Windows' light or dark mode.
    theme: Option<Theme>,
    /// Empty on first run: the window shows the setup assistant.
    channel: String,
    load_errors: Vec<String>,
}

#[tauri::command]
pub fn app_info(state: Shared<'_>) -> AppInfo {
    let text = state.translator();
    AppInfo {
        version: sorteo_core::VERSION,
        language: state.language(),
        language_chosen: state.chosen_language().is_some(),
        theme: state.theme(),
        channel: state.channel(),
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
        .map_err(|e| state.report(state.translator().store_error(e)))?;
    // Only fails if no window listens, which is harmless.
    let _ = app.emit(LANGUAGE_CHANGED, in_use);
    Ok(in_use)
}

/// Saves the colour choice (`None` follows Windows).
///
/// # Errors
///
/// The settings file couldn't be written; the message is translated.
#[tauri::command]
pub fn set_theme(state: Shared<'_>, theme: Option<Theme>) -> Result<(), String> {
    state
        .set_theme(theme)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// Saves the channel to read; returns it normalized.
///
/// # Errors
///
/// The settings file couldn't be written; the message is translated.
#[tauri::command]
pub fn set_channel(state: Shared<'_>, channel: &str) -> Result<String, String> {
    state
        .set_channel(channel)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// The signed-in streamer's login, or `None`.
#[tauri::command]
pub async fn signed_in_user(twitch: Twitch<'_>) -> Result<Option<String>, ()> {
    Ok(twitch.user().await)
}

/// Step 1 of signing in: the code to type at twitch.tv/activate.
///
/// # Errors
///
/// Twitch couldn't be reached or refused; the message is translated.
#[tauri::command]
pub async fn sign_in_start(state: Shared<'_>, twitch: Twitch<'_>) -> Result<SignInCode, String> {
    twitch
        .start()
        .await
        .map_err(|e| state.report(state.translator().sign_in_error(e)))
}

/// Step 2: waits for the approval, keeps the session, and adopts the streamer's channel if
/// none was set. Returns the streamer's login.
///
/// # Errors
///
/// The code expired or Twitch refused; the message is translated.
#[tauri::command]
pub async fn sign_in_finish(state: Shared<'_>, twitch: Twitch<'_>) -> Result<String, String> {
    let login = twitch
        .finish()
        .await
        .map_err(|e| state.report(state.translator().sign_in_error(e)))?;
    state
        .adopt_channel(&login)
        .map_err(|e| state.report(state.translator().store_error(e)))?;
    Ok(login)
}

#[tauri::command]
pub async fn sign_out(twitch: Twitch<'_>) -> Result<(), ()> {
    twitch.sign_out().await;
    Ok(())
}

/// The giveaway settings for the settings column (same JSON as `settings.json`).
#[tauri::command]
pub fn giveaway_settings(state: Shared<'_>) -> Settings {
    state.giveaway_settings()
}

/// Saves the settings column; returns the settings as saved (values out of range fixed).
///
/// # Errors
///
/// The settings file couldn't be written; the message is translated.
#[tauri::command]
pub fn save_giveaway_settings(state: Shared<'_>, settings: Settings) -> Result<Settings, String> {
    state
        .save_giveaway_settings(settings)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

#[tauri::command]
pub fn blacklist(state: Shared<'_>) -> Vec<String> {
    state.blacklist()
}

/// Blocks the typed names; returns the ones that aren't valid Twitch logins.
///
/// # Errors
///
/// The blacklist file couldn't be written; the message is translated.
#[tauri::command]
pub fn block(state: Shared<'_>, names: &str) -> Result<Vec<String>, String> {
    state
        .block(names)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// # Errors
///
/// The blacklist file couldn't be written; the message is translated.
#[tauri::command]
pub fn unblock(state: Shared<'_>, names: Vec<String>) -> Result<(), String> {
    state
        .unblock(&names)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// # Errors
///
/// The blacklist file couldn't be written; the message is translated.
#[tauri::command]
pub fn restore_bots(state: Shared<'_>) -> Result<(), String> {
    state
        .restore_bots()
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// Past giveaways, newest first (same JSON as `history.json`).
#[tauri::command]
pub fn history(state: Shared<'_>) -> Vec<HistoryEntry> {
    state.history()
}

/// Starts reading the saved channel's chat (again, if it was already reading).
#[tauri::command]
pub async fn connect_chat(
    app: AppHandle,
    state: Shared<'_>,
    chat: State<'_, ChatRunner>,
    demo: State<'_, DemoRunner>,
) -> Result<(), ()> {
    demo.stop().await;
    let channel = state.channel();
    if !channel.is_empty() {
        let events = Arc::new(WindowEvents(app));
        chat.connect(Arc::clone(&state), events, &channel).await;
    }
    Ok(())
}

#[tauri::command]
pub async fn disconnect_chat(chat: State<'_, ChatRunner>) -> Result<(), ()> {
    chat.disconnect().await;
    Ok(())
}

/// Leaves the real chat and lets made-up viewers chat for a while.
#[tauri::command]
pub async fn start_demo(
    app: AppHandle,
    state: Shared<'_>,
    chat: State<'_, ChatRunner>,
    demo: State<'_, DemoRunner>,
) -> Result<(), ()> {
    chat.disconnect().await;
    let events = Arc::new(WindowEvents(app));
    demo.start(Arc::clone(&state), events).await;
    Ok(())
}

#[tauri::command]
pub fn participants(state: Shared<'_>) -> Participants {
    let text = state.translator();
    state.with_giveaway(|g| participants::list(g, &text))
}

/// What adding people by hand did.
#[derive(Debug, Serialize)]
pub struct Added {
    added: usize,
    invalid: Vec<String>,
}

/// # Errors
///
/// `manual.json` couldn't be written; the message is translated.
#[tauri::command]
pub fn add_manual(state: Shared<'_>, names: &str) -> Result<Added, String> {
    state
        .add_manual(names)
        .map(|(added, invalid)| Added { added, invalid })
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// # Errors
///
/// `manual.json` couldn't be written; the message is translated.
#[tauri::command]
pub fn remove_manual(state: Shared<'_>, login: &str) -> Result<(), String> {
    state
        .remove_manual(login)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// Forgets chat activity; hand-added people stay.
#[tauri::command]
pub fn clear_chat(state: Shared<'_>) {
    state.with_giveaway(Giveaway::clear_chat_users);
}

/// The round as it stands; the window asks again every second while a countdown runs.
#[tauri::command]
pub fn round(state: Shared<'_>) -> Round {
    show_round(&state, None)
}

/// Freezes the list of people taking part.
///
/// # Errors
///
/// The command doesn't fit the round's state; the message is translated.
#[tauri::command]
pub fn close_entries(state: Shared<'_>) -> Result<Round, String> {
    play(&state, Giveaway::close_entries)
}

/// # Errors
///
/// The command doesn't fit the round's state; the message is translated.
#[tauri::command]
pub fn reopen_entries(state: Shared<'_>) -> Result<Round, String> {
    play(&state, Giveaway::reopen_entries)
}

/// Picks the winners; the window animates the drum, then calls `reveal` (or `cancel_draw`).
///
/// # Errors
///
/// A draw is already running or nobody can take part; the message is translated.
#[tauri::command]
pub fn draw(state: Shared<'_>) -> Result<Round, String> {
    play(&state, |g| g.begin_draw().map(|_| ()))
}

/// # Errors
///
/// No draw is running; the message is translated.
#[tauri::command]
pub fn reveal(state: Shared<'_>) -> Result<Round, String> {
    play(&state, |g| g.reveal().map(|_| ()))
}

/// # Errors
///
/// No draw is running; the message is translated.
#[tauri::command]
pub fn cancel_draw(state: Shared<'_>) -> Result<Round, String> {
    play(&state, Giveaway::cancel_draw)
}

/// Gives every prize `login` won to someone else.
///
/// # Errors
///
/// Nobody else can get it, or a draw is running; the message is translated.
#[tauri::command]
pub fn reroll(state: Shared<'_>, login: &str) -> Result<Round, String> {
    play(&state, |g| g.reroll(login).map(|_| ()))
}

/// Adds the round to the history and opens entries again.
///
/// # Errors
///
/// A draw is running; the message is translated.
#[tauri::command]
pub fn new_round(state: Shared<'_>) -> Result<Round, String> {
    play(&state, Giveaway::new_round)
}

fn play(
    state: &AppState<JsonStore>,
    command: impl FnOnce(&mut Giveaway) -> Result<(), CommandError>,
) -> Result<Round, String> {
    match state.play(command) {
        Ok(((), saved)) => Ok(show_round(
            state,
            saved.map(|e| state.report(state.translator().store_error(e))),
        )),
        Err(e) => Err(state.translator().command_error(e)),
    }
}

/// The round now, with `problem` shown in place of any notice of its own.
fn show_round(state: &AppState<JsonStore>, problem: Option<String>) -> Round {
    let text = state.translator();
    let mut round = state.with_giveaway(|g| round::view(g, &text, SystemClock.now()));
    if problem.is_some() {
        round.notice = problem;
    }
    round
}

/// Draws `count` chests among the people taking part; one person can win several.
///
/// # Errors
///
/// Nobody can win; the message is translated.
#[tauri::command]
pub fn draw_chests(
    state: Shared<'_>,
    chests: State<'_, Chests>,
    count: u32,
    pool: ChestPool,
) -> Result<Option<ChestRound>, String> {
    let winners = state
        .with_giveaway(|g| g.draw_chests(pool, count))
        .map_err(|e| state.translator().command_error(e))?;
    chests.replace(pool, winners);
    Ok(chests.view(&state.translator(), &state.streamloots_page()))
}

/// The last chest draw, or `None` before the first one.
#[tauri::command]
pub fn chest_round(state: Shared<'_>, chests: State<'_, Chests>) -> Option<ChestRound> {
    chests.view(&state.translator(), &state.streamloots_page())
}

/// Ticks a winner's chests off as gifted on Streamloots (or not).
#[tauri::command]
pub fn mark_chests_given(
    state: Shared<'_>,
    chests: State<'_, Chests>,
    login: String,
    given: bool,
) -> Option<ChestRound> {
    chests.mark_given(&login, given);
    chests.view(&state.translator(), &state.streamloots_page())
}

#[tauri::command]
pub fn clear_chests(chests: State<'_, Chests>) {
    chests.clear();
}

/// The Streamloots page in use: the one saved, or the channel's.
#[tauri::command]
pub fn streamloots_page(state: Shared<'_>) -> String {
    state.streamloots_page()
}

/// Saves the Streamloots page (a name or its address; empty = the channel's).
///
/// # Errors
///
/// The settings file couldn't be written; the message is translated.
#[tauri::command]
pub fn set_streamloots_page(state: Shared<'_>, page: String) -> Result<String, String> {
    state
        .set_streamloots_page(&page)
        .map_err(|e| state.report(state.translator().store_error(e)))
}

/// The latest problems of this session, newest first.
#[tauri::command]
pub fn recent_problems(state: Shared<'_>) -> Vec<Problem> {
    state.problems().recent()
}

/// Shows `errors.log` in Explorer, so the streamer can send it along.
///
/// # Errors
///
/// Nothing has been logged yet, or Explorer couldn't be opened.
#[tauri::command]
pub fn show_error_log(app: AppHandle, state: Shared<'_>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let path = state
        .problems()
        .log_path()
        .filter(|p| p.exists())
        .ok_or_else(|| state.translator().no_error_log())?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

/// The newer version to offer, or `None`.
#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    state: Shared<'_>,
    updates: State<'_, Updates>,
) -> Result<Option<NewVersion>, ()> {
    Ok(updates.check(&app, state.language()).await)
}

/// Installs the version found and restarts into it, so it only returns when it couldn't.
///
/// # Errors
///
/// A giveaway is in progress, or the download or the installer failed; the message is
/// translated.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: Shared<'_>,
    chests: State<'_, Chests>,
    updates: State<'_, Updates>,
) -> Result<(), String> {
    match updates.install(|| update::busy(&state, &chests)).await {
        // On Windows the installer has already closed the app and opens it again.
        Ok(()) => app.restart(),
        // Not a problem to log: the streamer only has to wait.
        Err(e @ UpdateError::GiveawayInProgress) => Err(state.translator().update_error(e)),
        Err(e) => Err(state.report(state.translator().update_error(e))),
    }
}
