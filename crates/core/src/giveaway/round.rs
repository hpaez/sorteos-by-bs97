//! Drawing commands of the round state machine: draw, reveal, cancel and start over.

use super::{CommandError, Giveaway, RoundState, collect_entrants};
use crate::models::{DrawResult, HistoryEntry, HistoryItem, PrizeLabel};
use crate::modes::{self, Outcome};
use crate::reroll;
use crate::rules::EntryContext;

/// Finished rounds kept in the history.
pub const HISTORY_LIMIT: usize = 20;

impl Giveaway {
    /// Picks winners and enters `Drawing`. Drawing again after a reveal first archives the
    /// revealed round (bug 4). A failed draw changes nothing, so entries stay open (bug 5).
    ///
    /// # Errors
    ///
    /// `DrawInProgress` if a draw is already pending; `NoEligibleEntrants` if nobody qualifies.
    pub fn begin_draw(&mut self) -> Result<&Outcome, CommandError> {
        self.ensure_not_drawing()?;
        let closed_at = self.reference();
        // Winners being replaced count as previous winners for this draw.
        let mut previous = self.previous_winners.clone();
        previous.extend(self.results.iter().map(|r| r.login.clone()));
        let ctx = EntryContext {
            settings: &self.settings,
            blacklist: &self.blacklist,
            previous_winners: &previous,
            open: self.state == RoundState::Open,
            reference: closed_at,
        };
        let entrants = collect_entrants(&self.users, &ctx);
        let outcome = modes::draw(&entrants, &self.settings, self.rng.as_mut())?;
        if matches!(self.state, RoundState::Revealed { .. }) {
            self.archive();
        }
        self.state = RoundState::Drawing {
            closed_at,
            pending: outcome,
        };
        match &self.state {
            RoundState::Drawing { pending, .. } => Ok(pending),
            _ => unreachable!("state was just set to Drawing"),
        }
    }

    /// Shows the pending winners and starts their reply countdown.
    ///
    /// # Errors
    ///
    /// `NoDrawPending` unless a draw is in progress.
    pub fn reveal(&mut self) -> Result<&[DrawResult], CommandError> {
        let RoundState::Drawing { closed_at, .. } = self.state else {
            return Err(CommandError::NoDrawPending);
        };
        let RoundState::Drawing { pending, .. } =
            std::mem::replace(&mut self.state, RoundState::Revealed { closed_at })
        else {
            unreachable!("checked above")
        };
        let now = self.clock.now();
        self.results = pending.results;
        for r in &mut self.results {
            r.at = now;
        }
        Ok(&self.results)
    }

    /// Drops a pending draw (for example, the animation failed) and returns to the frozen list,
    /// so the streamer can simply draw again (bug 1).
    ///
    /// # Errors
    ///
    /// `NoDrawPending` unless a draw is in progress.
    pub fn cancel_draw(&mut self) -> Result<(), CommandError> {
        let RoundState::Drawing { closed_at, .. } = self.state else {
            return Err(CommandError::NoDrawPending);
        };
        self.state = if self.results.is_empty() {
            RoundState::Closed { closed_at }
        } else {
            RoundState::Revealed { closed_at }
        };
        Ok(())
    }

    /// Draws someone else for every prize `login` won (for example, they didn't reply).
    /// Returns the display names of the new winners.
    ///
    /// # Errors
    ///
    /// `DrawInProgress` while a draw is pending, or [`CommandError::Reroll`] when nobody fits.
    pub fn reroll(&mut self, login: &str) -> Result<Vec<String>, CommandError> {
        self.ensure_not_drawing()?;
        let entrants = collect_entrants(&self.users, &self.context());
        let replacements = reroll::reroll(
            login,
            &self.results,
            &entrants,
            self.settings.dist,
            self.rng.as_mut(),
        )?;
        let now = self.clock.now();
        let mut names: Vec<String> = Vec::new();
        for (i, mut r) in replacements {
            r.at = now;
            if !names.contains(&r.display) {
                names.push(r.display.clone());
            }
            self.results[i] = r;
        }
        Ok(names)
    }

    /// Archives the round and opens a new one.
    ///
    /// # Errors
    ///
    /// `DrawInProgress` while a draw is pending (bug 3).
    pub fn new_round(&mut self) -> Result<(), CommandError> {
        self.ensure_not_drawing()?;
        self.archive();
        for u in self.users.values_mut() {
            u.keyword_at = 0;
        }
        self.open();
        Ok(())
    }

    /// Moves revealed results into the history and the previous-winner list.
    fn archive(&mut self) {
        if self.results.is_empty() {
            return;
        }
        let items = self
            .results
            .iter()
            .map(|r| HistoryItem {
                prize: match &r.prize {
                    PrizeLabel::Named(n) => n.clone(),
                    PrizeLabel::Numbered(_) => String::new(),
                },
                display: r.display.clone(),
                login: r.login.clone(),
            })
            .collect();
        self.history.insert(
            0,
            HistoryEntry {
                at: self.clock.now(),
                channel: self.settings.channel.clone(),
                items,
            },
        );
        self.history.truncate(HISTORY_LIMIT);
        self.previous_winners
            .extend(self.results.drain(..).map(|r| r.login));
    }
}

#[cfg(test)]
#[path = "round_tests.rs"]
mod tests;
