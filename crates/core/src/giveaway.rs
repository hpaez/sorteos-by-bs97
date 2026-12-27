//! The giveaway aggregate: chat intake, the round state machine and drawing.
//!
//! A round moves `Open → Closed → Drawing → Revealed` (closing is optional: drawing closes
//! entries itself). Every command checks the state first and returns a [`CommandError`] instead
//! of leaving the data half-changed. This replaces the C# flags that caused bugs 1, 3, 4 and 5.

use std::collections::{HashMap, HashSet};

use crate::clock::Clock;
use crate::models::{
    ChatMessage, ChatUser, DrawResult, HistoryEntry, HistoryItem, ManualUser, Millis,
};
use crate::modes::{DrawError, Entrant, Outcome};
use crate::random::RandomSource;
use crate::reroll::RerollError;
use crate::rules::{self, EntryContext, Ineligible};
use crate::settings::{EntryMode, Settings};
use crate::storage::SavedState;
use crate::tickets;

mod round;

pub use round::HISTORY_LIMIT;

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
    /// A reroll found nobody to give the prize to.
    Reroll(RerollError),
}

impl From<RerollError> for CommandError {
    fn from(e: RerollError) -> Self {
        Self::Reroll(e)
    }
}

impl From<DrawError> for CommandError {
    fn from(e: DrawError) -> Self {
        match e {
            DrawError::NoEligibleEntrants => Self::NoEligibleEntrants,
        }
    }
}

/// The whole giveaway. One owner drives it (the app keeps it behind a lock); it can move
/// between threads, so its clock and random source must too.
pub struct Giveaway {
    pub settings: Settings,
    pub users: HashMap<String, ChatUser>,
    pub blacklist: HashSet<String>,
    pub previous_winners: HashSet<String>,
    pub history: Vec<HistoryEntry>,
    pub(crate) results: Vec<DrawResult>,
    state: RoundState,
    clock: Box<dyn Clock + Send>,
    rng: Box<dyn RandomSource + Send>,
}

impl Giveaway {
    #[must_use]
    pub fn new(
        settings: Settings,
        clock: Box<dyn Clock + Send>,
        rng: Box<dyn RandomSource + Send>,
    ) -> Self {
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

    /// Picks up where the saved files left off: blacklist, history, hand-added people, and
    /// earlier winners (from the history, for the "leave out earlier winners" rule).
    #[must_use]
    pub fn restore(
        saved: SavedState,
        clock: Box<dyn Clock + Send>,
        rng: Box<dyn RandomSource + Send>,
    ) -> Self {
        let mut g = Self::new(saved.settings, clock, rng);
        g.blacklist = saved.blacklist.into_iter().collect();
        g.previous_winners = saved
            .history
            .iter()
            .flat_map(|e| &e.items)
            .filter_map(HistoryItem::winner)
            .collect();
        g.history = saved.history;
        for m in saved
            .manual
            .into_iter()
            .filter(|m| rules::is_valid_login(&m.login))
        {
            let mut u = ChatUser::new(&m.login, &m.display);
            u.manual = true;
            g.users.insert(m.login, u);
        }
        g
    }

    /// The hand-added people, as `manual.json` keeps them.
    #[must_use]
    pub fn manual_users(&self) -> Vec<ManualUser> {
        let mut list: Vec<_> = self
            .users
            .values()
            .filter(|u| u.manual)
            .map(|u| ManualUser {
                login: u.login.clone(),
                display: u.display.clone(),
            })
            .collect();
        list.sort_by(|a, b| a.login.cmp(&b.login));
        list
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

    /// Whether closing the app now would lose a giveaway: the round was closed, is being drawn
    /// or shows its winners, or people already typed the keyword to enter.
    #[must_use]
    pub fn in_progress(&self) -> bool {
        !self.is_open()
            || (self.settings.entry == EntryMode::Keyword
                && self.users.values().any(|u| u.keyword_at > 0))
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
        u.owner = m.has_badge("broadcaster") || m.login == channel;
        u.last_seen = u.last_seen.max(m.received_at);
        u.msgs += 1;
        if open {
            u.set_roles(m.roles());
            u.active_at = u.active_at.max(m.received_at);
            u.minutes.insert(m.received_at / 60_000);
            if u.keyword_at == 0 && rules::keyword_matches(&keyword, &m.text, anywhere) {
                u.keyword_at = m.received_at;
            }
        } else {
            // The list is frozen: subscribing now must not let anyone in or add tickets.
            u.later_roles = Some(m.roles());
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

    /// Draws `chests` Streamloots chests among the people taking part right now (or only the
    /// subs). The round of the main giveaway doesn't change.
    ///
    /// # Errors
    ///
    /// `NoEligibleEntrants` when nobody in the pool can take part.
    pub fn draw_chests(
        &mut self,
        pool: crate::chests::ChestPool,
        chests: u32,
    ) -> Result<Vec<crate::chests::ChestWinner>, CommandError> {
        let entrants = collect_entrants(&self.users, &self.context());
        Ok(crate::chests::draw(
            &entrants,
            pool,
            chests,
            self.rng.as_mut(),
        )?)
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
                self.open();
                Ok(())
            }
            RoundState::Drawing { .. } | RoundState::Revealed { .. } => {
                Err(CommandError::DrawInProgress)
            }
        }
    }

    /// Lets the chat in, with the roles seen while entries were closed.
    fn open(&mut self) {
        for u in self.users.values_mut() {
            if let Some(roles) = u.later_roles {
                u.set_roles(roles);
            }
        }
        self.state = RoundState::Open;
    }

    fn ensure_not_drawing(&self) -> Result<(), CommandError> {
        match self.state {
            RoundState::Drawing { .. } => Err(CommandError::DrawInProgress),
            _ => Ok(()),
        }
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
