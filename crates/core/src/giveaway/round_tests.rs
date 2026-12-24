use super::super::tests::{T0, chat, giveaway, msg};
use super::*;
use crate::clock::Clock;
use crate::giveaway::WINNER_CHAT_LIMIT;
use crate::models::{DrawResult, HistoryEntry};
use crate::reroll::RerollError;
use crate::settings::{EntryMode, Settings};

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
fn new_round_archives_and_keeps_the_history_short() {
    let (mut g, clock) = giveaway(Settings {
        entry: EntryMode::Keyword,
        ..Settings::default()
    });
    for _ in 0..(HISTORY_LIMIT + 3) {
        chat(&mut g, &clock, "ana", "!sorteo");
        g.begin_draw().unwrap();
        g.reveal().unwrap();
        g.new_round().unwrap();
        assert!(g.is_open() && g.results().is_empty());
    }
    assert_eq!(g.history.len(), HISTORY_LIMIT);
    assert!(g.previous_winners.contains("ana"));
}

#[test]
fn reroll_replaces_a_silent_winner_with_a_fresh_countdown() {
    let (mut g, clock) = giveaway(Settings::default());
    chat(&mut g, &clock, "ana", "hola");
    chat(&mut g, &clock, "beto", "hola");
    g.begin_draw().unwrap();
    g.reveal().unwrap();
    let first = g.results()[0].login.clone();
    clock.advance(61_000);
    let names = g.reroll(&first).unwrap();
    assert_eq!(names.len(), 1);
    assert_ne!(g.results()[0].login, first);
    assert_eq!(g.results()[0].at, clock.now());
    let second = g.results()[0].login.clone();
    assert_eq!(
        g.reroll(&second),
        Err(CommandError::Reroll(RerollError::NoOtherEntrants))
    );
}

#[test]
fn a_giveaway_is_in_progress_from_closing_entries_to_the_next_round() {
    let (mut g, clock) = giveaway(Settings::default());
    chat(&mut g, &clock, "ana", "hola");
    assert!(!g.in_progress(), "chatting alone starts nothing");
    g.close_entries().unwrap();
    assert!(g.in_progress());
    g.begin_draw().unwrap();
    assert!(g.in_progress());
    g.reveal().unwrap();
    assert!(g.in_progress(), "winners still have to reply");
    g.new_round().unwrap();
    assert!(!g.in_progress());
}

#[test]
fn keyword_entries_count_as_a_giveaway_in_progress() {
    let (mut g, clock) = giveaway(Settings {
        entry: EntryMode::Keyword,
        keyword: "!raffle".into(),
        ..Settings::default()
    });
    chat(&mut g, &clock, "ana", "hola");
    assert!(!g.in_progress());
    chat(&mut g, &clock, "ana", "!raffle");
    assert!(g.in_progress());
}
