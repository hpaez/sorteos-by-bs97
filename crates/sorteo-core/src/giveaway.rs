//! The giveaway aggregate: chat intake, the round state machine and drawing.
//!
//! A round moves `Open → Closed → Drawing → Revealed` (closing is optional: drawing closes
//! entries itself). Every command checks the state first and returns a [`CommandError`] instead
//! of leaving the data half-changed. This replaces the C# flags that caused bugs 1, 3, 4 and 5.

use std::collections::{HashMap, HashSet};

use crate::clock::Clock;
use crate::models::{
    ChatMessage, ChatUser, DrawResult, HistoryEntry, HistoryItem, Millis, PrizeLabel,
};
use crate::modes::{self, DrawError, Entrant, Outcome};
use crate::random::RandomSource;
use crate::rules::{self, EntryContext, Ineligible};
use crate::settings::Settings;
use crate::tickets;

/// Finished rounds kept in the history.
pub const HISTORY_LIMIT: usize = 20;
/// Latest messages kept per winner.
pub const WINNER_CHAT_LIMIT: usize = 5;

/// Where the current round stands.
#[derive(Debug, Clone, PartialEq)]
pub enum RoundState {
    /// The list follows the chat.
    Open,
    /// The list is frozen at `closed_at`.
    Closed { closed_at: Millis },
    /// Winners are picked and the UI is animating; nothing else may change the round.
    Drawing { closed_at: Millis, pending: Outcome },
    /// Winners are shown and can reply in chat.
    Revealed { closed_at: Millis },
}

/// A command that doesn't fit the current state, or a draw with nobody to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    DrawInProgress,
    EntriesAlreadyOpen,
    EntriesNotOpen,
    NoDrawPending,
    NoEligibleEntrants,
}

impl From<DrawError> for CommandError {
    fn from(e: DrawError) -> Self {
        match e {
            DrawError::NoEligibleEntrants => Self::NoEligibleEntrants,
        }
    }
}

/// The whole giveaway. Not thread-safe by design: one owner (the app's state holder) drives it.
pub struct Giveaway {
    pub settings: Settings,
    pub users: HashMap<String, ChatUser>,
    pub blacklist: HashSet<String>,
    pub previous_winners: HashSet<String>,
    pub history: Vec<HistoryEntry>,
    pub(crate) results: Vec<DrawResult>,
    state: RoundState,
    clock: Box<dyn Clock>,
    rng: Box<dyn RandomSource>,
}

impl Giveaway {
    #[must_use]
    pub fn new(settings: Settings, clock: Box<dyn Clock>, rng: Box<dyn RandomSource>) -> Self {
        Self {
            settings,
            users: HashMap::new(),
            blacklist: HashSet::new(),
            previous_winners: HashSet::new(),
            history: Vec::new(),
            results: Vec::new(),
            state: RoundState::Open,
            clock,
            rng,
        }
    }

    #[must_use]
    pub fn state(&self) -> &RoundState {
        &self.state
    }

    /// Revealed winners of this round (empty while drawing).
    #[must_use]
    pub fn results(&self) -> &[DrawResult] {
        &self.results
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state == RoundState::Open
    }

    /// Moment activity is measured against: now while open, the closing time afterwards.
    #[must_use]
    pub fn reference(&self) -> Millis {
        match &self.state {
            RoundState::Open => self.clock.now(),
            RoundState::Closed { closed_at }
            | RoundState::Drawing { closed_at, .. }
            | RoundState::Revealed { closed_at } => *closed_at,
        }
    }

    // ---------------------------------------------------------------- intake

    /// Takes one chat message. Returns `true` if it came from a revealed winner.
    pub fn on_chat(&mut self, m: &ChatMessage) -> bool {
        let open = self.is_open();
        let channel = self.settings.channel.clone();
        let (keyword, anywhere) = (
            self.settings.keyword.clone(),
            self.settings.keyword_anywhere,
        );
        let u = self
            .users
            .entry(m.login.clone())
            .or_insert_with(|| ChatUser::new(&m.login, &m.display));
        if !m.display.is_empty() {
            u.display.clone_from(&m.display);
        }
        if !m.color.is_empty() {
            u.color.clone_from(&m.color);
        }
        u.sub = m.has_badge("subscriber") || m.has_badge("founder") || m.sub_tag;
        u.moderator = m.has_badge("moderator") || m.mod_tag;
        u.vip = m.has_badge("vip");
        u.owner = m.has_badge("broadcaster") || m.login == channel;
        u.last_seen = u.last_seen.max(m.received_at);
        u.msgs += 1;
        if open {
            u.active_at = u.active_at.max(m.received_at);
            u.minutes.insert(m.received_at / 60_000);
            if u.keyword_at == 0 && rules::keyword_matches(&keyword, &m.text, anywhere) {
                u.keyword_at = m.received_at;
            }
        }
        self.record_reply(m)
    }

