//! Read models for the winners panel and the chat announcement.
//!
//! Results are stored one per prize; people want to see one card per winner. Everything here
//! is a pure view over [`DrawResult`]s: the UI and the bot turn it into words through i18n.

use crate::models::{DrawResult, Millis, PrizeLabel};

/// One winner with all of their prizes together.
#[derive(Debug, Clone, PartialEq)]
pub struct WinnerGroup<'a> {
    pub login: &'a str,
    pub display: &'a str,
    pub color: &'a str,
    /// Prizes won.
    pub count: usize,
    /// Prizes the streamer named; numbered ones are left out of the text.
    pub named_prizes: Vec<&'a str>,
    /// Odds of the first prize they won.
    pub chance: f64,
    /// Earliest reveal of their prizes (0 = not revealed).
    pub at: Millis,
    /// Earliest reply in chat after a reveal (0 = none).
    pub responded_at: Millis,
    /// Their latest messages.
    pub chat: &'a [String],
    /// How many people this winner replaced through rerolls.
    pub rerolls: usize,
}

/// Groups results by person, in the order they were drawn.
#[must_use]
pub fn group(results: &[DrawResult]) -> Vec<WinnerGroup<'_>> {
    let mut groups: Vec<WinnerGroup<'_>> = Vec::new();
    for r in results {
        let i = if let Some(i) = groups.iter().position(|g| g.login == r.login) {
            i
        } else {
            groups.push(WinnerGroup {
                login: &r.login,
                display: &r.display,
                color: &r.color,
                count: 0,
                named_prizes: Vec::new(),
                chance: r.chance,
                at: 0,
                responded_at: 0,
                chat: &r.chat,
                rerolls: 0,
            });
            groups.len() - 1
        };
        let g = &mut groups[i];
        g.count += 1;
        if let PrizeLabel::Named(name) = &r.prize {
            g.named_prizes.push(name);
        }
        g.at = earliest(g.at, r.at);
        g.responded_at = earliest(g.responded_at, r.responded_at);
        if r.chat.len() > g.chat.len() {
            g.chat = &r.chat;
        }
        g.rerolls = g.rerolls.max(r.excluded.len());
    }
    groups
}

/// Groups ordered from most prizes to fewest; ties keep draw order.
#[must_use]
pub fn ranked(results: &[DrawResult]) -> Vec<WinnerGroup<'_>> {
    let mut groups = group(results);
    groups.sort_by_key(|g| std::cmp::Reverse(g.count));
    groups
}

/// The smaller of two timestamps where 0 means "not set".
fn earliest(current: Millis, candidate: Millis) -> Millis {
    match (current, candidate) {
        (0, c) | (c, 0) => c,
        (a, b) => a.min(b),
    }
}

/// Whether a winner answered in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// Not revealed yet.
    Hidden,
    /// Countdown running; `None` when there is no time limit.
    Waiting { seconds_left: Option<u32> },
    /// Replied within the limit (or there is none).
    Responded,
    /// Replied after the limit.
    Late,
    /// The limit passed without a reply: the streamer may reroll.
    NoResponse,
}

/// Reply status of a winner revealed at `at`, given the limit in seconds (0 = no limit).
#[must_use]
pub fn response(at: Millis, responded_at: Millis, respond_sec: u32, now: Millis) -> Response {
    if at == 0 {
        return Response::Hidden;
    }
    let deadline = (respond_sec > 0).then(|| at + Millis::from(respond_sec) * 1_000);
    if responded_at > 0 {
        return match deadline {
            Some(d) if responded_at > d => Response::Late,
            _ => Response::Responded,
        };
    }
    let Some(deadline) = deadline else {
        return Response::Waiting { seconds_left: None };
    };
    let left_ms = deadline - now;
    if left_ms <= 0 {
        return Response::NoResponse;
    }
    // Round up so the countdown shows 1 until the very end.
    let seconds = (left_ms + 999) / 1_000;
    Response::Waiting {
        seconds_left: Some(u32::try_from(seconds).unwrap_or(u32::MAX)),
    }
}

impl WinnerGroup<'_> {
    /// Reply status of this winner.
    #[must_use]
    pub fn response(&self, respond_sec: u32, now: Millis) -> Response {
        response(self.at, self.responded_at, respond_sec, now)
    }
}

#[cfg(test)]
#[path = "winners_tests.rs"]
mod tests;
