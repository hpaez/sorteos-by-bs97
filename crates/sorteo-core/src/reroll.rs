//! Rerolling one winner (for example, they didn't reply) while keeping the mode's promise.
//!
//! Like [`crate::modes::draw`], this is pure: it gets the entrants, the current results and a
//! [`RandomSource`], and returns replacement results for the round to apply.

use std::collections::HashMap;

use crate::models::{ChatUser, DrawResult};
use crate::modes::{Entrant, result_for};
use crate::random::{RandomSource, pick_weighted};
use crate::settings::DistMode;

/// Why a reroll can't happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RerollError {
    /// That person holds no prize in this round.
    NotAWinner,
    /// Nobody else is eligible.
    NoOtherEntrants,
    /// Distinct-winner modes: fewer people who haven't won than prizes to hand out.
    NotEnoughEntrants { available: usize, needed: usize },
}

/// Replacement results, keyed by their index in the current results.
pub type Replacements = Vec<(usize, DrawResult)>;

/// Draws new winners for every prize `login` holds in `results`.
///
/// `login` and anyone this prize already replaced are never drawn again. Single gives all
/// the prizes to one new person; Even keeps the split fair among everyone else; Chaotic draws
/// each prize on its own; Normal and Biased keep winners distinct.
///
/// # Errors
///
/// See [`RerollError`].
pub fn reroll(
    login: &str,
    results: &[DrawResult],
    entrants: &[Entrant<'_>],
    dist: DistMode,
    rng: &mut dyn RandomSource,
) -> Result<Replacements, RerollError> {
    let held: Vec<usize> = (0..results.len())
        .filter(|&i| results[i].login == login)
        .collect();
    if held.is_empty() {
        return Err(RerollError::NotAWinner);
    }
    let mut excluded: Vec<String> = held
        .iter()
        .flat_map(|&i| results[i].excluded.iter().cloned())
        .collect();
    excluded.push(login.to_owned());
    excluded.sort_unstable();
    excluded.dedup();

    let pool: Vec<Entrant<'_>> = entrants
        .iter()
        .copied()
        .filter(|e| e.tickets > 0 && excluded.binary_search(&e.user.login).is_err())
        .collect();
    if pool.is_empty() {
        return Err(RerollError::NoOtherEntrants);
    }

    let picks: Vec<(usize, &ChatUser, f64)> = match dist {
        DistMode::Single => {
            let i = pick(&pool, rng);
            held.iter()
                .map(|&h| (h, pool[i].user, share(&pool, i)))
                .collect()
        }
        DistMode::Chaotic => held
            .iter()
            .map(|&h| {
                let i = pick(&pool, rng);
                (h, pool[i].user, share(&pool, i))
            })
            .collect(),
        DistMode::Even => even(&held, results, &pool, rng),
        DistMode::Normal | DistMode::Biased => distinct(&held, results, pool, rng)?,
    };

    Ok(picks
        .into_iter()
        .map(|(h, user, chance)| {
            let mut r = result_for(results[h].prize.clone(), user, chance);
            r.excluded.clone_from(&excluded);
            (h, r)
        })
        .collect())
}

/// Each prize goes to whoever has the fewest prizes at that moment; ties are broken at random.
fn even<'a>(
    held: &[usize],
    results: &[DrawResult],
    pool: &[Entrant<'a>],
    rng: &mut dyn RandomSource,
) -> Vec<(usize, &'a ChatUser, f64)> {
    let mut counts: HashMap<&str, usize> =
        pool.iter().map(|e| (e.user.login.as_str(), 0)).collect();
    for (i, r) in results.iter().enumerate() {
        if !held.contains(&i) {
            if let Some(c) = counts.get_mut(r.login.as_str()) {
                *c += 1;
            }
        }
    }
    let chance = (to_f64(results.len()) / to_f64(pool.len())).min(1.0);
    held.iter()
        .map(|&h| {
            let min = counts.values().copied().min().unwrap_or(0);
            let tied: Vec<&ChatUser> = pool
                .iter()
                .map(|e| e.user)
                .filter(|u| counts[u.login.as_str()] == min)
                .collect();
            let n = u32::try_from(tied.len()).unwrap_or(u32::MAX);
            let user = tied[rng.below(n) as usize];
            *counts.entry(user.login.as_str()).or_default() += 1;
            (h, user, chance)
        })
        .collect()
}

/// Distinct winners: only people who hold no other prize of this round can be drawn.
fn distinct<'a>(
    held: &[usize],
    results: &[DrawResult],
    pool: Vec<Entrant<'a>>,
    rng: &mut dyn RandomSource,
) -> Result<Vec<(usize, &'a ChatUser, f64)>, RerollError> {
    let mut available: Vec<Entrant<'a>> = pool
        .into_iter()
        .filter(|e| {
            !results
                .iter()
                .enumerate()
                .any(|(i, r)| !held.contains(&i) && r.login == e.user.login)
        })
        .collect();
    if available.len() < held.len() {
        return Err(RerollError::NotEnoughEntrants {
            available: available.len(),
            needed: held.len(),
        });
    }
    Ok(held
        .iter()
        .map(|&h| {
            let i = pick(&available, rng);
            let picked = (h, available[i].user, share(&available, i));
            available.swap_remove(i);
            picked
        })
        .collect())
}

fn pick(pool: &[Entrant<'_>], rng: &mut dyn RandomSource) -> usize {
    let weights: Vec<u32> = pool.iter().map(|e| e.tickets).collect();
    pick_weighted(rng, &weights).expect("the pool holds entrants with tickets")
}

fn share(pool: &[Entrant<'_>], i: usize) -> f64 {
    let total: f64 = pool.iter().map(|e| f64::from(e.tickets)).sum();
    f64::from(pool[i].tickets) / total
}

fn to_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

#[cfg(test)]
#[path = "reroll_tests.rs"]
mod tests;
