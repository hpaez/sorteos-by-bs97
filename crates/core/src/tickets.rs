//! Tickets per entrant and the odds shown next to each name.

use std::collections::{BTreeMap, HashMap};

use crate::models::{ChatUser, Millis};
use crate::settings::{DistMode, EntryMode, MAX_LUCK, MAX_PRIZES, Settings};

/// Biased mode gives one base ticket plus one per distinct minute of chat, up to this many extra.
pub const BIASED_MAX_EXTRA: u32 = 9;
/// Above this many DP states the exact odds fall back to an approximation.
const MAX_EXACT_STATES: usize = 50_000;

/// Distinct minutes with messages inside the period that counts: the activity window,
/// or since the keyword in keyword mode.
#[must_use]
pub fn active_minutes(user: &ChatUser, settings: &Settings, reference: Millis) -> u32 {
    let from = match settings.entry {
        EntryMode::Keyword if user.keyword_at > 0 => user.keyword_at / 60_000,
        EntryMode::Keyword => return 0,
        EntryMode::Active if settings.window_min > 0 => {
            (reference - Millis::from(settings.window_min) * 60_000) / 60_000
        }
        EntryMode::Active => i64::MIN,
    };
    u32::try_from(user.minutes.range(from..).count()).unwrap_or(u32::MAX)
}

/// Tickets for one entrant under the current mode and sub luck.
#[must_use]
pub fn tickets(user: &ChatUser, settings: &Settings, reference: Millis) -> u32 {
    if settings.dist == DistMode::Even {
        return 1; // Even split: everyone equal, sub luck ignored.
    }
    let luck = if user.sub {
        settings.luck.clamp(1, MAX_LUCK)
    } else {
        1
    };
    if settings.dist != DistMode::Biased {
        return luck;
    }
    (1 + active_minutes(user, settings, reference).min(BIASED_MAX_EXTRA)) * luck
}

/// Odds (0 to 1) that each entrant wins at least one prize, in the same order as `weights`.
#[must_use]
pub fn win_chances(settings: &Settings, weights: &[u32]) -> Vec<f64> {
    let n = weights.len();
    let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    if n == 0 || total == 0 {
        return vec![0.0; n];
    }
    let prizes = settings.prizes.clamp(1, MAX_PRIZES) as usize;
    let total: f64 = weights.iter().map(|&w| f64::from(w)).sum();
    let share = |w: u32| f64::from(w) / total;
    match settings.dist {
        DistMode::Single => weights.iter().map(|&w| share(w)).collect(),
        DistMode::Even => vec![(to_f64(prizes) / to_f64(n)).min(1.0); n],
        DistMode::Chaotic => {
            let k = i32::try_from(prizes).unwrap_or(i32::MAX);
            weights
                .iter()
                .map(|&w| 1.0 - (1.0 - share(w)).powi(k))
                .collect()
        }
        DistMode::Normal | DistMode::Biased => without_replacement(weights, prizes),
    }
}

/// Small counts (people, prizes) as `f64`.
fn to_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Distinct winners, each prize drawn by tickets among those who haven't won yet.
fn without_replacement(weights: &[u32], prizes: usize) -> Vec<f64> {
    let n = weights.len();
    if prizes >= n {
        return weights
            .iter()
            .map(|&w| if w > 0 { 1.0 } else { 0.0 })
            .collect();
    }
    // People with the same tickets have the same odds, so solve once per distinct weight.
    let mut groups: BTreeMap<u32, u32> = BTreeMap::new();
    for &w in weights {
        *groups.entry(w).or_default() += 1;
    }
    if groups.len() == 1 {
        return vec![to_f64(prizes) / to_f64(n); n];
    }
    let total: f64 = weights.iter().map(|&w| f64::from(w)).sum();
    let by_weight: HashMap<u32, f64> = groups
        .keys()
        .map(|&w| {
            let p = exact_odds(&groups, w, prizes).unwrap_or_else(|| {
                1.0 - (1.0 - f64::from(w) / total).powi(i32::try_from(prizes).unwrap_or(i32::MAX))
            });
            (w, p.min(1.0))
        })
        .collect();
    weights.iter().map(|w| by_weight[w]).collect()
}

/// Exact odds for one person of weight `target` by dynamic programming over how many people of
/// each other weight have won so far. `None` if the state space is too large.
fn exact_odds(groups: &BTreeMap<u32, u32>, target: u32, prizes: usize) -> Option<f64> {
    // Everyone else, grouped by weight; the target person is taken out of their group.
    let others: Vec<(f64, u32)> = groups
        .iter()
        .map(|(&w, &c)| (f64::from(w), if w == target { c - 1 } else { c }))
        .filter(|&(_, c)| c > 0)
        .collect();
    // Upper bound on the states the DP could visit; skip it outright when that is too many.
    let bound = others.iter().fold(1usize, |acc, &(_, c)| {
        acc.saturating_mul((c as usize).min(prizes) + 1)
    });
    if bound > MAX_EXACT_STATES {
        return None;
    }
    let mut memo: HashMap<Vec<u32>, f64> = HashMap::new();
    let survive = miss_all(
        &others,
        f64::from(target),
        &mut vec![0; others.len()],
        prizes,
        &mut memo,
    )?;
    Some(1.0 - survive)
}

/// Probability that the target is not drawn in the remaining `left` draws.
fn miss_all(
    others: &[(f64, u32)],
    target: f64,
    taken: &mut Vec<u32>,
    left: usize,
    memo: &mut HashMap<Vec<u32>, f64>,
) -> Option<f64> {
    if left == 0 {
        return Some(1.0);
    }
    if let Some(&p) = memo.get(taken.as_slice()) {
        return Some(p);
    }
    let remaining: f64 = others
        .iter()
        .zip(taken.iter())
        .map(|(&(w, c), &t)| w * f64::from(c - t))
        .sum::<f64>()
        + target;
    let mut p = 0.0;
    for g in 0..others.len() {
        let (w, c) = others[g];
        if taken[g] == c {
            continue;
        }
        let pick = w * f64::from(c - taken[g]) / remaining;
        taken[g] += 1;
        let rest = miss_all(others, target, taken, left - 1, memo);
        taken[g] -= 1;
        p += pick * rest?;
    }
    memo.insert(taken.clone(), p);
    Some(p)
}

#[cfg(test)]
#[path = "tickets_tests.rs"]
mod tests;
