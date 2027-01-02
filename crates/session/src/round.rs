//! The giveaway round as the window shows it: which phase it is in, who is in the drum and
//! who won, with every status already in words.

use serde::Serialize;
use sorteo_core::giveaway::{Giveaway, RoundState};
use sorteo_core::models::DrawResult;
use sorteo_core::models::Millis;
use sorteo_core::winners::{self, Response};
use sorteo_i18n::Translator;

/// Where the round stands; mirrors [`RoundState`] without its data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Open,
    Closed,
    Drawing,
    Revealed,
}

/// A winner's reply status, for colours and the reroll button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reply {
    Hidden,
    Waiting,
    Responded,
    Late,
    NoResponse,
}

impl From<Response> for Reply {
    fn from(response: Response) -> Self {
        match response {
            Response::Hidden => Self::Hidden,
            Response::Waiting { .. } => Self::Waiting,
            Response::Responded => Self::Responded,
            Response::Late => Self::Late,
            Response::NoResponse => Self::NoResponse,
        }
    }
}

/// One prize and the person who got it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Winner {
    pub prize: String,
    pub login: String,
    pub display: String,
    pub color: String,
    /// Chance they had of winning this prize, 0 to 1.
    pub chance: f64,
    pub reply: Reply,
    /// The reply status in words, with the countdown; empty while hidden.
    pub reply_text: String,
    /// Their latest messages since winning.
    pub chat: Vec<String>,
}

/// One winner's card: everything they won in this round, grouped.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub login: String,
    pub display: String,
    pub color: String,
    /// How many prizes they won.
    pub count: usize,
    /// The prizes the streamer named; numbered ones are left out.
    pub named_prizes: Vec<String>,
    /// Chance they had of winning their first prize, 0 to 1.
    pub chance: f64,
    pub reply: Reply,
    /// The reply status in words, with the countdown and how many people they replaced.
    pub reply_text: String,
    /// Their latest messages since winning.
    pub chat: Vec<String>,
}

/// Everything the giveaway screen needs.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub phase: Phase,
    /// Display names of the people taking part, for the drum animation.
    pub entrants: Vec<String>,
    /// While drawing: the pending winners (the drum lands on them). Afterwards: the winners.
    pub winners: Vec<Winner>,
    /// Revealed winners grouped by person, most prizes first; empty until revealed.
    pub cards: Vec<Card>,
    /// The "Copy for chat" line; empty until revealed.
    pub announcement: String,
    /// Something to tell the streamer, such as fewer prizes given than asked for.
    pub notice: Option<String>,
}

/// The round at moment `now`.
#[must_use]
pub fn view(g: &Giveaway, text: &Translator, now: Millis) -> Round {
    let respond_sec = g.settings.respond_sec;
    let winner = |r: &DrawResult| {
        let response = winners::response(r.at, r.responded_at, respond_sec, now);
        Winner {
            prize: text.prize(&r.prize),
            login: r.login.clone(),
            display: r.display.clone(),
            color: r.color.clone(),
            chance: r.chance,
            reply: response.into(),
            reply_text: text.response(response, r.excluded.len()),
            chat: r.chat.clone(),
        }
    };
    let (phase, results, notice) = match g.state() {
        RoundState::Open => (Phase::Open, g.results(), None),
        RoundState::Closed { .. } => (Phase::Closed, g.results(), None),
        RoundState::Drawing { pending, .. } => (
            Phase::Drawing,
            pending.results.as_slice(),
            pending.shortfall.map(|s| text.shortfall(s)),
        ),
        RoundState::Revealed { .. } => (Phase::Revealed, g.results(), None),
    };
    let mut entrants: Vec<String> = g
        .entrants()
        .iter()
        .map(|e| e.user.display.clone())
        .collect();
    entrants.sort_unstable_by_key(|d| d.to_lowercase());
    let revealed = phase == Phase::Revealed;
    let groups = if revealed {
        winners::ranked(g.results())
    } else {
        Vec::new()
    };
    let cards = groups
        .iter()
        .map(|w| {
            let response = w.response(respond_sec, now);
            Card {
                login: w.login.to_owned(),
                display: w.display.to_owned(),
                color: w.color.to_owned(),
                count: w.count,
                named_prizes: w.named_prizes.iter().map(|&p| p.to_owned()).collect(),
                chance: w.chance,
                reply: response.into(),
                reply_text: text.response(response, w.rerolls),
                chat: w.chat.to_vec(),
            }
        })
        .collect();
    Round {
        phase,
        entrants,
        winners: results.iter().map(winner).collect(),
        cards,
        announcement: text.winners_announcement(&winners::group(g.results())),
        notice,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    use sorteo_core::clock::Clock;
    use sorteo_core::models::ManualUser;
    use sorteo_core::random::OsRandom;
    use sorteo_core::settings::{Language, Settings};
    use sorteo_core::storage::SavedState;

    use super::*;

    struct ManualClock(AtomicI64);

    impl Clock for ManualClock {
        fn now(&self) -> Millis {
            self.0.load(Ordering::Relaxed)
        }
    }

    impl ManualClock {
        fn advance(&self, ms: Millis) {
            self.0.fetch_add(ms, Ordering::Relaxed);
        }
    }

    fn giveaway(clock: &Arc<ManualClock>) -> Giveaway {
        let manual = ["ana", "beto"]
            .map(|l| ManualUser {
                login: l.into(),
                display: l.to_uppercase(),
            })
            .to_vec();
        let saved = SavedState {
            settings: Settings {
                prizes: 1,
                respond_sec: 60,
                ..Settings::default()
            },
            manual,
            ..SavedState::default()
        };
        Giveaway::restore(saved, Box::new(Arc::clone(clock)), Box::new(OsRandom))
    }

    #[test]
    fn a_round_goes_from_open_to_revealed_with_a_countdown() {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let mut g = giveaway(&clock);
        let es = Translator::new(Language::Es);

        let open = view(&g, &es, clock.now());
        assert_eq!(open.phase, Phase::Open);
        assert_eq!(open.entrants, ["ANA", "BETO"]);

        g.begin_draw().unwrap();
        let drawing = view(&g, &es, clock.now());
        assert_eq!(drawing.phase, Phase::Drawing);
        assert_eq!(drawing.winners.len(), 1);
        assert_eq!(drawing.winners[0].reply, Reply::Hidden);
        assert_eq!(drawing.winners[0].prize, "Premio 1");

        g.reveal().unwrap();
        clock.advance(15_000);
        let revealed = view(&g, &es, clock.now());
        assert_eq!(revealed.phase, Phase::Revealed);
        assert_eq!(revealed.winners[0].reply, Reply::Waiting);
        assert_eq!(
            revealed.winners[0].reply_text,
            es.response(
                Response::Waiting {
                    seconds_left: Some(45)
                },
                0
            )
        );
    }
}
