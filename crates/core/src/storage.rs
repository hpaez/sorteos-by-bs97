//! Port for keeping the streamer's data between sessions.
//!
//! The core decides *what* is kept; an adapter (`sorteo-storage`) decides *where* and *how*.
//! Loading never fails as a whole: a missing or damaged document falls back to its default
//! and is reported, so a bad file can't stop the app from starting.

use crate::models::{HistoryEntry, ManualUser};
use crate::rules::DEFAULT_BOTS;
use crate::settings::Settings;

/// One stored document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Document {
    Settings,
    Blacklist,
    Manual,
    History,
}

/// What went wrong with a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreErrorKind {
    /// It exists but couldn't be read.
    Unreadable,
    /// It was read but isn't valid; the default was used and the damaged copy kept aside.
    Corrupt,
    /// It couldn't be written; the previous copy is intact.
    Unwritable,
}

/// A storage problem with one document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreError {
    pub document: Document,
    pub kind: StoreErrorKind,
}

/// Everything kept between sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedState {
    pub settings: Settings,
    pub blacklist: Vec<String>,
    pub manual: Vec<ManualUser>,
    pub history: Vec<HistoryEntry>,
}

impl Default for SavedState {
    /// A fresh install: default settings and the well-known bots blacklisted.
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            blacklist: DEFAULT_BOTS.iter().map(|&b| b.to_owned()).collect(),
            manual: Vec::new(),
            history: Vec::new(),
        }
    }
}

/// Result of loading: the state to start with, plus any problems to report.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub state: SavedState,
    pub errors: Vec<StoreError>,
}

/// Port: persistent storage for [`SavedState`].
pub trait Store {
    /// Loads every document; missing ones take their defaults and settings come normalized.
    fn load(&self) -> Loaded;

    /// # Errors
    ///
    /// [`StoreErrorKind::Unwritable`] if the file couldn't be replaced.
    fn save_settings(&self, settings: &Settings) -> Result<(), StoreError>;

    /// Saves the blacklist, sorted.
    ///
    /// # Errors
    ///
    /// [`StoreErrorKind::Unwritable`] if the file couldn't be replaced.
    fn save_blacklist(&self, blacklist: &[String]) -> Result<(), StoreError>;

    /// # Errors
    ///
    /// [`StoreErrorKind::Unwritable`] if the file couldn't be replaced.
    fn save_manual(&self, manual: &[ManualUser]) -> Result<(), StoreError>;

    /// # Errors
    ///
    /// [`StoreErrorKind::Unwritable`] if the file couldn't be replaced.
    fn save_history(&self, history: &[HistoryEntry]) -> Result<(), StoreError>;
}
