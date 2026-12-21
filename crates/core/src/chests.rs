//! Chest giveaways: hand out a number of Streamloots chests among the people taking part.
//! Every chest is drawn on its own by tickets, so one person can win several. The round of the
//! main giveaway is not touched.
//!
//! Streamloots has no public API, so the chests are gifted by hand from its dashboard; the
//! app keeps the list and remembers which ones were given.

use serde::{Deserialize, Serialize};

use crate::modes::{DrawError, Entrant};
use crate::random::{RandomSource, pick_weighted};

/// Most chests in one draw.
pub const MAX_CHESTS: u32 = 500;

/// Who can win chests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChestPool {
    /// Everyone taking part under the giveaway rules (chat, hand-added, viewers).
    #[default]
    Everyone,
    /// Only subscribers among them.
    Subs,
}

/// One winner and how many chests they get.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestWinner {
    pub login: String,
    pub display: String,
    pub color: String,
    pub chests: u32,
    /// The streamer marked the chests as gifted on Streamloots.
    pub given: bool,
}

/// Draws `chests` chests (clamped to 1..=[`MAX_CHESTS`]) among `entrants` in `pool`.
/// Winners come most chests first, then by name.
///
/// # Errors
///
/// [`DrawError::NoEligibleEntrants`] when nobody in the pool has tickets.
pub fn draw(
    entrants: &[Entrant<'_>],
    pool: ChestPool,
    chests: u32,
    rng: &mut dyn RandomSource,
) -> Result<Vec<ChestWinner>, DrawError> {
    let entrants: Vec<&Entrant<'_>> = entrants
        .iter()
        .filter(|e| e.tickets > 0 && (pool == ChestPool::Everyone || e.user.sub))
        .collect();
    let weights: Vec<u32> = entrants.iter().map(|e| e.tickets).collect();
    let mut counts = vec![0u32; entrants.len()];
    for _ in 0..chests.clamp(1, MAX_CHESTS) {
        let i = pick_weighted(rng, &weights).ok_or(DrawError::NoEligibleEntrants)?;
        counts[i] += 1;
    }
    let mut winners: Vec<ChestWinner> = entrants
        .iter()
        .zip(counts)
        .filter(|&(_, n)| n > 0)
        .map(|(e, chests)| ChestWinner {
            login: e.user.login.clone(),
            display: e.user.display.clone(),
            color: e.user.color.clone(),
            chests,
            given: false,
        })
        .collect();
    winners.sort_by(|a, b| {
        b.chests
            .cmp(&a.chests)
            .then_with(|| a.display.to_lowercase().cmp(&b.display.to_lowercase()))
    });
    Ok(winners)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ChatUser;
    use crate::random::FixedRandom;

    fn user(login: &str, sub: bool) -> ChatUser {
        ChatUser {
            sub,
            ..ChatUser::new(login, &login.to_uppercase())
        }
    }

    #[test]
    fn chests_add_up_and_people_can_win_several() {
        let (ana, beto) = (user("ana", false), user("beto", true));
        let entrants = [
            Entrant {
                user: &ana,
                tickets: 1,
            },
            Entrant {
                user: &beto,
                tickets: 1,
            },
        ];
        // Ticket 0 is Ana's, ticket 1 Beto's.
        let mut rng = FixedRandom::new(&[0, 1, 0, 0, 1]);
        let winners = draw(&entrants, ChestPool::Everyone, 5, &mut rng).unwrap();
        let summary: Vec<_> = winners
            .iter()
            .map(|w| (w.login.as_str(), w.chests))
            .collect();
        assert_eq!(summary, [("ana", 3), ("beto", 2)]);
        assert!(winners.iter().all(|w| !w.given));
    }

    #[test]
    fn the_subs_pool_leaves_others_out() {
        let (ana, beto) = (user("ana", false), user("beto", true));
        let entrants = [
            Entrant {
                user: &ana,
                tickets: 5,
            },
            Entrant {
                user: &beto,
                tickets: 1,
            },
        ];
        let mut rng = FixedRandom::new(&[0]);
        let winners = draw(&entrants, ChestPool::Subs, 3, &mut rng).unwrap();
        assert_eq!(winners.len(), 1);
        assert_eq!((winners[0].login.as_str(), winners[0].chests), ("beto", 3));
    }

    #[test]
    fn an_empty_pool_is_an_error_and_counts_are_clamped() {
        let ana = user("ana", false);
        let entrants = [Entrant {
            user: &ana,
            tickets: 1,
        }];
        let mut rng = FixedRandom::new(&[0]);
        assert_eq!(
            draw(&entrants, ChestPool::Subs, 2, &mut rng),
            Err(DrawError::NoEligibleEntrants)
        );
        let winners = draw(&entrants, ChestPool::Everyone, 0, &mut rng).unwrap();
        assert_eq!(winners[0].chests, 1);
    }
}
