//! The chest giveaway as the window shows it: who won how many Streamloots chests, which ones
//! the streamer already gifted, and the chat lines that tell winners where to get them.
//!
//! Streamloots has no public API, so the streamer gifts each chest from its dashboard and ticks
//! it off here. The list lives until the app closes or the next chest draw.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use sorteo_core::chests::{ChestPool, ChestWinner};
use sorteo_i18n::{Translator, streamloots_url};

/// The last chest draw, kept while the app runs.
#[derive(Default)]
pub struct Chests {
    last: Mutex<Option<Drawn>>,
}

struct Drawn {
    pool: ChestPool,
    winners: Vec<ChestWinner>,
}

/// The window's view of the last chest draw.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChestRound {
    pool: ChestPool,
    /// Chests drawn in all.
    total: u32,
    /// Chests ticked off as gifted.
    given: u32,
    winners: Vec<ChestRow>,
    /// The streamer's Streamloots page.
    page_url: String,
    /// Chat lines to paste (or for the bot), in the window's language.
    message: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChestRow {
    login: String,
    display: String,
    color: String,
    chests: u32,
    given: bool,
}

impl Chests {
    /// Keeps a new draw in place of the last one.
    pub fn replace(&self, pool: ChestPool, winners: Vec<ChestWinner>) {
        *self.lock() = Some(Drawn { pool, winners });
    }

    /// Ticks a winner's chests off as gifted (or not). Unknown names are ignored.
    pub fn mark_given(&self, login: &str, given: bool) {
        if let Some(drawn) = self.lock().as_mut() {
            for w in drawn.winners.iter_mut().filter(|w| w.login == login) {
                w.given = given;
            }
        }
    }

    /// Forgets the last draw.
    pub fn clear(&self) {
        *self.lock() = None;
    }

    /// Whether some chests are still to be gifted.
    pub fn pending(&self) -> bool {
        self.lock()
            .as_ref()
            .is_some_and(|drawn| drawn.winners.iter().any(|w| !w.given))
    }

    /// The last draw, worded in `text`'s language; `None` before the first one.
    pub fn view(&self, text: &Translator, page: &str) -> Option<ChestRound> {
        let last = self.lock();
        let drawn = last.as_ref()?;
        let count = |only_given: bool| {
            drawn
                .winners
                .iter()
                .filter(|w| !only_given || w.given)
                .map(|w| w.chests)
                .sum()
        };
        Some(ChestRound {
            pool: drawn.pool,
            total: count(false),
            given: count(true),
            winners: drawn
                .winners
                .iter()
                .map(|w| ChestRow {
                    login: w.login.clone(),
                    display: w.display.clone(),
                    color: w.color.clone(),
                    chests: w.chests,
                    given: w.given,
                })
                .collect(),
            page_url: streamloots_url(page),
            message: text.chests_announcement(&drawn.winners, page),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Option<Drawn>> {
        // A panic while holding the lock leaves plain data behind; keep using it.
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use sorteo_core::settings::Language;

    use super::*;

    fn winner(login: &str, chests: u32) -> ChestWinner {
        ChestWinner {
            login: login.to_owned(),
            display: login.to_uppercase(),
            color: String::new(),
            chests,
            given: false,
        }
    }

    #[test]
    fn nothing_is_shown_before_a_draw() {
        let chests = Chests::default();
        assert!(
            chests
                .view(&Translator::new(Language::En), "bs97")
                .is_none()
        );
    }

    #[test]
    fn ticking_winners_off_counts_their_chests() {
        let chests = Chests::default();
        chests.replace(ChestPool::Subs, vec![winner("ana", 3), winner("beto", 2)]);
        chests.mark_given("ana", true);
        chests.mark_given("nobody", true);
        assert!(chests.pending(), "beto's are still to be gifted");
        let round = chests.view(&Translator::new(Language::En), "bs97").unwrap();
        assert_eq!((round.total, round.given), (5, 3));
        assert!(round.winners[0].given && !round.winners[1].given);
        assert_eq!(round.page_url, "https://www.streamloots.com/bs97");
        assert_eq!(round.message.len(), 2);

        chests.mark_given("ana", false);
        let round = chests.view(&Translator::new(Language::En), "bs97");
        assert_eq!(round.map(|r| r.given), Some(0));
        chests.clear();
        assert!(
            chests
                .view(&Translator::new(Language::En), "bs97")
                .is_none()
        );
    }
}
