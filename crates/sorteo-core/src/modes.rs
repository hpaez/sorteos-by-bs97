//! Prize distribution modes: who gets which prize, given the eligible entrants.
//!
//! [`draw`] is a pure function of the entrants, the settings and a [`RandomSource`]; it does
//! not touch round state, so it is easy to test and reuse for rerolls.

use crate::models::{ChatUser, DrawResult, PrizeLabel};
use crate::random::{RandomSource, pick_weighted, shuffle};
use crate::settings::{DistMode, MAX_PRIZES, Settings};

/// Someone who can win, with their tickets.
#[derive(Debug, Clone, Copy)]
pub struct Entrant<'a> {
    pub user: &'a ChatUser,
    pub tickets: u32,
}

/// Why a draw produced nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawError {
    /// Nobody meets the rules right now.
    NoEligibleEntrants,
}

/// Fewer prizes were given than requested because there weren't enough distinct people.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortfall {
    pub awarded: usize,
    pub requested: usize,
}

/// Results of one draw, one per prize awarded, in prize order.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub results: Vec<DrawResult>,
    pub shortfall: Option<Shortfall>,
}

/// Labels for every prize: the streamer's names first, then numbered ones.
#[must_use]
pub fn prize_labels(settings: &Settings) -> Vec<PrizeLabel> {
    let names = settings.custom_prize_names();
    (1..=settings.prizes.clamp(1, MAX_PRIZES))
        .map(|n| match names.get(n as usize - 1) {
            Some(name) => PrizeLabel::Named(name.clone()),
            None => PrizeLabel::Numbered(n),
        })
        .collect()
}

/// Builds a result for `user`; `at` stays 0 until the round reveals it.
#[must_use]
pub fn result_for(prize: PrizeLabel, user: &ChatUser, chance: f64) -> DrawResult {
    DrawResult {
        prize,
        login: user.login.clone(),
        display: user.display.clone(),
        color: user.color.clone(),
        chance,
        ..DrawResult::default()
    }
}

/// Draws every prize under the configured mode.
///
/// # Errors
///
/// [`DrawError::NoEligibleEntrants`] when `entrants` is empty or nobody has tickets.
pub fn draw(
    entrants: &[Entrant<'_>],
    settings: &Settings,
    rng: &mut dyn RandomSource,
) -> Result<Outcome, DrawError> {
    let entrants: Vec<Entrant<'_>> = entrants.iter().copied().filter(|e| e.tickets > 0).collect();
    if entrants.is_empty() {
        return Err(DrawError::NoEligibleEntrants);
    }
    let labels = prize_labels(settings);
    let outcome = match settings.dist {
        DistMode::Single => single(&entrants, labels, rng),
        DistMode::Even => even(&entrants, labels, rng),
        DistMode::Chaotic => chaotic(&entrants, labels, rng),
        DistMode::Normal | DistMode::Biased => distinct(entrants, labels, rng),
    };
    Ok(outcome)
}

fn weights(entrants: &[Entrant<'_>]) -> Vec<u32> {
    entrants.iter().map(|e| e.tickets).collect()
}

fn share(entrants: &[Entrant<'_>], i: usize) -> f64 {
    let total: f64 = entrants.iter().map(|e| f64::from(e.tickets)).sum();
    f64::from(entrants[i].tickets) / total
}

fn pick(entrants: &[Entrant<'_>], rng: &mut dyn RandomSource) -> usize {
    pick_weighted(rng, &weights(entrants)).expect("entrants with tickets were checked by draw")
}

/// One person takes every prize.
fn single(
    entrants: &[Entrant<'_>],
    labels: Vec<PrizeLabel>,
    rng: &mut dyn RandomSource,
) -> Outcome {
    let i = pick(entrants, rng);
    let chance = share(entrants, i);
    let results = labels
        .into_iter()
        .map(|l| result_for(l, entrants[i].user, chance))
        .collect();
    Outcome {
        results,
        shortfall: None,
    }
}

/// Shuffle people and deal prizes like cards: nobody gets more than one prize above anyone else,
/// and who gets the extra ones is random.
fn even(entrants: &[Entrant<'_>], labels: Vec<PrizeLabel>, rng: &mut dyn RandomSource) -> Outcome {
    let mut people: Vec<&ChatUser> = entrants.iter().map(|e| e.user).collect();
    shuffle(rng, &mut people);
    let chance = (f64::from(u32::try_from(labels.len()).unwrap_or(u32::MAX))
        / f64::from(u32::try_from(people.len()).unwrap_or(u32::MAX)))
    .min(1.0);
    let results = labels
        .into_iter()
        .enumerate()
        .map(|(i, l)| result_for(l, people[i % people.len()], chance))
        .collect();
    Outcome {
        results,
        shortfall: None,
    }
}

/// Every prize drawn on its own; the same person can win several.
fn chaotic(
    entrants: &[Entrant<'_>],
    labels: Vec<PrizeLabel>,
    rng: &mut dyn RandomSource,
) -> Outcome {
    let results = labels
        .into_iter()
        .map(|l| {
            let i = pick(entrants, rng);
            result_for(l, entrants[i].user, share(entrants, i))
        })
        .collect();
    Outcome {
        results,
        shortfall: None,
    }
}

/// Each prize to a different person, drawn by tickets among those who haven't won yet.
fn distinct(
    mut entrants: Vec<Entrant<'_>>,
    labels: Vec<PrizeLabel>,
    rng: &mut dyn RandomSource,
) -> Outcome {
    let requested = labels.len();
    let mut results = Vec::with_capacity(requested);
    for label in labels {
        if entrants.is_empty() {
            break;
        }
        let i = pick(&entrants, rng);
        results.push(result_for(label, entrants[i].user, share(&entrants, i)));
        entrants.swap_remove(i);
    }
    let shortfall = (results.len() < requested).then_some(Shortfall {
        awarded: results.len(),
        requested,
    });
    Outcome { results, shortfall }
}

#[cfg(test)]
#[path = "modes_tests.rs"]
mod tests;
