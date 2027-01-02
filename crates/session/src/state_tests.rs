use std::sync::Mutex;

use sorteo_core::models::{HistoryEntry, ManualUser};
use sorteo_core::storage::{Document, Loaded, SavedState, StoreErrorKind};

use super::*;

/// Keeps the last saved settings; can be told to fail.
#[derive(Default)]
struct MemoryStore {
    start: Settings,
    start_blacklist: Vec<String>,
    history: Vec<HistoryEntry>,
    saved_blacklist: Mutex<Option<Vec<String>>>,
    saved_manual: Mutex<Option<Vec<ManualUser>>>,
    saved_history: Mutex<Option<Vec<HistoryEntry>>>,
    saved: Mutex<Option<Settings>>,
    broken: bool,
    load_errors: Vec<StoreError>,
}

impl Store for MemoryStore {
    fn load(&self) -> Loaded {
        Loaded {
            state: SavedState {
                settings: self.start.clone(),
                blacklist: self.start_blacklist.clone(),
                history: self.history.clone(),
                ..SavedState::default()
            },
            errors: self.load_errors.clone(),
        }
    }
    fn save_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        if self.broken {
            return Err(StoreError {
                document: Document::Settings,
                kind: StoreErrorKind::Unwritable,
            });
        }
        *self.saved.lock().unwrap() = Some(settings.clone());
        Ok(())
    }
    fn save_blacklist(&self, blacklist: &[String]) -> Result<(), StoreError> {
        *self.saved_blacklist.lock().unwrap() = Some(blacklist.to_vec());
        Ok(())
    }
    fn save_manual(&self, manual: &[ManualUser]) -> Result<(), StoreError> {
        *self.saved_manual.lock().unwrap() = Some(manual.to_vec());
        Ok(())
    }
    fn save_history(&self, history: &[HistoryEntry]) -> Result<(), StoreError> {
        *self.saved_history.lock().unwrap() = Some(history.to_vec());
        Ok(())
    }
}

#[test]
fn follows_windows_until_the_streamer_chooses() {
    let state = AppState::load(MemoryStore::default(), Some("es-CL".into()));
    assert_eq!(state.chosen_language(), None);
    assert_eq!(state.language(), Language::Es);
}

#[test]
fn a_saved_choice_wins_over_windows() {
    let store = MemoryStore {
        start: Settings {
            language: Some(Language::En),
            ..Settings::default()
        },
        ..MemoryStore::default()
    };
    let state = AppState::load(store, Some("es-CL".into()));
    assert_eq!(state.language(), Language::En);
}

#[test]
fn choosing_saves_and_returns_the_language_in_use() {
    let state = AppState::load(MemoryStore::default(), Some("es-CL".into()));
    assert_eq!(state.set_language(Some(Language::En)), Ok(Language::En));
    let saved = state.store.saved.lock().unwrap().clone().unwrap();
    assert_eq!(saved.language, Some(Language::En));

    assert_eq!(state.set_language(None), Ok(Language::Es));
}

#[test]
fn a_failed_save_still_applies_for_this_run() {
    let store = MemoryStore {
        broken: true,
        ..MemoryStore::default()
    };
    let state = AppState::load(store, None);
    assert!(state.set_language(Some(Language::Es)).is_err());
    assert_eq!(state.language(), Language::Es);
}

#[test]
fn load_problems_are_kept_to_show() {
    let problem = StoreError {
        document: Document::History,
        kind: StoreErrorKind::Corrupt,
    };
    let store = MemoryStore {
        load_errors: vec![problem],
        ..MemoryStore::default()
    };
    let state = AppState::load(store, None);
    assert_eq!(state.load_errors(), [problem]);
    assert!(
        state
            .translator()
            .store_error(problem)
            .contains("history.json")
    );
}

#[test]
fn channels_are_saved_normalized() {
    let state = AppState::load(MemoryStore::default(), None);
    assert_eq!(state.channel(), "");
    for typed in ["@BS97", " bs97 ", "https://www.twitch.tv/BS97/"] {
        assert_eq!(state.set_channel(typed), Ok("bs97".into()));
    }
    let saved = state.store.saved.lock().unwrap().clone().unwrap();
    assert_eq!(saved.channel, "bs97");
}

#[test]
fn signing_in_adopts_the_streamers_channel_only_when_none_is_set() {
    let state = AppState::load(MemoryStore::default(), None);
    state.adopt_channel("BS97").unwrap();
    assert_eq!(state.channel(), "bs97");
    state.adopt_channel("someone_else").unwrap();
    assert_eq!(state.channel(), "bs97");
}

#[test]
fn the_settings_column_cannot_change_channel_or_language_and_is_normalized() {
    let state = AppState::load(MemoryStore::default(), None);
    state.set_channel("bs97").unwrap();
    state.set_language(Some(Language::Es)).unwrap();

    let edited = Settings {
        channel: "someone_else".into(),
        language: Some(Language::En),
        prizes: 500,
        keyword: "  ".into(),
        subs_only: true,
        ..state.giveaway_settings()
    };
    let saved = state.save_giveaway_settings(edited).unwrap();
    assert_eq!(saved.channel, "bs97");
    assert_eq!(saved.language, Some(Language::Es));
    assert_eq!(saved.prizes, sorteo_core::settings::MAX_PRIZES);
    assert_eq!(saved.keyword, sorteo_core::settings::DEFAULT_KEYWORD);
    assert!(saved.subs_only);
    assert_eq!(state.giveaway_settings(), saved);
    assert_eq!(*state.store.saved.lock().unwrap(), Some(saved));
}