    /// Notes a winner's reply. Both times come from this PC's clock (fixes bug 2).
    fn record_reply(&mut self, m: &ChatMessage) -> bool {
        let mut is_winner = false;
        for r in self
            .results
            .iter_mut()
            .filter(|r| r.login == m.login && r.at > 0 && m.received_at >= r.at)
        {
            is_winner = true;
            r.chat.push(m.text.clone());
            if r.chat.len() > WINNER_CHAT_LIMIT {
                r.chat.remove(0);
            }
            if r.responded_at == 0 {
                r.responded_at = m.received_at;
            }
        }
        is_winner
    }

    /// Marks people from Twitch's viewer list as present. Ignored once entries close.
    pub fn import_viewers<'a>(
        &mut self,
        viewers: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> usize {
        if !self.is_open() {
            return 0;
        }
        let now = self.clock.now();
        let mut n = 0;
        for (login, display) in viewers
            .into_iter()
            .filter(|(l, _)| rules::is_valid_login(l))
        {
            let u = self
                .users
                .entry(login.to_owned())
                .or_insert_with(|| ChatUser::new(login, display));
            u.owner |= login == self.settings.channel;
            u.viewer_at = now;
            n += 1;
        }
        n
    }

    pub fn ban(&mut self, login: &str) {
        if let Some(u) = self.users.get_mut(login) {
            u.banned = true;
        }
    }

    /// Adds hand-typed names. Returns how many were new and the names that weren't valid.
    pub fn add_manual(&mut self, text: &str) -> (usize, Vec<String>) {
        let (valid, invalid) = rules::parse_names(text);
        let mut added = 0;
        for login in valid {
            let u = self
                .users
                .entry(login.clone())
                .or_insert_with(|| ChatUser::new(&login, ""));
            if !u.manual {
                u.manual = true;
                added += 1;
            }
        }
        (added, invalid)
    }

    pub fn remove_manual(&mut self, login: &str) {
        let Some(u) = self.users.get_mut(login) else {
            return;
        };
        if u.msgs > 0 || u.viewer_at > 0 {
            u.manual = false;
        } else {
            self.users.remove(login);
        }
    }

    /// Forgets chat activity but keeps hand-added people.
    pub fn clear_chat_users(&mut self) {
        self.users.retain(|_, u| u.manual);
        for u in self.users.values_mut() {
            *u = ChatUser {
                manual: true,
                ..ChatUser::new(&u.login, &u.display)
            };
        }
    }

    /// Sets a new keyword; everyone has to type it again.
    pub fn change_keyword(&mut self, keyword: &str) {
        keyword.clone_into(&mut self.settings.keyword);
        self.settings.normalize();
        for u in self.users.values_mut() {
            u.keyword_at = 0;
        }
    }

    // ---------------------------------------------------------------- queries

    fn context(&self) -> EntryContext<'_> {
        EntryContext {
            settings: &self.settings,
            blacklist: &self.blacklist,
            previous_winners: &self.previous_winners,
            open: self.is_open(),
            reference: self.reference(),
        }
    }

    /// Whether `user` takes part right now.
    ///
    /// # Errors
    ///
    /// The rule that leaves them out.
    pub fn eligibility(&self, user: &ChatUser) -> Result<(), Ineligible> {
        rules::check(user, &self.context())
    }

    /// Eligible people with their tickets, in no particular order.
    #[must_use]
    pub fn entrants(&self) -> Vec<Entrant<'_>> {
        collect_entrants(&self.users, &self.context())
    }

    // ---------------------------------------------------------------- round commands

    /// Freezes the list.
    ///
    /// # Errors
    ///
    /// `EntriesNotOpen` unless the round is open.
    pub fn close_entries(&mut self) -> Result<(), CommandError> {
        self.ensure_not_drawing()?;
        if !self.is_open() {
            return Err(CommandError::EntriesNotOpen);
        }
        self.state = RoundState::Closed {
            closed_at: self.clock.now(),
        };
        Ok(())
    }

    /// Lets the chat in again before anyone is drawn.
    ///
    /// # Errors
    ///
    /// `EntriesAlreadyOpen` if open; `DrawInProgress` while drawing or with winners revealed
    /// (start a new round instead).
    pub fn reopen_entries(&mut self) -> Result<(), CommandError> {
        match self.state {
            RoundState::Open => Err(CommandError::EntriesAlreadyOpen),
            RoundState::Closed { .. } => {
                self.state = RoundState::Open;
                Ok(())
            }
            RoundState::Drawing { .. } | RoundState::Revealed { .. } => {
                Err(CommandError::DrawInProgress)
            }
        }
    }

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
        self.state = RoundState::Open;
        Ok(())
    }

    fn ensure_not_drawing(&self) -> Result<(), CommandError> {
        match self.state {
            RoundState::Drawing { .. } => Err(CommandError::DrawInProgress),
            _ => Ok(()),
        }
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

fn collect_entrants<'a>(
    users: &'a HashMap<String, ChatUser>,
    ctx: &EntryContext<'_>,
) -> Vec<Entrant<'a>> {
    users
        .values()
        .filter(|u| rules::check(u, ctx).is_ok())
        .map(|u| Entrant {
            user: u,
            tickets: tickets::tickets(u, ctx.settings, ctx.reference),
        })
        .collect()
}

#[cfg(test)]
#[path = "giveaway_tests.rs"]
mod tests;
