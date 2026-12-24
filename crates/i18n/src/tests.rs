use std::collections::BTreeSet;

use fluent_syntax::ast;
use sorteo_core::models::{DrawResult, PrizeLabel};
use sorteo_core::winners;

use super::*;

fn ids(source: &str) -> BTreeSet<String> {
    let resource = FluentResource::try_new(source.to_owned()).unwrap();
    resource
        .entries()
        .filter_map(|e| match e {
            ast::Entry::Message(m) => Some(m.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

fn result(login: &str, display: &str, prize: PrizeLabel) -> DrawResult {
    DrawResult {
        prize,
        login: login.into(),
        display: display.into(),
        ..DrawResult::default()
    }
}

#[test]
fn both_languages_have_the_same_messages() {
    assert_eq!(ids(EN), ids(ES));
    assert!(ids(EN).len() > 20);
}

#[test]
fn language_follows_the_choice_then_the_system() {
    assert_eq!(
        pick_language(Some(Language::En), Some("es-CL")),
        Language::En
    );
    assert_eq!(pick_language(None, Some("es-CL")), Language::Es);
    assert_eq!(pick_language(None, Some("ES")), Language::Es);
    assert_eq!(pick_language(None, Some("pt-BR")), Language::En);
    assert_eq!(pick_language(None, None), Language::En);
}

#[test]
fn announcement_matches_the_csharp_copy_text() {
    let results = [
        result("beto", "Beto", PrizeLabel::Numbered(1)),
        result("ana", "Ana", PrizeLabel::Named("Skin".into())),
        result("ana", "Ana", PrizeLabel::Numbered(3)),
        result("ana", "Ana", PrizeLabel::Numbered(4)),
    ];
    let ranked = winners::ranked(&results);
    let es = Translator::new(Language::Es);
    assert_eq!(
        es.winners_announcement(&ranked),
        "🎉 Ganadores del sorteo: @Ana × 3 (Skin) | @Beto"
    );
    let en = Translator::new(Language::En);
    let one = winners::ranked(&results[..1]);
    assert_eq!(en.winners_announcement(&one), "🎉 Giveaway winner: @Beto");
    assert_eq!(en.winners_announcement(&[]), "");
}

#[test]
fn reply_status_pads_seconds_and_counts_rerolls() {
    let es = Translator::new(Language::Es);
    let waiting = Response::Waiting {
        seconds_left: Some(65),
    };
    assert_eq!(es.response(waiting, 0), "Debe escribir: 1:05");
    assert_eq!(
        es.response(Response::NoResponse, 2),
        "No respondió · puedes re-sortear   (re-sorteado 2)"
    );
    assert_eq!(es.response(Response::Hidden, 0), "");
}

#[test]
fn every_domain_value_has_words_in_both_languages() {
    let reasons = [
        Ineligible::Blacklisted,
        Ineligible::Banned,
        Ineligible::Streamer,
        Ineligible::Moderator,
        Ineligible::PreviousWinner,
        Ineligible::NotSubscriber,
        Ineligible::NoKeyword,
        Ineligible::Inactive,
        Ineligible::NoMessages,
        Ineligible::LeftChat,
        Ineligible::ChattedAfterClose,
    ];
    let commands = [
        CommandError::DrawInProgress,
        CommandError::EntriesAlreadyOpen,
        CommandError::EntriesNotOpen,
        CommandError::NoDrawPending,
        CommandError::NoEligibleEntrants,
        CommandError::Reroll(RerollError::NotAWinner),
        CommandError::Reroll(RerollError::NoOtherEntrants),
        CommandError::Reroll(RerollError::NotEnoughEntrants {
            available: 0,
            needed: 1,
        }),
    ];
    let responses = [
        Response::Waiting { seconds_left: None },
        Response::Responded,
        Response::Late,
    ];
    for t in [Translator::new(Language::En), Translator::new(Language::Es)] {
        let mut texts: Vec<String> = reasons.iter().map(|&r| t.ineligible(r, "!x")).collect();
        texts.extend(commands.iter().map(|&c| t.command_error(c)));
        texts.extend(responses.iter().map(|&r| t.response(r, 0)));
        for kind in [
            StoreErrorKind::Unreadable,
            StoreErrorKind::Corrupt,
            StoreErrorKind::Unwritable,
        ] {
            texts.push(t.store_error(StoreError {
                document: Document::History,
                kind,
            }));
        }
        texts.push(t.vault_error(VaultError::Unavailable));
        texts.push(t.vault_error(VaultError::Corrupt));
        for text in &texts {
            assert!(!text.is_empty() && !text.contains('{'), "{text}");
            assert!(!text.starts_with("error-") && !text.starts_with("ineligible-"));
        }
    }
    let es = Translator::new(Language::Es);
    assert_eq!(
        es.ineligible(Ineligible::NoKeyword, "!gane"),
        "No escribió !gane"
    );
    assert_eq!(
        es.reroll_error(RerollError::NotEnoughEntrants {
            available: 2,
            needed: 3
        }),
        "Solo quedan 2 participantes que no han ganado; faltan para 3 premios."
    );
}

#[test]
fn keyword_announcements_use_the_streamers_keyword() {
    let es = Translator::new(Language::Es);
    assert_eq!(
        es.keyword_opened(" !rifa "),
        "🎟️ ¡Sorteo abierto! Escribe !rifa en el chat para participar."
    );
    assert_eq!(es.keyword_closed(), "⏹️ Inscripciones cerradas. ¡Suerte!");
    let en = Translator::new(Language::En);
    assert_eq!(
        en.keyword_opened("!raffle"),
        "🎟️ Giveaway open! Type !raffle in chat to enter."
    );
}

#[test]
fn announce_errors_are_translated() {
    let en = Translator::new(Language::En);
    assert_eq!(
        en.announce_error(&AnnounceError::Dropped("AutoMod".into())),
        "Twitch held the bot's message: AutoMod"
    );
    let es = Translator::new(Language::Es);
    assert!(
        es.announce_error(&AnnounceError::NotAllowed)
            .starts_with("El bot no puede")
    );
}

#[test]
fn sign_in_errors_are_translated() {
    let es = Translator::new(Language::Es);
    assert!(es.sign_in_error(SignInError::Expired).contains("venció"));
    let en = Translator::new(Language::En);
    assert!(
        en.sign_in_error(SignInError::Network)
            .starts_with("Couldn't reach Twitch")
    );
}

#[test]
fn prizes_and_shortfalls_are_worded() {
    let es = Translator::new(Language::Es);
    assert_eq!(es.prize(&PrizeLabel::Numbered(3)), "Premio 3");
    assert_eq!(es.prize(&PrizeLabel::Named("Skin".into())), "Skin");
    let en = Translator::new(Language::En);
    let short = Shortfall {
        awarded: 2,
        requested: 5,
    };
    assert_eq!(
        en.shortfall(short),
        "Only 2 of 5 prizes could be given: not enough people take part."
    );
}

#[test]
fn log_messages_are_translated() {
    let es = Translator::new(Language::Es);
    assert!(es.no_error_log().starts_with("Todavía"));
    assert!(es.chat_failed("bs97", true).contains("bs97"));
    assert!(
        Translator::new(Language::En)
            .chat_failed("bs97", false)
            .contains("refused")
    );
}

fn chest_winner(display: &str, chests: u32) -> ChestWinner {
    ChestWinner {
        login: display.to_lowercase(),
        display: display.to_owned(),
        color: String::new(),
        chests,
        given: false,
    }
}

#[test]
fn chest_winners_fit_in_chat_lines_and_end_with_where_to_claim() {
    let text = Translator::new(Language::En);
    assert_eq!(text.chests_announcement(&[], "bs97"), Vec::<String>::new());
    let few = text.chests_announcement(&[chest_winner("Ana", 3), chest_winner("Beto", 1)], "bs97");
    assert_eq!(few[0], "🎁 Streamloots chests: @Ana × 3 | @Beto");
    assert!(few[1].contains("https://www.streamloots.com/bs97"));
    let many: Vec<ChestWinner> = (0..60)
        .map(|i| chest_winner(&format!("viewer_with_long_name{i:02}"), 2))
        .collect();
    let lines = Translator::new(Language::Es).chests_announcement(&many, "bs97");
    assert!(lines.len() > 3);
    assert!(lines.iter().all(|l| l.chars().count() <= 500));
    let named: usize = lines.iter().map(|l| l.matches('@').count()).sum();
    assert_eq!(named, 60);
}

#[test]
fn update_errors_are_translated() {
    let es = Translator::new(Language::Es);
    assert!(
        es.update_error(UpdateError::GiveawayInProgress)
            .starts_with("Hay un sorteo en curso")
    );
    let en = Translator::new(Language::En);
    for error in [UpdateError::Download, UpdateError::Install] {
        assert!(en.update_error(error).contains("new version"));
    }
}