#[test]
fn blocking_adds_valid_names_sorted_and_reports_the_rest() {
    let store = MemoryStore {
        start_blacklist: vec!["nightbot".into()],
        ..MemoryStore::default()
    };
    let state = AppState::load(store, None);
    let invalid = state.block("@Zeta, alfa; not-valid nightbot").unwrap();
    assert_eq!(invalid, ["not-valid"]);
    assert_eq!(state.blacklist(), ["alfa", "nightbot", "zeta"]);
    let saved = state.store.saved_blacklist.lock().unwrap().clone().unwrap();
    assert_eq!(saved, state.blacklist());
}

#[test]
fn unblocking_and_restoring_the_known_bots() {
    let state = AppState::load(MemoryStore::default(), None);
    state.block("ana nightbot").unwrap();
    state.unblock(&["nightbot".into()]).unwrap();
    assert_eq!(state.blacklist(), ["ana"]);
    state.restore_bots().unwrap();
    let list = state.blacklist();
    assert!(list.contains(&"nightbot".to_owned()) && list.contains(&"ana".to_owned()));
    assert_eq!(list.len(), sorteo_core::rules::DEFAULT_BOTS.len() + 1);
}

#[test]
fn history_comes_newest_first() {
    let entry = |at| HistoryEntry {
        at,
        ..HistoryEntry::default()
    };
    let store = MemoryStore {
        history: vec![entry(1), entry(3), entry(2)],
        ..MemoryStore::default()
    };
    let state = AppState::load(store, None);
    let order: Vec<_> = state.history().iter().map(|e| e.at).collect();
    assert_eq!(order, [3, 2, 1]);
}

#[test]
fn hand_added_people_are_saved() {
    let state = AppState::load(MemoryStore::default(), None);
    assert_eq!(
        state.add_manual("ana, @Beto, válido"),
        Ok((2, vec!["válido".into()]))
    );
    let saved = state.store.saved_manual.lock().unwrap().clone().unwrap();
    let logins: Vec<_> = saved.iter().map(|m| m.login.as_str()).collect();
    assert_eq!(logins, ["ana", "beto"]);

    state.remove_manual("ana").unwrap();
    let saved = state.store.saved_manual.lock().unwrap().clone().unwrap();
    assert_eq!(saved.len(), 1);
}

#[test]
fn a_new_keyword_makes_everyone_type_it_again() {
    let state = AppState::load(MemoryStore::default(), None);
    state.add_manual("ana").unwrap();
    state.with_giveaway(|g| g.users.get_mut("ana").unwrap().keyword_at = 5);

    let same = state.giveaway_settings();
    state.save_giveaway_settings(same.clone()).unwrap();
    assert_eq!(state.with_giveaway(|g| g.users["ana"].keyword_at), 5);

    state
        .save_giveaway_settings(Settings {
            keyword: "!rifa".into(),
            ..same
        })
        .unwrap();
    assert_eq!(state.with_giveaway(|g| g.users["ana"].keyword_at), 0);
    assert_eq!(state.giveaway_settings().keyword, "!rifa");
}

#[test]
fn finishing_a_round_saves_the_history() {
    let state = AppState::load(MemoryStore::default(), None);
    state.add_manual("ana").unwrap();

    let ((), saved) = state.play(|g| g.begin_draw().map(|_| ())).unwrap();
    assert_eq!(saved, None);
    state.play(|g| g.reveal().map(|_| ())).unwrap();
    assert!(state.store.saved_history.lock().unwrap().is_none());

    state.play(Giveaway::new_round).unwrap();
    let history = state.store.saved_history.lock().unwrap().clone().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].items[0].display, "ana");
}

#[test]
fn a_refused_command_saves_nothing() {
    let state = AppState::load(MemoryStore::default(), None);
    assert_eq!(
        state.play(|g| g.reveal().map(|_| ())).map(|_| ()),
        Err(CommandError::NoDrawPending)
    );
}

#[test]
fn the_theme_choice_is_saved() {
    let state = AppState::load(MemoryStore::default(), None);
    assert_eq!(state.theme(), None);
    state.set_theme(Some(Theme::Light)).unwrap();
    assert_eq!(state.theme(), Some(Theme::Light));
    let saved = state.store.saved.lock().unwrap().clone().unwrap();
    assert_eq!(saved.theme, Some(Theme::Light));
}

#[test]
fn the_streamloots_page_follows_the_channel_until_one_is_typed() {
    let state = AppState::load(MemoryStore::default(), None);
    state.set_channel("BS97").unwrap();
    assert_eq!(state.streamloots_page(), "bs97");
    assert_eq!(
        state
            .set_streamloots_page("https://www.streamloots.com/OtroNombre/")
            .unwrap(),
        "otronombre"
    );
    assert_eq!(state.set_streamloots_page("  ").unwrap(), "bs97");
}

#[test]
fn saving_giveaway_settings_keeps_the_choices_made_elsewhere() {
    let state = AppState::load(MemoryStore::default(), None);
    let loaded_earlier = state.giveaway_settings();
    state.set_theme(Some(Theme::Dark)).unwrap();
    state.set_streamloots_page("cofres").unwrap();
    let saved = state.save_giveaway_settings(loaded_earlier).unwrap();
    assert_eq!(saved.theme, Some(Theme::Dark));
    assert_eq!(saved.streamloots, "cofres");
}
