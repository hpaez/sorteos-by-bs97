use std::rc::Rc;

use super::*;
use crate::clock::ManualClock;
use crate::random::OsRandom;
use crate::settings::EntryMode;

const T0: Millis = 1_800_000_000_000;

fn giveaway(settings: Settings) -> (Giveaway, Rc<ManualClock>) {
    let clock = Rc::new(ManualClock::at(T0));
    (
        Giveaway::new(settings, Box::new(Rc::clone(&clock)), Box::new(OsRandom)),
        clock,
    )
}

fn msg(login: &str, text: &str, at: Millis) -> ChatMessage {
    ChatMessage {
        login: login.into(),
        text: text.into(),
        received_at: at,
        ..ChatMessage::default()
    }
}

fn chat(g: &mut Giveaway, clock: &ManualClock, login: &str, text: &str) -> bool {
    g.on_chat(&msg(login, text, clock.now()))
}

#[test]
fn failed_draw_keeps_entries_open_and_retry_works() {
    // Bug 5: the C# app closed entries even when nobody was eligible.
    let (mut g, clock) = giveaway(Settings::default());
    assert_eq!(g.begin_draw().err(), Some(CommandError::NoEligibleEntrants));
    assert!(g.is_open());
    chat(&mut g, &clock, "ana", "hola");
    assert!(g.begin_draw().is_ok());
}

#[test]
fn round_commands_are_rejected_while_drawing() {
    // Bug 3: "New giveaway" or "Reopen" during the animation mixed rounds.
    let (mut g, clock) = giveaway(Settings::default());
    chat(&mut g, &clock, "ana", "hola");
    g.begin_draw().unwrap();
    assert_eq!(g.new_round(), Err(CommandError::DrawInProgress));
    assert_eq!(g.close_entries(), Err(CommandError::DrawInProgress));
    assert_eq!(g.reopen_entries(), Err(CommandError::DrawInProgress));
    assert_eq!(g.begin_draw().err(), Some(CommandError::DrawInProgress));
    assert_eq!(g.history, Vec::<HistoryEntry>::new());
    assert_eq!(g.reveal().unwrap().len(), 1);
    assert!(g.new_round().is_ok());
}

#[test]
fn a_failed_animation_can_be_cancelled_and_drawn_again() {
    // Bug 1: an error mid-animation left the draw button disabled for good.
    let (mut g, clock) = giveaway(Settings::default());
    chat(&mut g, &clock, "ana", "hola");
    g.begin_draw().unwrap();
    g.cancel_draw().unwrap();
    assert!(matches!(g.state(), RoundState::Closed { .. }));
    assert_eq!(g.results(), &[] as &[DrawResult]);
    assert!(g.begin_draw().is_ok());
    assert_eq!(g.cancel_draw(), Ok(()));
    assert_eq!(g.cancel_draw(), Err(CommandError::NoDrawPending));
    assert_eq!(g.reveal().err(), Some(CommandError::NoDrawPending));
}

#[test]
fn drawing_again_archives_the_revealed_round() {
    // Bug 4: "Draw again" dropped the previous winners from history and "already won".
    let (mut g, clock) = giveaway(Settings {
        exclude_prev: true,
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "hola");
    chat(&mut g, &clock, "beto", "hola");
    g.begin_draw().unwrap();
    let first = g.reveal().unwrap()[0].login.clone();
    g.begin_draw().unwrap();
    let second = g.reveal().unwrap()[0].login.clone();
    assert_eq!(g.history.len(), 1);
    assert!(g.previous_winners.contains(&first));
    assert_ne!(first, second, "the previous winner is excluded");
}

#[test]
fn replies_count_only_after_the_reveal_on_this_pcs_clock() {
    // Bug 2: replies were compared against Twitch's clock.
    let (mut g, clock) = giveaway(Settings::default());
    chat(&mut g, &clock, "ana", "hola");
    g.begin_draw().unwrap();
    clock.advance(1_000);
    g.reveal().unwrap();
    assert!(!g.on_chat(&msg("ana", "antes", T0 + 500)));
    let mut late = msg("ana", "aquí!", clock.now());
    late.sent_at = T0 - 60_000; // Twitch's clock far behind: ignored
    assert!(g.on_chat(&late));
    assert_eq!(g.results()[0].responded_at, clock.now());
    assert_eq!(g.results()[0].chat, vec!["aquí!"]);
    for i in 0..7 {
        chat(&mut g, &clock, "ana", &format!("m{i}"));
    }
    assert_eq!(g.results()[0].chat.len(), WINNER_CHAT_LIMIT);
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
fn new_keyword_resets_entries_and_new_round_archives() {
    let (mut g, clock) = giveaway(Settings {
        entry: EntryMode::Keyword,
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "!sorteo");
    g.change_keyword("  !gane ");
    assert_eq!(g.settings.keyword, "!gane");
    assert!(g.entrants().is_empty());
    chat(&mut g, &clock, "ana", "!gane");
    for _ in 0..(HISTORY_LIMIT + 3) {
        chat(&mut g, &clock, "ana", "!gane");
        g.begin_draw().unwrap();
        g.reveal().unwrap();
        g.new_round().unwrap();
        assert!(g.is_open() && g.results().is_empty());
    }
    assert_eq!(g.history.len(), HISTORY_LIMIT);
    assert!(g.previous_winners.contains("ana"));
}
