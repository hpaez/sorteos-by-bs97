use std::sync::Arc;

use super::*;
use crate::clock::ManualClock;
use crate::random::OsRandom;
use crate::settings::EntryMode;

pub(super) const T0: Millis = 1_800_000_000_000;

pub(super) fn giveaway(settings: Settings) -> (Giveaway, Arc<ManualClock>) {
    let clock = Arc::new(ManualClock::at(T0));
    (
        Giveaway::new(settings, Box::new(Arc::clone(&clock)), Box::new(OsRandom)),
        clock,
    )
}

pub(super) fn msg(login: &str, text: &str, at: Millis) -> ChatMessage {
    ChatMessage {
        login: login.into(),
        text: text.into(),
        received_at: at,
        ..ChatMessage::default()
    }
}

pub(super) fn chat(g: &mut Giveaway, clock: &ManualClock, login: &str, text: &str) -> bool {
    g.on_chat(&msg(login, text, clock.now()))
}

#[test]
fn closing_freezes_the_list() {
    let (mut g, clock) = giveaway(Settings {
        entry: EntryMode::Keyword,
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "!SORTEO");
    g.close_entries().unwrap();
    assert_eq!(g.close_entries(), Err(CommandError::EntriesNotOpen));
    clock.advance(60_000);
    chat(&mut g, &clock, "beto", "!sorteo");
    assert_eq!(g.import_viewers([("carla", "Carla")]), 0);
    let names: Vec<_> = g.entrants().iter().map(|e| e.user.login.clone()).collect();
    assert_eq!(names, vec!["ana"]);
    assert_eq!(g.eligibility(&g.users["beto"]), Err(Ineligible::NoKeyword));
    g.reopen_entries().unwrap();
    assert_eq!(g.reopen_entries(), Err(CommandError::EntriesAlreadyOpen));
}

#[test]
fn subscribing_after_closing_counts_from_the_next_opening() {
    let (mut g, clock) = giveaway(Settings {
        subs_only: true,
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "hola");
    g.close_entries().unwrap();
    let mut m = msg("ana", "just subscribed", clock.now());
    m.badges.insert("subscriber".into());
    g.on_chat(&m);
    assert_eq!(
        g.eligibility(&g.users["ana"]),
        Err(Ineligible::NotSubscriber)
    );
    g.reopen_entries().unwrap();
    assert_eq!(g.eligibility(&g.users["ana"]), Ok(()));
    // Losing the badge doesn't take anyone off a frozen list either.
    g.begin_draw().unwrap();
    chat(&mut g, &clock, "ana", "bye");
    g.reveal().unwrap();
    assert!(g.users["ana"].sub);
    g.new_round().unwrap();
    assert!(!g.users["ana"].sub);
}

#[test]
fn intake_tracks_badges_owner_and_manual_entries() {
    let (mut g, clock) = giveaway(Settings {
        channel: "bassote97".into(),
        ..Settings::default()
    });
    let mut m = msg("pixel", "hola", clock.now());
    m.badges.insert("subscriber".into());
    m.display = "PixelRata".into();
    g.on_chat(&m);
    chat(&mut g, &clock, "bassote97", "hola");
    assert!(g.users["pixel"].sub && g.users["pixel"].display == "PixelRata");
    assert!(g.users["bassote97"].owner);
    assert_eq!(
        g.add_manual("@Lurker, x-y, pixel"),
        (2, vec!["x-y".to_owned()])
    );
    g.remove_manual("lurker");
    assert!(!g.users.contains_key("lurker"));
    g.remove_manual("pixel");
    assert!(g.users.contains_key("pixel") && !g.users["pixel"].manual);
    assert_eq!(g.import_viewers([("mira", "Mira"), ("no vale", "")]), 1);
    g.add_manual("lurker");
    g.clear_chat_users();
    assert_eq!(g.users.keys().collect::<Vec<_>>(), vec!["lurker"]);
}

#[test]
fn new_keyword_resets_entries() {
    let (mut g, clock) = giveaway(Settings {
        entry: EntryMode::Keyword,
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "!sorteo");
    g.change_keyword("  !gane ");
    assert_eq!(g.settings.keyword, "!gane");
    assert!(g.entrants().is_empty());
    chat(&mut g, &clock, "ana", "!gane");
    assert_eq!(g.entrants().len(), 1);
}

#[test]
fn restore_brings_back_lists_manual_people_and_earlier_winners() {
    use crate::models::{HistoryItem, ManualUser};
    use crate::storage::SavedState;

    let saved = SavedState {
        settings: Settings::default(),
        blacklist: vec!["nightbot".into()],
        manual: vec![
            ManualUser {
                login: "ana".into(),
                display: "Ana".into(),
            },
            ManualUser {
                login: "Not Valid".into(),
                display: String::new(),
            },
        ],
        history: vec![HistoryEntry {
            at: T0,
            channel: "bs97".into(),
            items: vec![
                HistoryItem {
                    display: "Beto".into(),
                    ..HistoryItem::default()
                },
                HistoryItem {
                    display: "安娜".into(),
                    login: "ana_cn".into(),
                    ..HistoryItem::default()
                },
            ],
        }],
    };
    let g = Giveaway::restore(saved, Box::new(ManualClock::at(T0)), Box::new(OsRandom));
    assert!(g.blacklist.contains("nightbot"));
    assert!(g.previous_winners.contains("beto"));
    assert!(g.previous_winners.contains("ana_cn"));
    assert_eq!(g.history.len(), 1);
    assert_eq!(
        g.manual_users(),
        [ManualUser {
            login: "ana".into(),
            display: "Ana".into()
        }]
    );
    assert!(g.users["ana"].manual);
}
